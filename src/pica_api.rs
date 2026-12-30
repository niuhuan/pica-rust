//! 业务接口。

use reqwest::Url;
use serde_json::json;

use crate::entities::builder::ComicsBuilder;
use crate::entities::*;
use crate::errors::{Error, Result};
use crate::pica_client::Client;

/// 推荐服务一次最多返回的条数由调用方决定，官方客户端使用 6。
pub const DEFAULT_RECOMMENDATION_LIMIT: u32 = 6;

impl Client {
    /// 注册。`email` 是登录名，不一定是邮箱。
    pub async fn register(&self, register_dto: RegisterDto) -> Result<()> {
        self.api_post("auth/register", json!(register_dto)).await
    }

    /// 当前用户信息。
    pub async fn user_profile(&self) -> Result<UserProfile> {
        let data: UserProfileResponseData = self.api_get("users/profile").await?;
        Ok(data.user)
    }

    /// 每日打卡。
    pub async fn punch_in(&self) -> Result<PunchStatus> {
        let data: PunchResponseData = self.api_post("users/punch-in", json!({})).await?;
        Ok(data.res)
    }

    /// 修改签名。
    pub async fn update_slogan(&self, slogan: String) -> Result<()> {
        self.api_put("users/profile", json!({ "slogan": slogan }))
            .await
    }

    /// 修改头像，传入 JPEG 字节。
    pub async fn update_avatar(&self, jpeg_bytes: Vec<u8>) -> Result<()> {
        let encoded = data_encoding::BASE64.encode(&jpeg_bytes);
        self.api_put(
            "users/avatar",
            json!({ "avatar": format!("data:image/jpeg;base64,{encoded}") }),
        )
        .await
    }

    /// 分类列表。
    pub async fn categories(&self) -> Result<Vec<Category>> {
        let data: CategoriesResponseData = self.api_get("categories").await?;
        Ok(data.categories)
    }

    /// 首页推荐合集。
    pub async fn collections(&self) -> Result<Vec<Collection>> {
        let data: CollectionsResponseData = self.api_get("collections").await?;
        Ok(data.collections)
    }

    /// 公告。`platform` 通常与配置中的 `app.platform` 相同。
    pub async fn announcements(&self, page: i32, platform: &str) -> Result<PageData<Announcement>> {
        let query = Url::parse_with_params(
            "http://localhost/",
            [
                ("page", page.to_string()),
                ("platform", platform.to_string()),
            ],
        )
        .map_err(|err| Error::InvalidArgument(err.to_string()))?;
        let path = format!("announcements?{}", query.query().unwrap_or_default());
        let data: AnnouncementsResponseData = self.api_get(&path).await?;
        Ok(data.announcements)
    }

    /// 漫画分页。
    #[allow(clippy::too_many_arguments)]
    pub async fn comics(
        &self,
        category: Option<String>,
        tag: Option<String>,
        author: Option<String>,
        creator_id: Option<String>,
        chinese_team: Option<String>,
        sort: Sort,
        page: i32,
    ) -> Result<PageData<ComicSimple>> {
        let mut url = Url::parse("http://localhost/comics")
            .map_err(|err| Error::InvalidArgument(err.to_string()))?;
        {
            let mut query = url.query_pairs_mut();
            if let Some(category) = category {
                query.append_pair("c", &category);
            }
            if let Some(tag) = tag {
                query.append_pair("t", &tag);
            }
            if let Some(author) = author {
                query.append_pair("a", &author);
            }
            if let Some(creator_id) = creator_id {
                query.append_pair("ca", &creator_id);
            }
            if let Some(ct) = chinese_team {
                query.append_pair("ct", &ct);
            }
            query.append_pair("s", sort.as_str());
            query.append_pair("page", &page.to_string());
        }
        let path = format!("comics?{}", url.query().unwrap_or_default());
        let data: ComicPageResponseData = self.api_get(&path).await?;
        Ok(data.comics)
    }

    /// 漫画分页的链式写法。
    pub fn comics_builder(&self) -> ComicsBuilder<'_> {
        ComicsBuilder::new(self)
    }

    /// 随机漫画。
    pub async fn comics_random(&self) -> Result<Vec<ComicSimple>> {
        let data: ComicListResponseData = self.api_get("comics/random").await?;
        Ok(data.comics)
    }

    /// 漫画排行榜。`leaderboard_type` 为 `H24`、`D7` 或 `D30`。
    pub async fn leaderboard(&self, leaderboard_type: &str) -> Result<Vec<ComicSimple>> {
        let path = format!("comics/leaderboard?tt={leaderboard_type}&ct=VC");
        let data: ComicListResponseData = self.api_get(&path).await?;
        Ok(data.comics)
    }

    /// 骑士榜。
    pub async fn leaderboard_of_knight(&self) -> Result<Vec<Knight>> {
        let data: LeaderboardOfKnightResponseData =
            self.api_get("comics/knight-leaderboard").await?;
        Ok(data.users)
    }

    /// 漫画详情。
    pub async fn comic_info(&self, comic_id: String) -> Result<ComicInfo> {
        let data: ComicInfoResponseData = self.api_get(&format!("comics/{comic_id}")).await?;
        Ok(data.comic)
    }

    /// 漫画章节分页。
    pub async fn comic_eps(&self, comic_id: String, page: i32) -> Result<PageData<ComicEp>> {
        let data: ComicEpsResponseData = self
            .api_get(&format!("comics/{comic_id}/eps?page={page}"))
            .await?;
        Ok(data.eps)
    }

    /// 章节图片分页，使用配置中的默认画质。
    pub async fn comic_ep_pictures(
        &self,
        comic_id: String,
        ep_order: i32,
        page: i32,
    ) -> Result<PageData<ComicEpPicture>> {
        let data: ComicEpPicturePageResponseData = self
            .api_get(&format!(
                "comics/{comic_id}/order/{ep_order}/pages?page={page}"
            ))
            .await?;
        Ok(data.pages)
    }

    /// 章节图片分页，指定画质：`low`、`medium`、`high` 或 `original`。
    pub async fn comic_ep_pictures_with_quality(
        &self,
        comic_id: String,
        ep_order: i32,
        page: i32,
        image_quality: &str,
    ) -> Result<PageData<ComicEpPicture>> {
        let data: ComicEpPicturePageResponseData = self
            .api_get_with_quality(
                &format!("comics/{comic_id}/order/{ep_order}/pages?page={page}"),
                image_quality,
            )
            .await?;
        Ok(data.pages)
    }

    /// 收藏的漫画分页。
    pub async fn favourite_comics(&self, sort: Sort, page: i32) -> Result<PageData<ComicSimple>> {
        let data: ComicPageResponseData = self
            .api_get(&format!("users/favourite?s={}&page={page}", sort.as_str()))
            .await?;
        Ok(data.comics)
    }

    /// 喜欢或取消喜欢漫画。
    pub async fn switch_like(&self, comic_id: String) -> Result<Action> {
        self.api_post(&format!("comics/{comic_id}/like"), json!({}))
            .await
    }

    /// 收藏或取消收藏漫画。
    pub async fn switch_favourite(&self, comic_id: String) -> Result<Action> {
        self.api_post(&format!("comics/{comic_id}/favourite"), json!({}))
            .await
    }

    /// 推荐服务给出的漫画 ID。服务按配置顺序尝试，返回的 ID 需要再调用 [`comic_info`](Client::comic_info) 获取详情。
    pub async fn recommended_comic_ids(&self, comic_id: &str, limit: u32) -> Result<Vec<String>> {
        let urls: Vec<String> = self
            .config()
            .services
            .recommendation
            .iter()
            .map(|base| {
                format!(
                    "{}/picacomic/rec/{comic_id}?limit={limit}",
                    base.trim_end_matches('/')
                )
            })
            .collect();
        let mut last = Error::Deserialize("no recommendation service configured".into());
        for url in urls {
            match self.plain_get_json(&url).await {
                Ok(value) => {
                    let response: RecommendationResponse = serde_json::from_value(value)
                        .map_err(|err| Error::Deserialize(err.to_string()))?;
                    // 推荐服务用 code == 1 表示成功。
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

    /// 漫画评论分页。
    pub async fn comic_comments(&self, comic_id: String, page: i32) -> Result<CommentsResponse> {
        self.api_get(&format!("comics/{comic_id}/comments?page={page}"))
            .await
    }

    /// 我的评论分页。
    pub async fn my_comments(&self, page: i32) -> Result<PageData<MyComment>> {
        let data: MyCommentsResponseData = self
            .api_get(&format!("users/my-comments?page={page}"))
            .await?;
        Ok(data.comments)
    }

    /// 子评论分页。
    pub async fn comment_children(
        &self,
        comment_id: String,
        page: i32,
    ) -> Result<PageData<Comment>> {
        let data: CommentChildrenResponseData = self
            .api_get(&format!("comments/{comment_id}/childrens?page={page}"))
            .await?;
        Ok(data.comments)
    }

    /// 喜欢或取消喜欢评论。
    pub async fn switch_like_comment(&self, comment_id: String) -> Result<Action> {
        self.api_post(&format!("comments/{comment_id}/like"), json!({}))
            .await
    }

    /// 发表漫画评论。
    pub async fn post_comment(&self, comic_id: String, content: String) -> Result<()> {
        self.api_post(
            &format!("comics/{comic_id}/comments"),
            json!({ "content": content }),
        )
        .await
    }

    /// 回复评论。
    pub async fn post_child_comment(&self, comment_id: String, content: String) -> Result<()> {
        self.api_post(
            &format!("comments/{comment_id}"),
            json!({ "content": content }),
        )
        .await
    }

    /// 举报评论。官方客户端发送空的 JSON 对象。
    pub async fn report_comment(&self, comment_id: String) -> Result<()> {
        self.api_post(&format!("comments/{comment_id}/report"), json!({}))
            .await
    }

    /// 搜索漫画。
    pub async fn advanced_search(
        &self,
        content: String,
        sort: Sort,
        page: i32,
        categories: Option<Vec<String>>,
    ) -> Result<ComicSearchResponseData> {
        let mut payload = serde_json::Map::new();
        payload.insert("keyword".into(), json!(content));
        payload.insert("sort".into(), json!(sort.as_str()));
        if let Some(categories) = categories
            && !categories.is_empty()
        {
            payload.insert("categories".into(), json!(categories));
        }
        self.api_post(
            &format!("comics/advanced-search?page={page}"),
            serde_json::Value::Object(payload),
        )
        .await
    }

    /// 热搜词。
    pub async fn hot_keywords(&self) -> Result<Vec<String>> {
        let data: HotKeywordsResponseData = self.api_get("keywords").await?;
        Ok(data.keywords)
    }

    /// 游戏分页。
    pub async fn game_page(&self, page: i32) -> Result<PageData<GameSimple>> {
        let data: GamePageResponseData = self.api_get(&format!("games?page={page}")).await?;
        Ok(data.games)
    }

    /// 游戏详情。
    pub async fn game_info(&self, game_id: String) -> Result<GameInfo> {
        let data: GameInfoResponseData = self.api_get(&format!("games/{game_id}")).await?;
        Ok(data.game)
    }

    /// 喜欢或取消喜欢游戏。
    pub async fn switch_like_game(&self, game_id: String) -> Result<Action> {
        self.api_post(&format!("games/{game_id}/like"), json!({}))
            .await
    }

    /// 游戏评论分页。
    pub async fn game_comments(
        &self,
        game_id: String,
        page: i32,
    ) -> Result<GameCommentsResponseData> {
        self.api_get(&format!("games/{game_id}/comments?page={page}"))
            .await
    }

    /// 发表游戏评论。
    pub async fn post_game_comment(&self, game_id: String, content: String) -> Result<()> {
        self.api_post(
            &format!("games/{game_id}/comments"),
            json!({ "content": content }),
        )
        .await
    }

    /// 游戏子评论分页。
    pub async fn game_comment_children(
        &self,
        comment_id: String,
        page: i32,
    ) -> Result<PageData<Comment>> {
        let data: GameCommentChildrenResponseData = self
            .api_get(&format!("comments/{comment_id}/childrens?page={page}"))
            .await?;
        Ok(data.comments)
    }

    /// 初始化配置。请求不带签名和 token。
    pub async fn init_info(&self) -> Result<InitInfo> {
        let value = self.plain_get_json(&self.config().services.init).await?;
        serde_json::from_value(value).map_err(|err| Error::Deserialize(err.to_string()))
    }

    /// 旧版相关推荐。2.6.79 已改用推荐服务。
    #[deprecated(note = "2.6.79 使用 recommended_comic_ids")]
    pub async fn comic_recommendation(&self, comic_id: String) -> Result<Vec<ComicSimple>> {
        let data: ComicListResponseData = self
            .api_get(&format!("comics/{comic_id}/recommendation"))
            .await?;
        Ok(data.comics)
    }

    /// 找回密码，获取密保问题。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub async fn forgot_password(&self, email: String) -> Result<ForgotPasswordResult> {
        self.api_post("auth/forgot-password", json!({ "email": email }))
            .await
    }

    /// 用密保答案重置密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub async fn reset_password(
        &self,
        email: String,
        question_no: i32,
        answer: String,
    ) -> Result<ResetPasswordResult> {
        self.api_post(
            "auth/reset-password",
            json!({ "email": email, "questionNo": question_no, "answer": answer }),
        )
        .await
    }

    /// 修改密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub async fn update_password(&self, old_password: String, new_password: String) -> Result<()> {
        self.api_put(
            "users/password",
            json!({ "old_password": old_password, "new_password": new_password }),
        )
        .await
    }

    /// 隐藏评论，管理员接口。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    pub async fn hide_comment(&self, comment_id: String) -> Result<()> {
        self.api_post(&format!("comments/{comment_id}/delete"), json!({}))
            .await
    }
}
