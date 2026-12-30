use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::entities::common::{Image, avatar_default, default_string};

/// 个人信息接口的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UserProfileResponseData {
    pub user: UserProfile,
}

/// 打卡接口的响应数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PunchResponseData {
    pub res: PunchStatus,
}

/// 当前用户的个人信息。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    #[serde(rename = "_id")]
    pub id: String,
    pub gender: String,
    pub name: String,
    pub title: String,
    pub verified: bool,
    pub exp: i32,
    pub level: i32,
    pub characters: Vec<String>,
    #[serde(default = "avatar_default")]
    pub avatar: Image,
    pub birthday: String,
    pub email: String,
    #[serde(rename = "created_at")]
    pub created_at: Timestamp,
    pub is_punched: bool,
}

/// 打卡结果。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PunchStatus {
    #[serde(default = "default_string")]
    pub status: String,
    #[serde(default = "default_string")]
    pub punch_in_last_day: String,
}
