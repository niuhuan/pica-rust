//! 业务请求的链式写法。builder 实现了 [`IntoFuture`]，`.await` 时才发送请求。

#![allow(deprecated)]

use std::future::IntoFuture;
use std::pin::Pin;

use reqwest::Url;
use serde_json::json;

use crate::entities::*;
use crate::errors::{Error, Result};
use crate::pica_client::Client;

/// 推荐服务一次最多返回的条数由调用方决定，官方客户端使用 6。
pub const DEFAULT_RECOMMENDATION_LIMIT: u32 = 6;

macro_rules! request_setters {
    ($name:ident; ) => {};
    (
        $name:ident;
        $(#[$smeta:meta])*
        set $setter:ident : $sty:ty;
        $($rest:tt)*
    ) => {
        impl<'a> $name<'a> {
            $(#[$smeta])*
            pub fn $setter(mut self, $setter: $sty) -> Self {
                self.$setter = $setter;
                self
            }
        }
        request_setters!($name; $($rest)*);
    };
    (
        $name:ident;
        $(#[$smeta:meta])*
        set_opt $setter:ident : String;
        $($rest:tt)*
    ) => {
        impl<'a> $name<'a> {
            $(#[$smeta])*
            pub fn $setter(mut self, $setter: impl Into<String>) -> Self {
                self.$setter = Some($setter.into());
                self
            }
        }
        request_setters!($name; $($rest)*);
    };
    (
        $name:ident;
        $(#[$smeta:meta])*
        set_list $setter:ident : String;
        $($rest:tt)*
    ) => {
        impl<'a> $name<'a> {
            $(#[$smeta])*
            pub fn $setter(
                mut self,
                $setter: impl IntoIterator<Item = impl Into<String>>,
            ) -> Self {
                self.$setter = Some($setter.into_iter().map(Into::into).collect());
                self
            }
        }
        request_setters!($name; $($rest)*);
    };
}

macro_rules! request_builder {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident<'a> {
            client: &'a Client
            $(, $field:ident : $fty:ty)* $(,)?
        }
        [$($setters:tt)*]
        => $output:ty
        |$this:ident| $send:block
    ) => {
        $(#[$meta])*
        #[must_use = "请求在 `.await` 时才会发送"]
        $vis struct $name<'a> {
            client: &'a Client,
            $($field: $fty,)*
        }

        request_setters!($name; $($setters)*);

        #[allow(deprecated)]
        impl<'a> IntoFuture for $name<'a> {
            type Output = $output;
            type IntoFuture = Pin<Box<dyn std::future::Future<Output = Self::Output> + Send + 'a>>;

            fn into_future(self) -> Self::IntoFuture {
                Box::pin(async move {
                    let $this = self;
                    $send
                })
            }
        }
    };
}

fn page_query(page: i32) -> String {
    format!("page={page}")
}

request_builder! {
    /// 注册请求。
    pub struct RegisterRequest<'a> {
        client: &'a Client,
        dto: RegisterDto,
    }
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
        page: i32,
        platform: Option<String>,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    /// 平台。未设置时使用配置中的 `app.platform`。
    set_opt platform: String;
    ]
    => Result<PageData<Announcement>>
    |this| {
        let platform = this
            .platform
            .unwrap_or_else(|| this.client.config().app.platform.clone());
        let query = Url::parse_with_params(
            "http://localhost/",
            [("page", this.page.to_string()), ("platform", platform)],
        )
        .map_err(|err| Error::InvalidArgument(err.to_string()))?;
        let path = format!("announcements?{}", query.query().unwrap_or_default());
        let data: AnnouncementsResponseData = this.client.api_get(&path).await?;
        Ok(data.announcements)
    }
}

request_builder! {
    /// 漫画分页请求。
    pub struct ComicsRequest<'a> {
        client: &'a Client,
        category: Option<String>,
        tag: Option<String>,
        author: Option<String>,
        creator_id: Option<String>,
        chinese_team: Option<String>,
        sort: Sort,
        page: i32,
    }
    [
    /// 按分类筛选。
    set_opt category: String;
    /// 按标签筛选。
    set_opt tag: String;
    /// 按作者筛选。
    set_opt author: String;
    /// 按上传者筛选。
    set_opt creator_id: String;
    /// 按汉化组筛选。
    set_opt chinese_team: String;
    /// 排序方式。
    set sort: Sort;
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<ComicSimple>>
    |this| {
        let mut url = Url::parse("http://localhost/comics")
            .map_err(|err| Error::InvalidArgument(err.to_string()))?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(category) = this.category {
                query.append_pair("c", &category);
            }
            if let Some(tag) = this.tag {
                query.append_pair("t", &tag);
            }
            if let Some(author) = this.author {
                query.append_pair("a", &author);
            }
            if let Some(creator_id) = this.creator_id {
                query.append_pair("ca", &creator_id);
            }
            if let Some(ct) = this.chinese_team {
                query.append_pair("ct", &ct);
            }
            query.append_pair("s", this.sort.as_str());
            query.append_pair("page", &this.page.to_string());
        }
        let path = format!("comics?{}", url.query().unwrap_or_default());
        let data: ComicPageResponseData = this.client.api_get(&path).await?;
        Ok(data.comics)
    }
}

request_builder! {
    /// 随机漫画请求。
    pub struct ComicsRandomRequest<'a> {
        client: &'a Client,
    }
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<ComicEp>>
    |this| {
        let data: ComicEpsResponseData = this
            .client
            .api_get(&format!("comics/{}/eps?{}", this.comic_id, page_query(this.page)))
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
        page: i32,
        quality: Option<String>,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    /// 画质：`low`、`medium`、`high` 或 `original`。未设置时使用配置中的默认画质。
    set_opt quality: String;
    ]
    => Result<PageData<ComicEpPicture>>
    |this| {
        let path = format!(
            "comics/{}/order/{}/pages?{}",
            this.comic_id,
            this.ep_order,
            page_query(this.page)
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
        sort: Sort,
        page: i32,
    }
    [
    /// 排序方式。
    set sort: Sort;
    /// 页码，从 1 开始。
    set page: i32;
    ]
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
    [
    ]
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
    [
    ]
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
        limit: u32,
    }
    [
    /// 返回条数。官方客户端使用 6。
    set limit: u32;
    ]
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
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<CommentsResponse>
    |this| {
        this.client
            .api_get(&format!(
                "comics/{}/comments?{}",
                this.comic_id,
                page_query(this.page)
            ))
            .await
    }
}

request_builder! {
    /// 我的评论分页请求。
    pub struct MyCommentsRequest<'a> {
        client: &'a Client,
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<MyComment>>
    |this| {
        let data: MyCommentsResponseData = this
            .client
            .api_get(&format!("users/my-comments?{}", page_query(this.page)))
            .await?;
        Ok(data.comments)
    }
}

request_builder! {
    /// 子评论分页请求。
    pub struct CommentChildrenRequest<'a> {
        client: &'a Client,
        comment_id: String,
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<Comment>>
    |this| {
        let data: CommentChildrenResponseData = this
            .client
            .api_get(&format!(
                "comments/{}/childrens?{}",
                this.comment_id,
                page_query(this.page)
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
        sort: Sort,
        page: i32,
        categories: Option<Vec<String>>,
    }
    [
    /// 排序方式。
    set sort: Sort;
    /// 页码，从 1 开始。
    set page: i32;
    /// 限定分类。
    set_list categories: String;
    ]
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
                &format!("comics/advanced-search?{}", page_query(this.page)),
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
    [
    ]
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
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<GameSimple>>
    |this| {
        let data: GamePageResponseData = this
            .client
            .api_get(&format!("games?{}", page_query(this.page)))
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
    [
    ]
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
    [
    ]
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
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<GameCommentsResponseData>
    |this| {
        this.client
            .api_get(&format!(
                "games/{}/comments?{}",
                this.game_id,
                page_query(this.page)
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
    [
    ]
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
        page: i32,
    }
    [
    /// 页码，从 1 开始。
    set page: i32;
    ]
    => Result<PageData<Comment>>
    |this| {
        let data: GameCommentChildrenResponseData = this
            .client
            .api_get(&format!(
                "comments/{}/childrens?{}",
                this.comment_id,
                page_query(this.page)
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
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
    [
    ]
    => Result<()>
    |this| {
        this.client
            .api_post(&format!("comments/{}/delete", this.comment_id), json!({}))
            .await
    }
}

impl<'a> RegisterRequest<'a> {
    pub(crate) fn new(client: &'a Client, dto: RegisterDto) -> Self {
        Self { client, dto }
    }
}

impl<'a> UserProfileRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> PunchInRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> UpdateSloganRequest<'a> {
    pub(crate) fn new(client: &'a Client, slogan: String) -> Self {
        Self { client, slogan }
    }
}

impl<'a> UpdateAvatarRequest<'a> {
    pub(crate) fn new(client: &'a Client, jpeg_bytes: Vec<u8>) -> Self {
        Self { client, jpeg_bytes }
    }
}

impl<'a> CategoriesRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> CollectionsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> AnnouncementsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self {
            client,
            page: 1,
            platform: None,
        }
    }
}

impl<'a> ComicsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self {
            client,
            category: None,
            tag: None,
            author: None,
            creator_id: None,
            chinese_team: None,
            sort: Sort::SORT_DEFAULT,
            page: 1,
        }
    }
}

impl<'a> ComicsRandomRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> LeaderboardRequest<'a> {
    pub(crate) fn new(client: &'a Client, leaderboard_type: String) -> Self {
        Self {
            client,
            leaderboard_type,
        }
    }
}

impl<'a> LeaderboardOfKnightRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> ComicInfoRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self { client, comic_id }
    }
}

impl<'a> ComicEpsRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self {
            client,
            comic_id,
            page: 1,
        }
    }
}

impl<'a> ComicEpPicturesRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String, ep_order: i32) -> Self {
        Self {
            client,
            comic_id,
            ep_order,
            page: 1,
            quality: None,
        }
    }
}

impl<'a> FavouriteComicsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self {
            client,
            sort: Sort::SORT_DEFAULT,
            page: 1,
        }
    }
}

impl<'a> SwitchLikeRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self { client, comic_id }
    }
}

impl<'a> SwitchFavouriteRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self { client, comic_id }
    }
}

impl<'a> RecommendedComicIdsRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self {
            client,
            comic_id,
            limit: DEFAULT_RECOMMENDATION_LIMIT,
        }
    }
}

impl<'a> ComicCommentsRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self {
            client,
            comic_id,
            page: 1,
        }
    }
}

impl<'a> MyCommentsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client, page: 1 }
    }
}

impl<'a> CommentChildrenRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String) -> Self {
        Self {
            client,
            comment_id,
            page: 1,
        }
    }
}

impl<'a> SwitchLikeCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String) -> Self {
        Self { client, comment_id }
    }
}

impl<'a> PostCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String, content: String) -> Self {
        Self {
            client,
            comic_id,
            content,
        }
    }
}

impl<'a> PostChildCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String, content: String) -> Self {
        Self {
            client,
            comment_id,
            content,
        }
    }
}

impl<'a> ReportCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String) -> Self {
        Self { client, comment_id }
    }
}

impl<'a> AdvancedSearchRequest<'a> {
    pub(crate) fn new(client: &'a Client, keyword: String) -> Self {
        Self {
            client,
            keyword,
            sort: Sort::SORT_DEFAULT,
            page: 1,
            categories: None,
        }
    }
}

impl<'a> HotKeywordsRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

impl<'a> GamePageRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client, page: 1 }
    }
}

impl<'a> GameInfoRequest<'a> {
    pub(crate) fn new(client: &'a Client, game_id: String) -> Self {
        Self { client, game_id }
    }
}

impl<'a> SwitchLikeGameRequest<'a> {
    pub(crate) fn new(client: &'a Client, game_id: String) -> Self {
        Self { client, game_id }
    }
}

impl<'a> GameCommentsRequest<'a> {
    pub(crate) fn new(client: &'a Client, game_id: String) -> Self {
        Self {
            client,
            game_id,
            page: 1,
        }
    }
}

impl<'a> PostGameCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, game_id: String, content: String) -> Self {
        Self {
            client,
            game_id,
            content,
        }
    }
}

impl<'a> GameCommentChildrenRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String) -> Self {
        Self {
            client,
            comment_id,
            page: 1,
        }
    }
}

impl<'a> InitInfoRequest<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
}

#[allow(deprecated)]
impl<'a> ComicRecommendationRequest<'a> {
    pub(crate) fn new(client: &'a Client, comic_id: String) -> Self {
        Self { client, comic_id }
    }
}

#[allow(deprecated)]
impl<'a> ForgotPasswordRequest<'a> {
    pub(crate) fn new(client: &'a Client, email: String) -> Self {
        Self { client, email }
    }
}

#[allow(deprecated)]
impl<'a> ResetPasswordRequest<'a> {
    pub(crate) fn new(client: &'a Client, email: String, question_no: i32, answer: String) -> Self {
        Self {
            client,
            email,
            question_no,
            answer,
        }
    }
}

#[allow(deprecated)]
impl<'a> UpdatePasswordRequest<'a> {
    pub(crate) fn new(client: &'a Client, old_password: String, new_password: String) -> Self {
        Self {
            client,
            old_password,
            new_password,
        }
    }
}

#[allow(deprecated)]
impl<'a> HideCommentRequest<'a> {
    pub(crate) fn new(client: &'a Client, comment_id: String) -> Self {
        Self { client, comment_id }
    }
}
