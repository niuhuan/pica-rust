//! 业务请求的链式写法。builder 实现了 [`IntoFuture`]，`.await` 时才发送请求。

#![allow(deprecated)]

use std::future::IntoFuture;
use std::pin::Pin;

use serde_json::json;

use crate::entities::*;
use crate::errors::{Error, Result};
use crate::pica_client::Client;

/// 推荐服务一次最多返回的条数由调用方决定，官方客户端使用 6。
pub const DEFAULT_RECOMMENDATION_LIMIT: u32 = 6;

macro_rules! request_builder {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident<'a> {
            $($fields:tt)*
        }
        => $output:ty
        |$this:ident| $send:block
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$meta])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [],
            args: [],
            inits: [],
            setters: [],
            rest: [$($fields)*],
        }
    };

    // client 字段：进入构造函数，不生成 setter。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [client: &'a Client, $($rest:tt)*],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* client: &'a Client,],
            args: [$($args)* client: &'a Client,],
            inits: [$($inits)* client,],
            setters: [$($setters)*],
            rest: [$($rest)*],
        }
    };

    // 可选字符串 setter。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [
            $(#[$fmeta:meta])*
            $field:ident : $fty:ty = $default:expr => set_opt,
            $($rest:tt)*
        ],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* $(#[$fmeta])* $field: $fty,],
            args: [$($args)*],
            inits: [$($inits)* $field: $default,],
            setters: [$($setters)*
                $(#[$fmeta])*
                pub fn $field(mut self, $field: impl Into<String>) -> Self {
                    self.$field = Some($field.into());
                    self
                }
            ],
            rest: [$($rest)*],
        }
    };

    // 字符串列表 setter。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [
            $(#[$fmeta:meta])*
            $field:ident : $fty:ty = $default:expr => set_list,
            $($rest:tt)*
        ],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* $(#[$fmeta])* $field: $fty,],
            args: [$($args)*],
            inits: [$($inits)* $field: $default,],
            setters: [$($setters)*
                $(#[$fmeta])*
                pub fn $field(
                    mut self,
                    $field: impl IntoIterator<Item = impl Into<String>>,
                ) -> Self {
                    self.$field = Some($field.into_iter().map(Into::into).collect());
                    self
                }
            ],
            rest: [$($rest)*],
        }
    };

    // 按值 setter。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [
            $(#[$fmeta:meta])*
            $field:ident : $fty:ty = $default:expr => set,
            $($rest:tt)*
        ],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* $(#[$fmeta])* $field: $fty,],
            args: [$($args)*],
            inits: [$($inits)* $field: $default,],
            setters: [$($setters)*
                $(#[$fmeta])*
                pub fn $field(mut self, $field: $fty) -> Self {
                    self.$field = $field;
                    self
                }
            ],
            rest: [$($rest)*],
        }
    };

    // 仅有默认值、不生成 setter。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [
            $(#[$fmeta:meta])*
            $field:ident : $fty:ty = $default:expr,
            $($rest:tt)*
        ],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* $(#[$fmeta])* $field: $fty,],
            args: [$($args)*],
            inits: [$($inits)* $field: $default,],
            setters: [$($setters)*],
            rest: [$($rest)*],
        }
    };

    // 必填字段：进入构造函数。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [
            $(#[$fmeta:meta])*
            $field:ident : $fty:ty,
            $($rest:tt)*
        ],
    ) => {
        request_builder! {
            @munch
            attrs: [$(#[$attr])*],
            vis: [$vis],
            name: $name,
            output: [$output],
            this: $this,
            send: $send,
            fields: [$($fields)* $(#[$fmeta])* $field: $fty,],
            args: [$($args)* $field: $fty,],
            inits: [$($inits)* $field,],
            setters: [$($setters)*],
            rest: [$($rest)*],
        }
    };

    // 字段解析完成，生成类型、构造函数、setter、send 和 IntoFuture。
    (
        @munch
        attrs: [$(#[$attr:meta])*],
        vis: [$vis:vis],
        name: $name:ident,
        output: [$output:ty],
        this: $this:ident,
        send: $send:block,
        fields: [$($fields:tt)*],
        args: [$($args:tt)*],
        inits: [$($inits:tt)*],
        setters: [$($setters:tt)*],
        rest: [],
    ) => {
        $(#[$attr])*
        #[must_use = "请求在 `.await` 时才会发送"]
        $vis struct $name<'a> {
            $($fields)*
        }

        #[allow(deprecated)]
        impl<'a> $name<'a> {
            pub(crate) fn new($($args)*) -> Self {
                Self {
                    $($inits)*
                }
            }

            $($setters)*

            async fn send(self) -> $output {
                let $this = self;
                $send
            }
        }

        #[allow(deprecated)]
        impl<'a> IntoFuture for $name<'a> {
            type Output = $output;
            type IntoFuture = Pin<Box<dyn std::future::Future<Output = Self::Output> + Send + 'a>>;

            fn into_future(self) -> Self::IntoFuture {
                Box::pin(self.send())
            }
        }
    };
}

fn with_page(path: impl AsRef<str>, page: i32) -> String {
    format!("{}?page={page}", path.as_ref())
}

fn encode_query<'a>(pairs: impl IntoIterator<Item = (&'a str, String)>) -> String {
    reqwest::Url::parse_with_params("https://invalid/", pairs)
        .ok()
        .and_then(|url| url.query().map(str::to_owned))
        .unwrap_or_default()
}

fn with_query<'a>(path: &str, pairs: impl IntoIterator<Item = (&'a str, String)>) -> String {
    format!("{path}?{}", encode_query(pairs))
}

request_builder! {
    /// 注册请求。
    pub struct RegisterRequest<'a> {
        client: &'a Client,
        dto: RegisterDto,
    }
    => Result<()>
    |this| {
        this.client.api_post("auth/register", json!(this.dto)).await
    }
}

request_builder! {
    /// 当前用户信息请求。
    pub struct UserProfileRequest<'a> {
        client: &'a Client,
    }
    => Result<UserProfile>
    |this| {
        let data: UserProfileResponseData = this.client.api_get("users/profile").await?;
        Ok(data.user)
    }
}

request_builder! {
    /// 每日打卡请求。
    pub struct PunchInRequest<'a> {
        client: &'a Client,
    }
    => Result<PunchStatus>
    |this| {
        let data: PunchResponseData = this.client.api_post("users/punch-in", json!({})).await?;
        Ok(data.res)
    }
}

request_builder! {
    /// 修改签名请求。
    pub struct UpdateSloganRequest<'a> {
        client: &'a Client,
        slogan: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_put("users/profile", json!({ "slogan": this.slogan }))
            .await
    }
}

request_builder! {
    /// 修改头像请求。
    pub struct UpdateAvatarRequest<'a> {
        client: &'a Client,
        jpeg_bytes: Vec<u8>,
    }
    => Result<()>
    |this| {
        let encoded = data_encoding::BASE64.encode(&this.jpeg_bytes);
        this.client
            .api_put(
                "users/avatar",
                json!({ "avatar": format!("data:image/jpeg;base64,{encoded}") }),
            )
            .await
    }
}

request_builder! {
    /// 分类列表请求。
    pub struct CategoriesRequest<'a> {
        client: &'a Client,
    }
    => Result<Vec<Category>>
    |this| {
        let data: CategoriesResponseData = this.client.api_get("categories").await?;
        Ok(data.categories)
    }
}

request_builder! {
    /// 首页合集请求。
    pub struct CollectionsRequest<'a> {
        client: &'a Client,
    }
    => Result<Vec<Collection>>
    |this| {
        let data: CollectionsResponseData = this.client.api_get("collections").await?;
        Ok(data.collections)
    }
}

request_builder! {
    /// 公告请求。
    pub struct AnnouncementsRequest<'a> {
        client: &'a Client,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
        /// 平台。未设置时使用配置中的 `app.platform`。
        platform: Option<String> = None => set_opt,
    }
    => Result<PageData<Announcement>>
    |this| {
        let platform = this
            .platform
            .unwrap_or_else(|| this.client.config().app.platform.clone());
        let path = with_query(
            "announcements",
            [
                ("page", this.page.to_string()),
                ("platform", platform),
            ],
        );
        let data: AnnouncementsResponseData = this.client.api_get(&path).await?;
        Ok(data.announcements)
    }
}

request_builder! {
    /// 漫画分页请求。
    pub struct ComicsRequest<'a> {
        client: &'a Client,
        /// 按分类筛选。
        category: Option<String> = None => set_opt,
        /// 按标签筛选。
        tag: Option<String> = None => set_opt,
        /// 按作者筛选。
        author: Option<String> = None => set_opt,
        /// 按上传者筛选。
        creator_id: Option<String> = None => set_opt,
        /// 按汉化组筛选。
        chinese_team: Option<String> = None => set_opt,
        /// 排序方式。
        sort: Sort = Sort::SORT_DEFAULT => set,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<ComicSimple>>
    |this| {
        let mut pairs = Vec::new();
        if let Some(category) = this.category {
            pairs.push(("c", category));
        }
        if let Some(tag) = this.tag {
            pairs.push(("t", tag));
        }
        if let Some(author) = this.author {
            pairs.push(("a", author));
        }
        if let Some(creator_id) = this.creator_id {
            pairs.push(("ca", creator_id));
        }
        if let Some(chinese_team) = this.chinese_team {
            pairs.push(("ct", chinese_team));
        }
        pairs.push(("s", this.sort.as_str().to_string()));
        pairs.push(("page", this.page.to_string()));
        let path = with_query("comics", pairs);
        let data: ComicPageResponseData = this.client.api_get(&path).await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 随机漫画请求。
    pub struct ComicsRandomRequest<'a> {
        client: &'a Client,
    }
    => Result<Vec<ComicSimple>>
    |this| {
        let data: ComicListResponseData = this.client.api_get("comics/random").await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 漫画排行榜请求。
    pub struct LeaderboardRequest<'a> {
        client: &'a Client,
        leaderboard_type: String,
    }
    => Result<Vec<ComicSimple>>
    |this| {
        let path = format!("comics/leaderboard?tt={}&ct=VC", this.leaderboard_type);
        let data: ComicListResponseData = this.client.api_get(&path).await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 骑士榜请求。
    pub struct LeaderboardOfKnightRequest<'a> {
        client: &'a Client,
    }
    => Result<Vec<Knight>>
    |this| {
        let data: LeaderboardOfKnightResponseData =
            this.client.api_get("comics/knight-leaderboard").await?;
        Ok(data.users)
    }
}

request_builder! {
    /// 漫画详情请求。
    pub struct ComicInfoRequest<'a> {
        client: &'a Client,
        comic_id: String,
    }
    => Result<ComicInfo>
    |this| {
        let data: ComicInfoResponseData = this
            .client
            .api_get(&format!("comics/{}", this.comic_id))
            .await?;
        Ok(data.comic)
    }
}

request_builder! {
    /// 漫画章节分页请求。
    pub struct ComicEpsRequest<'a> {
        client: &'a Client,
        comic_id: String,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<ComicEp>>
    |this| {
        let data: ComicEpsResponseData = this
            .client
            .api_get(&with_page(
                format!("comics/{}/eps", this.comic_id),
                this.page,
            ))
            .await?;
        Ok(data.eps)
    }
}

request_builder! {
    /// 章节图片分页请求。
    pub struct ComicEpPicturesRequest<'a> {
        client: &'a Client,
        comic_id: String,
        ep_order: i32,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
        /// 画质：`low`、`medium`、`high` 或 `original`。未设置时使用配置中的默认画质。
        quality: Option<String> = None => set_opt,
    }
    => Result<PageData<ComicEpPicture>>
    |this| {
        let path = with_page(
            format!("comics/{}/order/{}/pages", this.comic_id, this.ep_order),
            this.page,
        );
        let data: ComicEpPicturePageResponseData = match this.quality {
            Some(quality) => this.client.api_get_with_quality(&path, &quality).await?,
            None => this.client.api_get(&path).await?,
        };
        Ok(data.pages)
    }
}

request_builder! {
    /// 收藏漫画分页请求。
    pub struct FavouriteComicsRequest<'a> {
        client: &'a Client,
        /// 排序方式。
        sort: Sort = Sort::SORT_DEFAULT => set,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<ComicSimple>>
    |this| {
        let data: ComicPageResponseData = this
            .client
            .api_get(&format!(
                "users/favourite?s={}&page={}",
                this.sort.as_str(),
                this.page
            ))
            .await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 喜欢或取消喜欢漫画。
    pub struct SwitchLikeRequest<'a> {
        client: &'a Client,
        comic_id: String,
    }
    => Result<Action>
    |this| {
        this.client
            .api_post(&format!("comics/{}/like", this.comic_id), json!({}))
            .await
    }
}

request_builder! {
    /// 收藏或取消收藏漫画。
    pub struct SwitchFavouriteRequest<'a> {
        client: &'a Client,
        comic_id: String,
    }
    => Result<Action>
    |this| {
        this.client
            .api_post(&format!("comics/{}/favourite", this.comic_id), json!({}))
            .await
    }
}

request_builder! {
    /// 推荐漫画 ID 请求。
    pub struct RecommendedComicIdsRequest<'a> {
        client: &'a Client,
        comic_id: String,
        /// 返回条数。官方客户端使用 6。
        limit: u32 = DEFAULT_RECOMMENDATION_LIMIT => set,
    }
    => Result<Vec<String>>
    |this| {
        let urls: Vec<String> = this
            .client
            .config()
            .services
            .recommendation
            .iter()
            .map(|base| {
                format!(
                    "{}/picacomic/rec/{}?limit={}",
                    base.trim_end_matches('/'),
                    this.comic_id,
                    this.limit
                )
            })
            .collect();
        let mut last = Error::Deserialize("no recommendation service configured".into());
        for url in urls {
            match this.client.plain_get_json(&url).await {
                Ok(value) => {
                    let response: RecommendationResponse = serde_json::from_value(value)
                        .map_err(|err| Error::Deserialize(err.to_string()))?;
                    if response.code == 1 {
                        return Ok(response.recommendations);
                    }
                    last = Error::Http {
                        status: 200,
                        code: Some(response.code),
                        error: None,
                        message: "recommendation service returned failure".into(),
                    };
                }
                Err(err) => last = err,
            }
        }
        Err(last)
    }
}

request_builder! {
    /// 漫画评论分页请求。
    pub struct ComicCommentsRequest<'a> {
        client: &'a Client,
        comic_id: String,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<CommentsResponse>
    |this| {
        this.client
            .api_get(&with_page(
                format!("comics/{}/comments", this.comic_id),
                this.page,
            ))
            .await
    }
}

request_builder! {
    /// 我的评论分页请求。
    pub struct MyCommentsRequest<'a> {
        client: &'a Client,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<MyComment>>
    |this| {
        let data: MyCommentsResponseData = this
            .client
            .api_get(&with_page("users/my-comments", this.page))
            .await?;
        Ok(data.comments)
    }
}

request_builder! {
    /// 子评论分页请求。
    pub struct CommentChildrenRequest<'a> {
        client: &'a Client,
        comment_id: String,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<Comment>>
    |this| {
        let data: CommentChildrenResponseData = this
            .client
            .api_get(&with_page(
                format!("comments/{}/childrens", this.comment_id),
                this.page,
            ))
            .await?;
        Ok(data.comments)
    }
}

request_builder! {
    /// 喜欢或取消喜欢评论。
    pub struct SwitchLikeCommentRequest<'a> {
        client: &'a Client,
        comment_id: String,
    }
    => Result<Action>
    |this| {
        this.client
            .api_post(&format!("comments/{}/like", this.comment_id), json!({}))
            .await
    }
}

request_builder! {
    /// 发表漫画评论。
    pub struct PostCommentRequest<'a> {
        client: &'a Client,
        comic_id: String,
        content: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_post(
                &format!("comics/{}/comments", this.comic_id),
                json!({ "content": this.content }),
            )
            .await
    }
}

request_builder! {
    /// 回复评论。
    pub struct PostChildCommentRequest<'a> {
        client: &'a Client,
        comment_id: String,
        content: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_post(
                &format!("comments/{}", this.comment_id),
                json!({ "content": this.content }),
            )
            .await
    }
}

request_builder! {
    /// 举报评论。
    pub struct ReportCommentRequest<'a> {
        client: &'a Client,
        comment_id: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_post(&format!("comments/{}/report", this.comment_id), json!({}))
            .await
    }
}

request_builder! {
    /// 搜索漫画请求。
    pub struct AdvancedSearchRequest<'a> {
        client: &'a Client,
        keyword: String,
        /// 排序方式。
        sort: Sort = Sort::SORT_DEFAULT => set,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
        /// 限定分类。
        categories: Option<Vec<String>> = None => set_list,
    }
    => Result<ComicSearchResponseData>
    |this| {
        let mut payload = serde_json::Map::new();
        payload.insert("keyword".into(), json!(this.keyword));
        payload.insert("sort".into(), json!(this.sort.as_str()));
        if let Some(categories) = this.categories
            && !categories.is_empty()
        {
            payload.insert("categories".into(), json!(categories));
        }
        this.client
            .api_post(
                &with_page("comics/advanced-search", this.page),
                serde_json::Value::Object(payload),
            )
            .await
    }
}

request_builder! {
    /// 热搜词请求。
    pub struct HotKeywordsRequest<'a> {
        client: &'a Client,
    }
    => Result<Vec<String>>
    |this| {
        let data: HotKeywordsResponseData = this.client.api_get("keywords").await?;
        Ok(data.keywords)
    }
}

request_builder! {
    /// 游戏分页请求。
    pub struct GamePageRequest<'a> {
        client: &'a Client,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<GameSimple>>
    |this| {
        let data: GamePageResponseData = this
            .client
            .api_get(&with_page("games", this.page))
            .await?;
        Ok(data.games)
    }
}

request_builder! {
    /// 游戏详情请求。
    pub struct GameInfoRequest<'a> {
        client: &'a Client,
        game_id: String,
    }
    => Result<GameInfo>
    |this| {
        let data: GameInfoResponseData = this
            .client
            .api_get(&format!("games/{}", this.game_id))
            .await?;
        Ok(data.game)
    }
}

request_builder! {
    /// 喜欢或取消喜欢游戏。
    pub struct SwitchLikeGameRequest<'a> {
        client: &'a Client,
        game_id: String,
    }
    => Result<Action>
    |this| {
        this.client
            .api_post(&format!("games/{}/like", this.game_id), json!({}))
            .await
    }
}

request_builder! {
    /// 游戏评论分页请求。
    pub struct GameCommentsRequest<'a> {
        client: &'a Client,
        game_id: String,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<GameCommentsResponseData>
    |this| {
        this.client
            .api_get(&with_page(
                format!("games/{}/comments", this.game_id),
                this.page,
            ))
            .await
    }
}

request_builder! {
    /// 发表游戏评论。
    pub struct PostGameCommentRequest<'a> {
        client: &'a Client,
        game_id: String,
        content: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_post(
                &format!("games/{}/comments", this.game_id),
                json!({ "content": this.content }),
            )
            .await
    }
}

request_builder! {
    /// 游戏子评论分页请求。
    pub struct GameCommentChildrenRequest<'a> {
        client: &'a Client,
        comment_id: String,
        /// 页码，从 1 开始。
        page: i32 = 1 => set,
    }
    => Result<PageData<Comment>>
    |this| {
        let data: GameCommentChildrenResponseData = this
            .client
            .api_get(&with_page(
                format!("comments/{}/childrens", this.comment_id),
                this.page,
            ))
            .await?;
        Ok(data.comments)
    }
}

request_builder! {
    /// 初始化配置请求。
    pub struct InitInfoRequest<'a> {
        client: &'a Client,
    }
    => Result<InitInfo>
    |this| {
        let value = this
            .client
            .plain_get_json(&this.client.config().services.init)
            .await?;
        serde_json::from_value(value).map_err(|err| Error::Deserialize(err.to_string()))
    }
}

request_builder! {
    /// 旧版相关推荐。2.6.79 已改用推荐服务。
    #[deprecated(note = "2.6.79 使用 recommended_comic_ids")]
    pub struct ComicRecommendationRequest<'a> {
        client: &'a Client,
        comic_id: String,
    }
    => Result<Vec<ComicSimple>>
    |this| {
        let data: ComicListResponseData = this
            .client
            .api_get(&format!("comics/{}/recommendation", this.comic_id))
            .await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 找回密码，获取密保问题。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub struct ForgotPasswordRequest<'a> {
        client: &'a Client,
        email: String,
    }
    => Result<ForgotPasswordResult>
    |this| {
        this.client
            .api_post("auth/forgot-password", json!({ "email": this.email }))
            .await
    }
}

request_builder! {
    /// 用密保答案重置密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub struct ResetPasswordRequest<'a> {
        client: &'a Client,
        email: String,
        question_no: i32,
        answer: String,
    }
    => Result<ResetPasswordResult>
    |this| {
        this.client
            .api_post(
                "auth/reset-password",
                json!({
                    "email": this.email,
                    "questionNo": this.question_no,
                    "answer": this.answer
                }),
            )
            .await
    }
}

request_builder! {
    /// 修改密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub struct UpdatePasswordRequest<'a> {
        client: &'a Client,
        old_password: String,
        new_password: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_put(
                "users/password",
                json!({
                    "old_password": this.old_password,
                    "new_password": this.new_password
                }),
            )
            .await
    }
}

request_builder! {
    /// 隐藏评论，管理员接口。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub struct HideCommentRequest<'a> {
        client: &'a Client,
        comment_id: String,
    }
    => Result<()>
    |this| {
        this.client
            .api_post(&format!("comments/{}/delete", this.comment_id), json!({}))
            .await
    }
}
