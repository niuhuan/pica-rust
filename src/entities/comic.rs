use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::entities::common::{Image, PageData, avatar_default};

/// 分类列表的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CategoriesResponseData {
    pub categories: Vec<Category>,
}

/// 一个漫画分类。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    /// 网页分类可能没有 `_id`。
    #[serde(default, rename = "_id")]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub thumb: Image,
    #[serde(default, rename = "isWeb")]
    pub is_web: bool,
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub link: String,
}

fn default_true() -> bool {
    true
}

/// 漫画列表的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicListResponseData {
    pub comics: Vec<ComicSimple>,
}

/// 漫画分页的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicPageResponseData {
    pub comics: PageData<ComicSimple>,
}

/// 漫画详情的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicInfoResponseData {
    pub comic: ComicInfo,
}

/// 章节分页的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicEpsResponseData {
    pub eps: PageData<ComicEp>,
}

/// 章节图片分页的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicEpPicturePageResponseData {
    pub pages: PageData<ComicEpPicture>,
}

/// 搜索结果的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicSearchResponseData {
    pub comics: PageData<ComicInSearch>,
}

/// 首页合集的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CollectionsResponseData {
    pub collections: Vec<Collection>,
}

/// 列表中的漫画摘要。
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComicSimple {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    pub pages_count: i32,
    pub eps_count: i32,
    pub finished: bool,
    pub categories: Vec<String>,
    pub thumb: Image,
    #[serde(default)]
    pub likes_count: i32,
}

/// 漫画详情。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicInfo {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub author: String,
    pub pages_count: i32,
    pub eps_count: i32,
    pub finished: bool,
    pub categories: Vec<String>,
    pub thumb: Image,
    #[serde(default)]
    pub likes_count: i32,
    #[serde(rename = "_creator")]
    pub creator: Creator,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub chinese_team: String,
    pub tags: Vec<String>,
    #[serde(rename = "updated_at")]
    pub updated_at: Timestamp,
    #[serde(rename = "created_at")]
    pub created_at: String,
    pub allow_download: bool,
    pub views_count: i32,
    pub is_liked: bool,
    pub comments_count: i32,
}

/// 搜索结果中的漫画。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ComicInSearch {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(default)]
    pub author: String,
    pub categories: Vec<String>,
    #[serde(default, rename = "chineseTeam")]
    pub chinese_team: String,
    pub created_at: String,
    #[serde(default)]
    pub description: String,
    pub finished: bool,
    #[serde(rename = "likesCount")]
    pub likes_count: i64,
    pub tags: Vec<String>,
    pub thumb: Image,
    pub title: String,
    #[serde(rename = "totalLikes")]
    pub total_likes: Option<i64>,
    #[serde(rename = "totalViews")]
    pub total_views: Option<i64>,
    pub updated_at: String,
}

/// 一个章节。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicEp {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    pub order: i32,
    #[serde(rename = "updated_at")]
    pub updated_at: Timestamp,
}

/// 漫画上传者。
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Creator {
    #[serde(rename = "_id")]
    pub id: String,
    pub gender: String,
    pub name: String,
    pub title: String,
    pub verified: Option<bool>,
    pub exp: i32,
    pub level: i32,
    pub characters: Vec<String>,
    #[serde(default = "avatar_default")]
    pub avatar: Image,
    #[serde(default)]
    pub slogan: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub character: String,
}

/// 章节中的一张图片。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ComicEpPicture {
    #[serde(rename = "_id")]
    pub id: String,
    pub media: Image,
}

/// 首页上的一组推荐漫画。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub title: String,
    pub comics: Vec<ComicSimple>,
}

/// 骑士榜上的用户。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Knight {
    #[serde(flatten)]
    pub creator: Creator,
    #[serde(rename = "comicsUploaded")]
    pub comics_uploaded: i64,
}

/// 骑士榜的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LeaderboardOfKnightResponseData {
    pub users: Vec<Knight>,
}

/// 热搜词的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HotKeywordsResponseData {
    pub keywords: Vec<String>,
}

/// 公告分页的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct AnnouncementsResponseData {
    pub announcements: PageData<Announcement>,
}

/// 一条公告。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Announcement {
    #[serde(rename = "_id")]
    pub id: String,
    pub title: String,
    pub content: String,
    pub thumb: Option<Image>,
}

/// 推荐服务的响应。`code` 为 1 表示成功。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RecommendationResponse {
    pub code: i64,
    pub count: i64,
    pub recommendations: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_accept_web_entries_without_id() {
        let data: CategoriesResponseData = serde_json::from_value(serde_json::json!({
            "categories": [
                {
                    "active": true,
                    "isWeb": true,
                    "link": "https://example.com",
                    "thumb": {"fileServer": "https://diwodiwo.xyz/static", "originalName": "help.jpg", "path": "help.jpg"},
                    "title": "援助"
                },
                {
                    "_id": "5821859b5f6b9a4f93dbf6e9",
                    "description": "未知",
                    "thumb": {"fileServer": "https://storage1.picacomic.com", "originalName": "translate.png", "path": "f.png"},
                    "title": "嗶咔漢化"
                }
            ]
        }))
        .unwrap();
        assert_eq!(data.categories.len(), 2);
        assert!(data.categories[0].is_web);
        assert!(data.categories[0].id.is_empty());
        assert_eq!(data.categories[1].id, "5821859b5f6b9a4f93dbf6e9");
        assert!(data.categories[1].link.is_empty());
    }
}
