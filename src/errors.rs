use thiserror::Error;

/// SDK 所有方法共用的结果类型。
pub type Result<T> = std::result::Result<T, Error>;

/// SDK 返回的错误。
#[derive(Debug, Error)]
pub enum Error {
    /// 配置缺失、格式错误或取值无效。`path` 是出错字段的路径，例如 `routes.items[1].domain`。
    #[error("config {path}: {message}")]
    Config { path: String, message: String },

    /// 创建客户端或修改线路时传入的参数无效。
    #[error("invalid argument: {0}")]
    InvalidArgument(String),

    /// 服务端返回了非 2xx 状态，或者响应里的业务码不是 200。
    ///
    /// `status` 是 HTTP 状态码，`code` 是响应 JSON 里的 `code`，`error` 是响应里的 `error` 字段。
    #[error("http {status}: {message}")]
    Http {
        status: u16,
        code: Option<i64>,
        error: Option<String>,
        message: String,
    },

    /// 带 token 的请求返回 401，登录状态已经失效，需要重新登录。
    #[error("unauthorized: {message}")]
    Unauthorized { message: String },

    /// 响应内容无法解析成预期的数据。
    #[error("deserialize error: {0}")]
    Deserialize(String),

    /// 连接、超时或读取响应失败。
    #[error("network error: {0}")]
    Network(String),

    /// 当前没有可用的 token。
    #[error("not logged in")]
    NotLoggedIn,
}

pub(crate) fn config_error(path: impl Into<String>, message: impl Into<String>) -> Error {
    Error::Config {
        path: path.into(),
        message: message.into(),
    }
}

pub(crate) fn network_error(err: reqwest::Error) -> Error {
    let mut message = err.to_string();
    let mut source = std::error::Error::source(&err);
    while let Some(err) = source {
        message.push_str(": ");
        message.push_str(&err.to_string());
        source = err.source();
    }
    Error::Network(message)
}
