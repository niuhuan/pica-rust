//! 业务接口。

use crate::entities::*;
use crate::pica_client::Client;

impl Client {
    /// 注册。`email` 是登录名，不一定是邮箱。
    pub fn register(&self, register_dto: RegisterDto) -> RegisterRequest<'_> {
        RegisterRequest::new(self, register_dto)
    }

    /// 当前用户信息。
    pub fn user_profile(&self) -> UserProfileRequest<'_> {
        UserProfileRequest::new(self)
    }

    /// 每日打卡。
    pub fn punch_in(&self) -> PunchInRequest<'_> {
        PunchInRequest::new(self)
    }

    /// 修改签名。
    pub fn update_slogan(&self, slogan: impl Into<String>) -> UpdateSloganRequest<'_> {
        UpdateSloganRequest::new(self, slogan.into())
    }

    /// 修改头像，传入 JPEG 字节。
    pub fn update_avatar(&self, jpeg_bytes: Vec<u8>) -> UpdateAvatarRequest<'_> {
        UpdateAvatarRequest::new(self, jpeg_bytes)
    }

    /// 分类列表。
    pub fn categories(&self) -> CategoriesRequest<'_> {
        CategoriesRequest::new(self)
    }

    /// 首页推荐合集。
    pub fn collections(&self) -> CollectionsRequest<'_> {
        CollectionsRequest::new(self)
    }

    /// 公告。未设置 `platform` 时使用配置中的 `app.platform`。
    pub fn announcements(&self) -> AnnouncementsRequest<'_> {
        AnnouncementsRequest::new(self)
    }

    /// 漫画分页。
    pub fn comics(&self) -> ComicsRequest<'_> {
        ComicsRequest::new(self)
    }

    /// 随机漫画。
    pub fn comics_random(&self) -> ComicsRandomRequest<'_> {
        ComicsRandomRequest::new(self)
    }

    /// 漫画排行榜。`leaderboard_type` 为 `H24`、`D7` 或 `D30`。
    pub fn leaderboard(&self, leaderboard_type: impl Into<String>) -> LeaderboardRequest<'_> {
        LeaderboardRequest::new(self, leaderboard_type.into())
    }

    /// 骑士榜。
    pub fn leaderboard_of_knight(&self) -> LeaderboardOfKnightRequest<'_> {
        LeaderboardOfKnightRequest::new(self)
    }

    /// 漫画详情。
    pub fn comic_info(&self, comic_id: impl Into<String>) -> ComicInfoRequest<'_> {
        ComicInfoRequest::new(self, comic_id.into())
    }

    /// 漫画章节分页。
    pub fn comic_eps(&self, comic_id: impl Into<String>) -> ComicEpsRequest<'_> {
        ComicEpsRequest::new(self, comic_id.into())
    }

    /// 章节图片分页。未设置画质时使用配置中的默认画质。
    pub fn comic_ep_pictures(
        &self,
        comic_id: impl Into<String>,
        ep_order: i32,
    ) -> ComicEpPicturesRequest<'_> {
        ComicEpPicturesRequest::new(self, comic_id.into(), ep_order)
    }

    /// 收藏的漫画分页。
    pub fn favourite_comics(&self) -> FavouriteComicsRequest<'_> {
        FavouriteComicsRequest::new(self)
    }

    /// 喜欢或取消喜欢漫画。
    pub fn switch_like(&self, comic_id: impl Into<String>) -> SwitchLikeRequest<'_> {
        SwitchLikeRequest::new(self, comic_id.into())
    }

    /// 收藏或取消收藏漫画。
    pub fn switch_favourite(&self, comic_id: impl Into<String>) -> SwitchFavouriteRequest<'_> {
        SwitchFavouriteRequest::new(self, comic_id.into())
    }

    /// 推荐服务给出的漫画 ID。返回的 ID 需要再调用 [`comic_info`](Client::comic_info) 获取详情。
    pub fn recommended_comic_ids(
        &self,
        comic_id: impl Into<String>,
    ) -> RecommendedComicIdsRequest<'_> {
        RecommendedComicIdsRequest::new(self, comic_id.into())
    }

    /// 漫画评论分页。
    pub fn comic_comments(&self, comic_id: impl Into<String>) -> ComicCommentsRequest<'_> {
        ComicCommentsRequest::new(self, comic_id.into())
    }

    /// 我的评论分页。
    pub fn my_comments(&self) -> MyCommentsRequest<'_> {
        MyCommentsRequest::new(self)
    }

    /// 子评论分页。
    pub fn comment_children(&self, comment_id: impl Into<String>) -> CommentChildrenRequest<'_> {
        CommentChildrenRequest::new(self, comment_id.into())
    }

    /// 喜欢或取消喜欢评论。
    pub fn switch_like_comment(
        &self,
        comment_id: impl Into<String>,
    ) -> SwitchLikeCommentRequest<'_> {
        SwitchLikeCommentRequest::new(self, comment_id.into())
    }

    /// 发表漫画评论。
    pub fn post_comment(
        &self,
        comic_id: impl Into<String>,
        content: impl Into<String>,
    ) -> PostCommentRequest<'_> {
        PostCommentRequest::new(self, comic_id.into(), content.into())
    }

    /// 回复评论。
    pub fn post_child_comment(
        &self,
        comment_id: impl Into<String>,
        content: impl Into<String>,
    ) -> PostChildCommentRequest<'_> {
        PostChildCommentRequest::new(self, comment_id.into(), content.into())
    }

    /// 举报评论。官方客户端发送空的 JSON 对象。
    pub fn report_comment(&self, comment_id: impl Into<String>) -> ReportCommentRequest<'_> {
        ReportCommentRequest::new(self, comment_id.into())
    }

    /// 搜索漫画。
    pub fn advanced_search(&self, keyword: impl Into<String>) -> AdvancedSearchRequest<'_> {
        AdvancedSearchRequest::new(self, keyword.into())
    }

    /// 热搜词。
    pub fn hot_keywords(&self) -> HotKeywordsRequest<'_> {
        HotKeywordsRequest::new(self)
    }

    /// 游戏分页。
    pub fn game_page(&self) -> GamePageRequest<'_> {
        GamePageRequest::new(self)
    }

    /// 游戏详情。
    pub fn game_info(&self, game_id: impl Into<String>) -> GameInfoRequest<'_> {
        GameInfoRequest::new(self, game_id.into())
    }

    /// 喜欢或取消喜欢游戏。
    pub fn switch_like_game(&self, game_id: impl Into<String>) -> SwitchLikeGameRequest<'_> {
        SwitchLikeGameRequest::new(self, game_id.into())
    }

    /// 游戏评论分页。
    pub fn game_comments(&self, game_id: impl Into<String>) -> GameCommentsRequest<'_> {
        GameCommentsRequest::new(self, game_id.into())
    }

    /// 发表游戏评论。
    pub fn post_game_comment(
        &self,
        game_id: impl Into<String>,
        content: impl Into<String>,
    ) -> PostGameCommentRequest<'_> {
        PostGameCommentRequest::new(self, game_id.into(), content.into())
    }

    /// 游戏子评论分页。
    pub fn game_comment_children(
        &self,
        comment_id: impl Into<String>,
    ) -> GameCommentChildrenRequest<'_> {
        GameCommentChildrenRequest::new(self, comment_id.into())
    }

    /// 初始化配置。请求不带签名和 token。
    pub fn init_info(&self) -> InitInfoRequest<'_> {
        InitInfoRequest::new(self)
    }

    /// 旧版相关推荐。2.6.79 已改用推荐服务。
    #[deprecated(note = "2.6.79 使用 recommended_comic_ids")]
    #[allow(deprecated)]
    pub fn comic_recommendation(
        &self,
        comic_id: impl Into<String>,
    ) -> ComicRecommendationRequest<'_> {
        ComicRecommendationRequest::new(self, comic_id.into())
    }

    /// 找回密码，获取密保问题。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    #[allow(deprecated)]
    pub fn forgot_password(&self, email: impl Into<String>) -> ForgotPasswordRequest<'_> {
        ForgotPasswordRequest::new(self, email.into())
    }

    /// 用密保答案重置密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    #[allow(deprecated)]
    pub fn reset_password(
        &self,
        email: impl Into<String>,
        question_no: i32,
        answer: impl Into<String>,
    ) -> ResetPasswordRequest<'_> {
        ResetPasswordRequest::new(self, email.into(), question_no, answer.into())
    }

    /// 修改密码。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    #[allow(deprecated)]
    pub fn update_password(
        &self,
        old_password: impl Into<String>,
        new_password: impl Into<String>,
    ) -> UpdatePasswordRequest<'_> {
        UpdatePasswordRequest::new(self, old_password.into(), new_password.into())
    }

    /// 隐藏评论，管理员接口。2.6.79 中已不再使用。
    #[deprecated(note = "2.6.79 中已不再使用")]
    #[allow(deprecated)]
    pub fn hide_comment(&self, comment_id: impl Into<String>) -> HideCommentRequest<'_> {
        HideCommentRequest::new(self, comment_id.into())
    }
}
