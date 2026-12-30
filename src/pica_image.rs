//! 图片地址拼接、域名替换和下载。

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use reqwest::Url;
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, LOCATION, USER_AGENT};
use reqwest::redirect::Policy;

use crate::errors::{Error, Result, network_error};
use crate::settings::ImageConfig;

/// 按官方规则拼出图片地址，并把已知图床换成 `route_domain`。
///
/// `file_server` 为空且 `path` 是本地地址时原样返回 `path`。
pub fn image_url(
    config: &ImageConfig,
    route_domain: &str,
    file_server: &str,
    path: &str,
) -> String {
    if file_server.is_empty() && (path.starts_with("file://") || path.starts_with("content://")) {
        return path.to_string();
    }
    let joined = join_static(file_server, &config.static_path, path);
    if is_excluded(config, &joined) {
        return joined;
    }
    let rewritten = match Url::parse(&joined) {
        Ok(url) if url.host_str().is_some_and(|host| is_excluded(config, host)) => joined.clone(),
        Ok(mut url) => {
            let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
            match replacement_host(config, &host, route_domain) {
                Some(new_host) if url.set_host(Some(&new_host)).is_ok() => url.to_string(),
                _ => joined.clone(),
            }
        }
        Err(_) => joined.clone(),
    };
    collapse_static(&rewritten, &config.static_path, &config.official_domain)
}

fn join_static(server: &str, static_path: &str, path: &str) -> String {
    let server = server.trim_end_matches('/');
    let base = if server.ends_with(&format!("/{static_path}")) || server == static_path {
        server.to_string()
    } else {
        format!("{server}/{static_path}")
    };
    format!("{base}/{}", path.trim_start_matches('/'))
}

fn is_excluded(config: &ImageConfig, text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    config
        .exclude_keywords
        .iter()
        .any(|keyword| lower.contains(&keyword.to_ascii_lowercase()))
}

fn in_zone(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{domain}"))
}

fn replacement_host(config: &ImageConfig, host: &str, route_domain: &str) -> Option<String> {
    if route_domain.is_empty() {
        return None;
    }
    // 先匹配最长的域名，避免子域名被更短的规则抢走。
    let mut domains: Vec<&String> = config.rewrite_domains.iter().collect();
    domains.sort_by_key(|domain| std::cmp::Reverse(domain.len()));
    let domain = domains.into_iter().find(|domain| in_zone(host, domain))?;
    if let Some(rule) = config
        .subdomain_overrides
        .iter()
        .find(|rule| in_zone(host, &rule.domain))
    {
        return Some(format!("{}.{route_domain}", rule.subdomain));
    }
    Some(format!(
        "{}{route_domain}",
        &host[..host.len() - domain.len()]
    ))
}

/// 合并路径里重复的斜杠。地址中不含官方域名时，把重复的 `/static/static/` 收成一个。
fn collapse_static(url: &str, static_path: &str, official_domain: &str) -> String {
    let Ok(mut parsed) = Url::parse(url) else {
        return url.to_string();
    };
    let mut path = parsed.path().to_string();
    while path.contains("//") {
        path = path.replace("//", "/");
    }
    let official = url
        .to_ascii_lowercase()
        .contains(&official_domain.to_ascii_lowercase());
    if !official {
        let doubled = format!("/{static_path}/{static_path}/");
        let single = format!("/{static_path}/");
        path = path.replace(&doubled, &single);
    }
    parsed.set_path(&path);
    parsed.to_string()
}

/// 有上限的永久重定向缓存。
#[derive(Debug)]
pub(crate) struct RedirectCache {
    capacity: usize,
    inner: Mutex<(HashMap<String, String>, VecDeque<String>)>,
}

impl RedirectCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            inner: Mutex::new((HashMap::new(), VecDeque::new())),
        }
    }

    pub fn get(&self, url: &str) -> Option<String> {
        self.inner.lock().unwrap().0.get(url).cloned()
    }

    pub fn insert(&self, from: String, to: String) {
        if self.capacity == 0 {
            return;
        }
        let mut guard = self.inner.lock().unwrap();
        let (map, order) = &mut *guard;
        if !map.contains_key(&from) {
            order.push_back(from.clone());
        }
        map.insert(from, to);
        while order.len() > self.capacity {
            if let Some(old) = order.pop_front() {
                map.remove(&old);
            }
        }
    }
}

/// 流式下载的图片。
pub struct ImageStream {
    response: reqwest::Response,
    content_length: Option<u64>,
    content_type: Option<String>,
}

impl ImageStream {
    /// 响应声明的内容长度。
    pub fn content_length(&self) -> Option<u64> {
        self.content_length
    }

    /// 响应的内容类型。
    pub fn content_type(&self) -> Option<&str> {
        self.content_type.as_deref()
    }

    /// 读取下一块数据，读完时返回 `None`。
    pub async fn chunk(&mut self) -> Result<Option<Vec<u8>>> {
        self.response
            .chunk()
            .await
            .map(|chunk| chunk.map(|bytes| bytes.to_vec()))
            .map_err(network_error)
    }

    /// 读完剩余内容。
    pub async fn bytes(mut self) -> Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.content_length.unwrap_or(0) as usize);
        while let Some(chunk) = self.chunk().await? {
            out.extend_from_slice(&chunk);
        }
        Ok(out)
    }
}

pub(crate) struct ImageFetcher {
    pub client: reqwest::Client,
    pub user_agent: String,
    pub max_redirects: u8,
    pub cache: Arc<RedirectCache>,
}

impl ImageFetcher {
    pub async fn open(&self, url: &str) -> Result<ImageStream> {
        let mut current = self.cache.get(url).unwrap_or_else(|| url.to_string());
        let mut redirects = 0u8;
        loop {
            let response = self
                .client
                .get(&current)
                .header(USER_AGENT, &self.user_agent)
                .send()
                .await
                .map_err(network_error)?;
            let status = response.status();
            if status.is_redirection() {
                let location = response
                    .headers()
                    .get(LOCATION)
                    .and_then(|value| value.to_str().ok())
                    .ok_or_else(|| Error::Http {
                        status: status.as_u16(),
                        code: None,
                        error: None,
                        message: "redirect without Location".into(),
                    })?;
                let next = Url::parse(&current)
                    .and_then(|base| base.join(location))
                    .map_err(|err| Error::Network(err.to_string()))?
                    .to_string();
                if matches!(status.as_u16(), 301 | 308) {
                    self.cache.insert(current.clone(), next.clone());
                }
                redirects += 1;
                if redirects > self.max_redirects {
                    return Err(Error::Http {
                        status: status.as_u16(),
                        code: None,
                        error: None,
                        message: "too many redirects".into(),
                    });
                }
                current = next;
                continue;
            }
            if !status.is_success() {
                return Err(Error::Http {
                    status: status.as_u16(),
                    code: None,
                    error: None,
                    message: "failed to fetch image".into(),
                });
            }
            let content_length = response
                .headers()
                .get(CONTENT_LENGTH)
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse().ok())
                .or_else(|| response.content_length());
            let content_type = response
                .headers()
                .get(CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string);
            return Ok(ImageStream {
                response,
                content_length,
                content_type,
            });
        }
    }
}

/// 图片客户端不自动跟随重定向，由 SDK 手动处理。
pub(crate) fn image_client_builder() -> reqwest::ClientBuilder {
    reqwest::Client::builder().redirect(Policy::none())
}

pub(crate) fn timeouts(
    builder: reqwest::ClientBuilder,
    connect: Duration,
    total: Option<Duration>,
    read: Option<Duration>,
) -> reqwest::ClientBuilder {
    let builder = builder.connect_timeout(connect);
    let builder = match total {
        Some(total) => builder.timeout(total),
        None => builder,
    };
    match read {
        Some(read) => builder.read_timeout(read),
        None => builder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Config;

    fn config() -> ImageConfig {
        Config::from_json(include_str!("../examples/config.2.6.79.json"))
            .unwrap()
            .image
    }

    #[test]
    fn rewrites_known_hosts_to_the_route_domain() {
        let config = config();
        assert_eq!(
            image_url(&config, "go2778.com", "https://s3.picacomic.com", "a/b.jpg"),
            "https://s3.go2778.com/static/a/b.jpg"
        );
        assert_eq!(
            image_url(
                &config,
                "picacomic.com",
                "https://storage1.diwodiwo.xyz/",
                "/p.jpg"
            ),
            "https://storage1.picacomic.com/static/p.jpg"
        );
        assert_eq!(
            image_url(&config, "part26.art", "https://s2.go2778.com", "p.jpg"),
            "https://s2.part26.art/static/p.jpg"
        );
    }

    #[test]
    fn keeps_unknown_and_excluded_hosts() {
        let config = config();
        assert_eq!(
            image_url(
                &config,
                "go2778.com",
                "https://cdn.example.com/static",
                "p.jpg"
            ),
            "https://cdn.example.com/static/p.jpg"
        );
        assert_eq!(
            image_url(
                &config,
                "go2778.com",
                "https://pica-ad-api.diwodiwo.xyz",
                "p.jpg"
            ),
            "https://pica-ad-api.diwodiwo.xyz/static/p.jpg"
        );
    }

    #[test]
    fn collapses_duplicate_static_on_proxy_hosts() {
        let config = config();
        assert_eq!(
            image_url(
                &config,
                "go2778.com",
                "https://s3.go2778.com/static/",
                "/static/p.jpg"
            ),
            "https://s3.go2778.com/static/p.jpg"
        );
    }

    #[test]
    fn redirect_cache_is_bounded() {
        let cache = RedirectCache::new(2);
        cache.insert("a".into(), "1".into());
        cache.insert("b".into(), "2".into());
        cache.insert("c".into(), "3".into());
        assert!(cache.get("a").is_none());
        assert_eq!(cache.get("c").as_deref(), Some("3"));
    }
}
