use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::num::ParseIntError;

/// 排序方式。
#[derive(Clone, Copy, Debug)]
pub struct Sort(&'static str);

impl Sort {
    /// 默认排序。
    pub const SORT_DEFAULT: Sort = Sort("ua");
    /// 新到旧。
    pub const SORT_TIME_NEWEST: Sort = Sort("dd");
    /// 旧到新。
    pub const SORT_TIME_OLDEST: Sort = Sort("da");
    /// 最多喜欢。
    pub const SORT_LIKE_MOST: Sort = Sort("ld");
    /// 最多观看。
    pub const SORT_VIVE_MOST: Sort = Sort("vd");

    /// 请求参数中的排序值。
    pub fn as_str(&self) -> &'static str {
        self.0
    }
}

impl Default for Sort {
    fn default() -> Self {
        Sort::SORT_DEFAULT
    }
}

/// 分页数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PageData<T> {
    #[serde(deserialize_with = "fuzzy_i32")]
    pub total: i32,
    #[serde(deserialize_with = "fuzzy_i32")]
    pub limit: i32,
    #[serde(deserialize_with = "fuzzy_i32")]
    pub page: i32,
    #[serde(deserialize_with = "fuzzy_i32")]
    pub pages: i32,
    pub docs: Vec<T>,
}

/// 图片地址。完整 URL 由 [`crate::image_url`] 或 [`crate::Client::image_url`] 拼出。
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Image {
    pub original_name: String,
    pub path: String,
    pub file_server: String,
}

/// 喜欢或收藏操作的结果。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Action {
    #[serde(default = "default_string")]
    pub action: String,
}

fn fuzzy_i32<'de, D>(d: D) -> std::result::Result<i32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value: Value = serde::Deserialize::deserialize(d)?;
    if value.is_i64() {
        Ok(value.as_i64().unwrap() as i32)
    } else if value.is_string() {
        let str = value.as_str().unwrap();
        let from: std::result::Result<i32, ParseIntError> = std::str::FromStr::from_str(str);
        match from {
            Ok(from) => Ok(from),
            Err(_) => Err(serde::de::Error::custom("parse error")),
        }
    } else {
        Err(serde::de::Error::custom("type error"))
    }
}

/// 空头像，用于缺失字段的默认值。
pub fn avatar_default() -> Image {
    Image {
        file_server: "".to_string(),
        path: "".to_string(),
        original_name: "".to_string(),
    }
}

/// 空列表，用于缺失字段的默认值。
pub fn default_vec<T>() -> Vec<T> {
    vec![]
}

/// 空字符串，用于缺失字段的默认值。
pub fn default_string() -> String {
    "".to_string()
}
