use serde::{Deserialize, Serialize};

/// 注册请求。`email` 是登录名，不一定是邮箱。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RegisterDto {
    pub email: String,
    pub password: String,
    pub name: String,
    pub birthday: String,
    pub gender: String,
    pub answer1: String,
    pub answer2: String,
    pub answer3: String,
    pub question1: String,
    pub question2: String,
    pub question3: String,
}

/// 登录成功后的数据。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponseData {
    pub token: String,
}

/// 找回密码时返回的密保问题。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ForgotPasswordResult {
    pub question1: String,
    pub question2: String,
    pub question3: String,
}

/// 重置密码后返回的新密码。
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ResetPasswordResult {
    pub password: String,
}
