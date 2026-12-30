//! 外部配置。库里不内置任何域名、版本号或密钥，全部由调用方提供。

use std::collections::HashSet;
use std::path::Path;

use reqwest::Url;
use reqwest::header::HeaderValue;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::errors::{Result, config_error};

/// 客户端配置。字段说明见 `docs/configuration.md`。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// 请求头里的应用身份。
    pub app: AppConfig,
    /// 签名参数。
    pub signing: SigningConfig,
    /// 线路列表。
    pub routes: RoutesConfig,
    /// 图片地址规则。
    pub image: ImageConfig,
    /// 主站以外的服务地址。
    pub services: ServicesConfig,
    /// 超时和判定规则。
    pub network: NetworkConfig,
}

/// 请求头里的应用身份。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    /// `app-version` 请求头。
    pub version: String,
    /// `app-build-version` 请求头。
    pub build_version: String,
    /// `app-channel` 请求头。
    pub channel: String,
    /// `app-platform` 请求头。
    pub platform: String,
    /// API 请求的 `User-Agent`。
    pub user_agent: String,
    /// `accept` 请求头。
    pub accept: String,
    /// 默认的 `image-quality` 请求头。
    pub image_quality: String,
}

/// 签名参数。
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SigningConfig {
    /// `api-key` 请求头，同时参与签名。
    pub api_key: String,
    /// HMAC-SHA256 的密钥。
    pub secret: String,
}

impl std::fmt::Debug for SigningConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SigningConfig")
            .field("api_key", &self.api_key)
            .field("secret", &"***")
            .finish()
    }
}

/// 线路列表。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoutesConfig {
    /// 创建客户端时使用的线路根域名。
    pub initial: String,
    /// API 主机的子域名前缀，API 地址为 `https://{api_prefix}.{domain}/`。
    pub api_prefix: String,
    /// 可选线路。
    pub items: Vec<RouteConfig>,
}

/// 一条线路。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RouteConfig {
    /// 显示名称。
    pub name: String,
    /// 线路根域名，线路的唯一标识。
    pub domain: String,
}

/// 图片地址规则。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageConfig {
    /// 图片路径前缀，官方为 `static`。
    pub static_path: String,
    /// 会被替换成当前线路域名的图床根域名。
    pub rewrite_domains: Vec<String>,
    /// 替换域名时固定使用的子域名，例如 `diwodiwo.xyz` 换成 `storage1.{线路域名}`。
    pub subdomain_overrides: Vec<SubdomainOverride>,
    /// 地址中包含这些关键词时不做域名替换。
    pub exclude_keywords: Vec<String>,
    /// 图片请求的 `User-Agent`。
    pub user_agent: String,
    /// 手动跟随重定向的最大次数。
    pub max_redirects: u8,
    /// 地址中包含该域名时保留重复的 `/static/static/`，官方为 `picacomic.com`。
    pub official_domain: String,
}

/// 域名替换时的子域名映射。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubdomainOverride {
    /// 原图床根域名。
    pub domain: String,
    /// 替换后使用的子域名。
    pub subdomain: String,
}

/// 主站以外的服务地址。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServicesConfig {
    /// 推荐服务地址，按顺序尝试。
    pub recommendation: Vec<String>,
    /// 候选 IP 查询服务地址，按顺序尝试。
    pub candidate_ips: Vec<String>,
    /// 初始化配置地址。
    pub init: String,
}

/// 超时和判定规则。
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NetworkConfig {
    /// API 请求和整图下载的总超时，单位秒。
    pub timeout_secs: u64,
    /// 建立连接的超时，单位秒。
    pub connect_timeout_secs: u64,
    /// 流式下载时两次读取之间允许的最长空闲时间，单位秒。
    pub read_timeout_secs: u64,
    /// 线路和 IP 测速的超时，单位秒。
    pub probe_timeout_secs: u64,
    /// 测速时视为失败的 HTTP 状态码。
    pub probe_fail_statuses: Vec<u16>,
    /// 大于等于该状态码的测速响应视为服务端错误。
    pub probe_server_error_status: u16,
    /// 测速响应为该状态码且正文包含 `probe_blocked_body` 时视为被拦截。
    pub probe_blocked_status: u16,
    /// 判断测速被拦截的正文片段，不区分大小写。
    pub probe_blocked_body: String,
    /// token 距离过期不足这么多秒时视为失效。
    pub token_early_expiry_secs: i64,
    /// 缓存的永久重定向条数上限。
    pub redirect_cache_size: usize,
}

impl Config {
    /// 从 JSON 字符串读取并校验配置。
    pub fn from_json(json: &str) -> Result<Self> {
        let value: Value =
            serde_json::from_str(json).map_err(|err| config_error(".", err.to_string()))?;
        let config = Config {
            app: section(&value, "app")?,
            signing: section(&value, "signing")?,
            routes: section(&value, "routes")?,
            image: section(&value, "image")?,
            services: section(&value, "services")?,
            network: section(&value, "network")?,
        };
        reject_unknown_top_level(&value)?;
        config.validate()?;
        Ok(config)
    }

    /// 从 JSON 文件读取并校验配置。
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|err| config_error(path.display().to_string(), err.to_string()))?;
        Self::from_json(&text)
    }

    /// 校验直接构造出来的配置。`from_json` 和 `from_file` 会自动调用。
    pub fn validate(&self) -> Result<()> {
        let app = &self.app;
        for (path, value) in [
            ("app.version", &app.version),
            ("app.build_version", &app.build_version),
            ("app.channel", &app.channel),
            ("app.platform", &app.platform),
            ("app.user_agent", &app.user_agent),
            ("app.accept", &app.accept),
            ("app.image_quality", &app.image_quality),
            ("signing.api_key", &self.signing.api_key),
            ("signing.secret", &self.signing.secret),
            ("image.user_agent", &self.image.user_agent),
        ] {
            check_header(path, value)?;
        }

        check_domain("routes.api_prefix", &self.routes.api_prefix)?;
        if self.routes.api_prefix.contains('.') {
            return Err(config_error("routes.api_prefix", "must be a single label"));
        }
        if self.routes.items.is_empty() {
            return Err(config_error(
                "routes.items",
                "must contain at least one route",
            ));
        }
        let mut domains = HashSet::new();
        for (index, route) in self.routes.items.iter().enumerate() {
            let path = format!("routes.items[{index}]");
            if route.name.trim().is_empty() {
                return Err(config_error(format!("{path}.name"), "must not be empty"));
            }
            check_domain(&format!("{path}.domain"), &route.domain)?;
            if !domains.insert(route.domain.as_str()) {
                return Err(config_error(
                    format!("{path}.domain"),
                    format!("duplicate route domain {}", route.domain),
                ));
            }
        }
        check_domain("routes.initial", &self.routes.initial)?;
        if !domains.contains(self.routes.initial.as_str()) {
            return Err(config_error(
                "routes.initial",
                "must be the domain of one route in routes.items",
            ));
        }

        let image = &self.image;
        if image.static_path.is_empty()
            || image.static_path.starts_with('/')
            || image.static_path.ends_with('/')
        {
            return Err(config_error(
                "image.static_path",
                "must not be empty or start or end with /",
            ));
        }
        for (index, domain) in image.rewrite_domains.iter().enumerate() {
            check_domain(&format!("image.rewrite_domains[{index}]"), domain)?;
        }
        for (index, item) in image.subdomain_overrides.iter().enumerate() {
            let path = format!("image.subdomain_overrides[{index}]");
            check_domain(&format!("{path}.domain"), &item.domain)?;
            check_domain(&format!("{path}.subdomain"), &item.subdomain)?;
            if item.subdomain.contains('.') {
                return Err(config_error(
                    format!("{path}.subdomain"),
                    "must be a single label",
                ));
            }
        }
        for (index, keyword) in image.exclude_keywords.iter().enumerate() {
            if keyword.is_empty() {
                return Err(config_error(
                    format!("image.exclude_keywords[{index}]"),
                    "must not be empty",
                ));
            }
        }
        check_domain("image.official_domain", &image.official_domain)?;

        let services = &self.services;
        for (index, base) in services.recommendation.iter().enumerate() {
            check_base_url(&format!("services.recommendation[{index}]"), base)?;
        }
        for (index, base) in services.candidate_ips.iter().enumerate() {
            check_base_url(&format!("services.candidate_ips[{index}]"), base)?;
        }
        check_base_url("services.init", &services.init)?;

        let network = &self.network;
        for (path, value) in [
            ("network.timeout_secs", network.timeout_secs),
            ("network.connect_timeout_secs", network.connect_timeout_secs),
            ("network.read_timeout_secs", network.read_timeout_secs),
            ("network.probe_timeout_secs", network.probe_timeout_secs),
        ] {
            if value == 0 {
                return Err(config_error(path, "must be greater than 0"));
            }
        }
        if network.token_early_expiry_secs < 0 {
            return Err(config_error(
                "network.token_early_expiry_secs",
                "must not be negative",
            ));
        }
        if network.probe_blocked_body.is_empty() {
            return Err(config_error(
                "network.probe_blocked_body",
                "must not be empty",
            ));
        }
        Ok(())
    }

    pub(crate) fn route(&self, domain: &str) -> Option<&RouteConfig> {
        self.routes
            .items
            .iter()
            .find(|route| route.domain == domain)
    }
}

fn section<T: DeserializeOwned>(value: &Value, name: &str) -> Result<T> {
    let object = value
        .as_object()
        .ok_or_else(|| config_error(".", "config must be a JSON object"))?;
    let part = object
        .get(name)
        .ok_or_else(|| config_error(name, "missing field"))?;
    serde_json::from_value(part.clone()).map_err(|err| config_error(name, err.to_string()))
}

fn reject_unknown_top_level(value: &Value) -> Result<()> {
    const KNOWN: [&str; 6] = ["app", "signing", "routes", "image", "services", "network"];
    if let Some(object) = value.as_object() {
        for key in object.keys() {
            if !KNOWN.contains(&key.as_str()) {
                return Err(config_error(key, "unknown field"));
            }
        }
    }
    let _: Option<&Map<String, Value>> = None;
    Ok(())
}

fn check_header(path: &str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(config_error(path, "must not be empty"));
    }
    HeaderValue::from_str(value)
        .map(|_| ())
        .map_err(|_| config_error(path, "must be a valid HTTP header value"))
}

/// 校验根域名：小写字母、数字、`-` 和 `.`，不以点开头或结尾。
pub(crate) fn check_domain(path: &str, domain: &str) -> Result<()> {
    let valid = !domain.is_empty()
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
        && domain
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.');
    if valid {
        Ok(())
    } else {
        Err(config_error(
            path,
            "must be a lowercase domain such as example.com",
        ))
    }
}

fn check_base_url(path: &str, value: &str) -> Result<()> {
    let url = Url::parse(value).map_err(|err| config_error(path, err.to_string()))?;
    if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
        return Err(config_error(path, "must be an http or https URL"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Error;

    const SAMPLE: &str = include_str!("../examples/config.2.6.79.json");

    #[test]
    fn sample_config_is_valid() {
        let config = Config::from_json(SAMPLE).unwrap();
        assert_eq!(config.routes.initial, "picacomic.com");
    }

    #[test]
    fn missing_field_reports_its_section() {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["app"].as_object_mut().unwrap().remove("version");
        let err = Config::from_json(&value.to_string()).unwrap_err();
        assert!(err.to_string().starts_with("config app:"), "{err}");
        assert!(err.to_string().contains("version"), "{err}");
    }

    #[test]
    fn unknown_field_is_rejected() {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["network"]["extra"] = serde_json::json!(1);
        let err = Config::from_json(&value.to_string()).unwrap_err();
        assert!(err.to_string().contains("network"), "{err}");
    }

    #[test]
    fn duplicate_route_domain_is_rejected() {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["routes"]["items"][1]["domain"] = serde_json::json!("picacomic.com");
        let err = Config::from_json(&value.to_string()).unwrap_err();
        assert!(err.to_string().contains("routes.items[1].domain"), "{err}");
    }

    #[test]
    fn secret_is_hidden_in_debug() {
        let config = Config::from_json(SAMPLE).unwrap();
        let debug = format!("{:?}", config.signing);
        assert!(!debug.contains(&config.signing.secret));
    }

    #[test]
    fn invalid_initial_route_is_rejected() {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value["routes"]["initial"] = serde_json::json!("nowhere.example");
        assert!(Config::from_json(&value.to_string()).is_err());
    }

    #[test]
    fn missing_section_is_reported() {
        let mut value: Value = serde_json::from_str(SAMPLE).unwrap();
        value.as_object_mut().unwrap().remove("services");
        let err = Config::from_json(&value.to_string()).unwrap_err();
        assert!(matches!(err, Error::Config { .. }));
        assert!(err.to_string().contains("services"), "{err}");
    }
}
