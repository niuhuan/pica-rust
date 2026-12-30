//! 客户端、构建器和请求发送。

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use jiff::Timestamp;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, Url};
use serde::de::DeserializeOwned;
use tokio::sync::broadcast;

use crate::errors::{Error, Result, network_error};
use crate::pica_dns::RouteResolver;
use crate::pica_image::{
    ImageFetcher, ImageStream, RedirectCache, image_client_builder, image_url, timeouts,
};
use crate::pica_route::{CandidateIps, ImageRoute, ProbeResult, probe, query_candidates};
use crate::session::{Auth, AuthEvent, TokenSnapshot, TokenStore};
use crate::settings::Config;
use crate::signing::signature;

/// 哔咔客户端。克隆代价很低，所有克隆共享连接池、登录状态和线路。
#[derive(Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

pub(crate) struct Inner {
    pub config: Arc<Config>,
    auth: Auth,
    state: RwLock<Arc<Snapshot>>,
    update: tokio::sync::Mutex<()>,
    redirects: Arc<RedirectCache>,
    aux: reqwest::Client,
}

/// 线路、IP 和连接组成的不可变快照。
struct Snapshot {
    route: String,
    route_ips: HashMap<String, Vec<IpAddr>>,
    image_route: ImageRoute,
    proxy: Option<String>,
    api_base_override: Option<Url>,
    api: reqwest::Client,
    image: reqwest::Client,
    image_domain: String,
}

impl Snapshot {
    fn api_base(&self, config: &Config, domain: &str) -> String {
        match &self.api_base_override {
            Some(url) => url.to_string(),
            None => format!("https://{}.{domain}/", config.routes.api_prefix),
        }
    }
}

/// 创建 [`Client`]。
pub struct ClientBuilder {
    config: Config,
    token: Option<String>,
    store: Option<Arc<dyn TokenStore>>,
    proxy: Option<String>,
    route_ips: HashMap<String, Vec<IpAddr>>,
    image_route: ImageRoute,
    api_base: Option<String>,
}

impl ClientBuilder {
    /// 直接使用一个已有的 token。
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// 使用应用实现的 token 持久化。创建时会读取已保存的 token。
    pub fn token_store(mut self, store: Arc<dyn TokenStore>) -> Self {
        self.store = Some(store);
        self
    }

    /// 使用代理，支持 `http://`、`https://` 和 `socks5://`。
    pub fn proxy(mut self, proxy: impl Into<String>) -> Self {
        self.proxy = Some(proxy.into());
        self
    }

    /// 预先为某条线路指定 IP。
    pub fn route_ips(mut self, domain: impl Into<String>, ips: Vec<IpAddr>) -> Self {
        self.route_ips.insert(domain.into(), ips);
        self
    }

    /// 预先设置图片线路。
    pub fn image_route(mut self, route: ImageRoute) -> Self {
        self.image_route = route;
        self
    }

    /// 覆盖 API 根地址，用于测试或自建网关。设置后切换线路不会改变 API 地址。
    pub fn api_base(mut self, base: impl Into<String>) -> Self {
        self.api_base = Some(base.into());
        self
    }

    /// 校验参数并创建客户端。
    pub async fn build(self) -> Result<Client> {
        self.config.validate()?;
        for domain in self.route_ips.keys() {
            if self.config.route(domain).is_none() {
                return Err(Error::InvalidArgument(format!("unknown route {domain}")));
            }
        }
        check_image_route(&self.config, &self.image_route)?;
        let api_base_override = self.api_base.map(|base| parse_base(&base)).transpose()?;
        let config = Arc::new(self.config);
        let network = &config.network;
        let aux = timeouts(
            tls(reqwest::Client::builder()),
            Duration::from_secs(network.connect_timeout_secs),
            Some(Duration::from_secs(network.timeout_secs)),
            None,
        )
        .build()
        .map_err(network_error)?;
        let auth = Auth::new(self.store, network.token_early_expiry_secs);
        let inner = Inner {
            redirects: Arc::new(RedirectCache::new(network.redirect_cache_size)),
            config,
            auth,
            state: RwLock::new(Arc::new(Snapshot {
                route: String::new(),
                route_ips: HashMap::new(),
                image_route: ImageRoute::FollowApi,
                proxy: None,
                api_base_override: None,
                api: reqwest::Client::new(),
                image: reqwest::Client::new(),
                image_domain: String::new(),
            })),
            update: tokio::sync::Mutex::new(()),
            aux,
        };
        let client = Client {
            inner: Arc::new(inner),
        };
        let initial = client.inner.config.routes.initial.clone();
        client
            .update_snapshot(|snapshot| {
                snapshot.route = initial;
                snapshot.route_ips = self.route_ips;
                snapshot.image_route = self.image_route;
                snapshot.proxy = self.proxy;
                snapshot.api_base_override = api_base_override;
            })
            .await?;
        client.inner.auth.restore().await;
        if let Some(token) = self.token {
            client.inner.auth.set(token).await?;
        }
        Ok(client)
    }
}

fn check_image_route(config: &Config, route: &ImageRoute) -> Result<()> {
    match route {
        ImageRoute::Route(domain) if config.route(domain).is_none() => {
            Err(Error::InvalidArgument(format!("unknown route {domain}")))
        }
        ImageRoute::Ips(ips) if ips.is_empty() => Err(Error::InvalidArgument(
            "image route IPs are empty; use ImageRoute::SystemDns".into(),
        )),
        _ => Ok(()),
    }
}

fn parse_base(base: &str) -> Result<Url> {
    let mut url = Url::parse(base).map_err(|err| Error::InvalidArgument(err.to_string()))?;
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url)
}

fn tls(builder: reqwest::ClientBuilder) -> reqwest::ClientBuilder {
    #[cfg(all(feature = "native-tls", not(feature = "rustls")))]
    let builder = builder.tls_backend_native();
    builder
}

impl Client {
    /// 开始创建客户端。`nonce` 和 `app_uuid` 写在配置的 `app` 中，见 `docs/guides/device-identity.md`。
    pub fn builder(config: Config) -> ClientBuilder {
        ClientBuilder {
            config,
            token: None,
            store: None,
            proxy: None,
            route_ips: HashMap::new(),
            image_route: ImageRoute::FollowApi,
            api_base: None,
        }
    }

    /// 当前使用的配置。
    pub fn config(&self) -> &Config {
        &self.inner.config
    }

    /// 当前的 `nonce`。
    pub fn nonce(&self) -> &str {
        &self.inner.config.app.nonce
    }

    /// 当前的 `app-uuid`。
    pub fn app_uuid(&self) -> &str {
        &self.inner.config.app.app_uuid
    }

    fn snapshot(&self) -> Arc<Snapshot> {
        self.inner.state.read().unwrap().clone()
    }

    async fn update_snapshot(&self, change: impl FnOnce(&mut Snapshot)) -> Result<()> {
        let _guard = self.inner.update.lock().await;
        let current = self.snapshot();
        let mut next = Snapshot {
            route: current.route.clone(),
            route_ips: current.route_ips.clone(),
            image_route: current.image_route.clone(),
            proxy: current.proxy.clone(),
            api_base_override: current.api_base_override.clone(),
            api: current.api.clone(),
            image: current.image.clone(),
            image_domain: current.image_domain.clone(),
        };
        change(&mut next);
        self.build_clients(&mut next)?;
        *self.inner.state.write().unwrap() = Arc::new(next);
        Ok(())
    }

    fn build_clients(&self, snapshot: &mut Snapshot) -> Result<()> {
        let config = &self.inner.config;
        if config.route(&snapshot.route).is_none() {
            return Err(Error::InvalidArgument(format!(
                "unknown route {}",
                snapshot.route
            )));
        }
        let api_overrides = snapshot
            .route_ips
            .get(&snapshot.route)
            .filter(|ips| !ips.is_empty())
            .map(|ips| HashMap::from([(snapshot.route.clone(), ips.clone())]))
            .unwrap_or_default();

        let (image_domain, image_overrides) = match &snapshot.image_route {
            ImageRoute::FollowApi => (snapshot.route.clone(), api_overrides.clone()),
            ImageRoute::Route(domain) => {
                if config.route(domain).is_none() {
                    return Err(Error::InvalidArgument(format!("unknown route {domain}")));
                }
                let overrides = snapshot
                    .route_ips
                    .get(domain)
                    .filter(|ips| !ips.is_empty())
                    .map(|ips| HashMap::from([(domain.clone(), ips.clone())]))
                    .unwrap_or_default();
                (domain.clone(), overrides)
            }
            ImageRoute::SystemDns => (snapshot.route.clone(), HashMap::new()),
            ImageRoute::Ips(ips) => (
                snapshot.route.clone(),
                HashMap::from([(snapshot.route.clone(), ips.clone())]),
            ),
        };

        let network = &config.network;
        let connect = Duration::from_secs(network.connect_timeout_secs);
        let total = Duration::from_secs(network.timeout_secs);
        let mut api = tls(reqwest::Client::builder())
            .dns_resolver(Arc::new(RouteResolver::new(api_overrides)));
        let mut image =
            image_client_builder().dns_resolver(Arc::new(RouteResolver::new(image_overrides)));
        image = tls(image);
        if let Some(proxy) = &snapshot.proxy {
            let proxy = reqwest::Proxy::all(proxy)
                .map_err(|err| Error::InvalidArgument(err.to_string()))?;
            api = api.proxy(proxy.clone());
            image = image.proxy(proxy);
        }
        snapshot.api = timeouts(api, connect, Some(total), None)
            .build()
            .map_err(network_error)?;
        snapshot.image = timeouts(
            image,
            connect,
            None,
            Some(Duration::from_secs(network.read_timeout_secs)),
        )
        .build()
        .map_err(network_error)?;
        snapshot.image_domain = image_domain;
        Ok(())
    }

    // ---- 登录状态 ----

    /// 登录并保存 token，返回 token。密码只在本次调用中使用。
    pub async fn login(&self, email: &str, password: &str) -> Result<String> {
        let data: crate::entities::LoginResponseData = self
            .api_post(
                "auth/sign-in",
                serde_json::json!({ "email": email, "password": password }),
            )
            .await?;
        self.inner.auth.set(data.token.clone()).await?;
        Ok(data.token)
    }

    /// 当前 token。
    pub fn token(&self) -> Option<String> {
        self.inner.auth.token()
    }

    /// 设置 token，例如恢复上次保存的登录状态。
    pub async fn set_token(&self, token: impl Into<String>) -> Result<()> {
        self.inner.auth.set(token.into()).await
    }

    /// 清除 token。
    pub async fn logout(&self) {
        self.inner.auth.clear().await;
    }

    /// token 的过期时间。没有 token 或 token 不是带 `exp` 的 JWT 时返回 `None`。
    pub fn token_expires_at(&self) -> Option<Timestamp> {
        self.inner.auth.expires_at()
    }

    /// 是否有 token，且距离过期不少于配置的提前量。
    pub fn is_token_valid(&self) -> bool {
        self.inner.auth.is_valid()
    }

    /// 当前 token 是否已经失效。没有 token 时返回 `false`。
    pub fn is_token_expired(&self) -> bool {
        self.token().is_some() && !self.is_token_valid()
    }

    /// 订阅登录状态事件。
    pub fn subscribe_auth_events(&self) -> broadcast::Receiver<AuthEvent> {
        self.inner.auth.subscribe()
    }

    // ---- 线路 ----

    /// 当前线路的根域名。
    pub fn route(&self) -> String {
        self.snapshot().route.clone()
    }

    /// 切换线路。
    pub async fn set_route(&self, domain: &str) -> Result<()> {
        self.update_snapshot(|snapshot| snapshot.route = domain.to_string())
            .await
    }

    /// 某条线路当前指定的 IP。
    pub fn route_ips(&self, domain: &str) -> Vec<IpAddr> {
        self.snapshot()
            .route_ips
            .get(domain)
            .cloned()
            .unwrap_or_default()
    }

    /// 为某条线路指定 IP，传空列表恢复系统 DNS。只作用于该线路根域名及其子域名。
    pub async fn set_route_ips(&self, domain: &str, ips: Vec<IpAddr>) -> Result<()> {
        if self.inner.config.route(domain).is_none() {
            return Err(Error::InvalidArgument(format!("unknown route {domain}")));
        }
        self.update_snapshot(|snapshot| {
            if ips.is_empty() {
                snapshot.route_ips.remove(domain);
            } else {
                snapshot.route_ips.insert(domain.to_string(), ips);
            }
        })
        .await
    }

    /// 设置图片线路。
    pub async fn set_image_route(&self, route: ImageRoute) -> Result<()> {
        check_image_route(&self.inner.config, &route)?;
        self.update_snapshot(|snapshot| snapshot.image_route = route)
            .await
    }

    /// 当前图片线路。
    pub fn image_route(&self) -> ImageRoute {
        self.snapshot().image_route.clone()
    }

    /// 设置或清除代理。
    pub async fn set_proxy(&self, proxy: Option<String>) -> Result<()> {
        self.update_snapshot(|snapshot| snapshot.proxy = proxy.filter(|p| !p.trim().is_empty()))
            .await
    }

    /// 并发测试所有线路，使用各线路当前的解析方式。
    pub async fn probe_routes(&self) -> Vec<ProbeResult> {
        let snapshot = self.snapshot();
        let config = self.inner.config.clone();
        let tasks = config.routes.items.iter().map(|route| {
            let host = format!("{}.{}", config.routes.api_prefix, route.domain);
            let ip = snapshot
                .route_ips
                .get(&route.domain)
                .and_then(|ips| ips.first().copied());
            let overrides = ip
                .map(|_| {
                    HashMap::from([(
                        route.domain.clone(),
                        snapshot.route_ips[&route.domain].clone(),
                    )])
                })
                .unwrap_or_default();
            let proxy = snapshot.proxy.clone();
            let config = config.clone();
            let url = snapshot.api_base(&config, &route.domain);
            async move {
                match probe_client(&overrides, proxy.as_deref(), &config) {
                    Ok(client) => probe(&client, &config.network, &url, &host, ip).await,
                    Err(err) => unreachable_result(host, ip, err),
                }
            }
        });
        futures_join(tasks.collect()).await
    }

    /// 测试某条线路域名下的单个 IP。
    pub async fn probe_ip(&self, domain: &str, ip: IpAddr) -> Result<ProbeResult> {
        if self.inner.config.route(domain).is_none() {
            return Err(Error::InvalidArgument(format!("unknown route {domain}")));
        }
        let snapshot = self.snapshot();
        let config = &self.inner.config;
        let host = format!("{}.{domain}", config.routes.api_prefix);
        let overrides = HashMap::from([(domain.to_string(), vec![ip])]);
        let client = probe_client(&overrides, snapshot.proxy.as_deref(), config)?;
        let url = snapshot.api_base(config, domain);
        Ok(probe(&client, &config.network, &url, &host, Some(ip)).await)
    }

    /// 查询官方接口给出的候选 IP。SDK 不会自动使用这些 IP。
    pub async fn query_candidate_ips(&self, host: &str) -> Result<CandidateIps> {
        query_candidates(
            &self.inner.aux,
            &self.inner.config.services.candidate_ips,
            host,
        )
        .await
    }

    // ---- 图片 ----

    /// 按当前图片线路拼出图片地址。
    pub fn image_url(&self, file_server: &str, path: &str) -> String {
        let snapshot = self.snapshot();
        image_url(
            &self.inner.config.image,
            &snapshot.image_domain,
            file_server,
            path,
        )
    }

    /// 下载整张图片。
    pub async fn download_image(&self, file_server: &str, path: &str) -> Result<Vec<u8>> {
        let url = self.image_url(file_server, path);
        let snapshot = self.snapshot();
        let fetcher = self.fetcher(&snapshot);
        let timeout = Duration::from_secs(self.inner.config.network.timeout_secs);
        tokio::time::timeout(timeout, async { fetcher.open(&url).await?.bytes().await })
            .await
            .map_err(|_| Error::Network("image download timed out".into()))?
    }

    /// 开始流式下载图片。只限制连接和读取空闲时间。
    pub async fn download_image_stream(
        &self,
        file_server: &str,
        path: &str,
    ) -> Result<ImageStream> {
        let url = self.image_url(file_server, path);
        let snapshot = self.snapshot();
        self.fetcher(&snapshot).open(&url).await
    }

    fn fetcher(&self, snapshot: &Snapshot) -> ImageFetcher {
        ImageFetcher {
            client: snapshot.image.clone(),
            user_agent: self.inner.config.image.user_agent.clone(),
            max_redirects: self.inner.config.image.max_redirects,
            cache: self.inner.redirects.clone(),
        }
    }

    // ---- 请求 ----

    pub(crate) async fn api_get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.api_request(Method::GET, path, None, None).await
    }

    pub(crate) async fn api_get_with_quality<T: DeserializeOwned>(
        &self,
        path: &str,
        quality: &str,
    ) -> Result<T> {
        self.api_request(Method::GET, path, None, Some(quality))
            .await
    }

    pub(crate) async fn api_post<T: DeserializeOwned>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.api_request(Method::POST, path, Some(body), None).await
    }

    pub(crate) async fn api_put<T: DeserializeOwned>(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<T> {
        self.api_request(Method::PUT, path, Some(body), None).await
    }

    /// 发送不带签名和 token 的 GET，返回整个 JSON。
    pub(crate) async fn plain_get_json(&self, url: &str) -> Result<serde_json::Value> {
        let response = self
            .inner
            .aux
            .get(url)
            .send()
            .await
            .map_err(network_error)?;
        let status = response.status().as_u16();
        let text = response.text().await.map_err(network_error)?;
        let json: serde_json::Value =
            serde_json::from_str(&text).map_err(|err| Error::Deserialize(err.to_string()))?;
        if (200..300).contains(&status) {
            Ok(json)
        } else {
            Err(http_error(status, &json))
        }
    }

    async fn api_request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<serde_json::Value>,
        quality: Option<&str>,
    ) -> Result<T> {
        let snapshot = self.snapshot();
        let base = snapshot.api_base(&self.inner.config, &snapshot.route);
        let url = Url::parse(&base)
            .and_then(|base| base.join(path))
            .map_err(|err| Error::InvalidArgument(err.to_string()))?;
        let path_and_query = match url.query() {
            Some(query) => format!("{}?{query}", url.path().trim_start_matches('/')),
            None => url.path().trim_start_matches('/').to_string(),
        };
        let anonymous = matches!(
            path_and_query.split('?').next(),
            Some("auth/sign-in" | "auth/register")
        );
        let token = if anonymous {
            None
        } else {
            self.inner.auth.snapshot()
        };
        let headers = self.signed_headers(&method, &path_and_query, quality, token.as_ref())?;

        let body_bytes = match body {
            Some(body) => {
                Some(serde_json::to_vec(&body).map_err(|err| Error::Deserialize(err.to_string()))?)
            }
            None => None,
        };
        let attempts = if method == Method::GET { 3 } else { 1 };
        let mut last_network = None;
        let mut response_text = None;
        for attempt in 0..attempts {
            let mut request = snapshot
                .api
                .request(method.clone(), url.clone())
                .headers(headers.clone());
            if let Some(body) = &body_bytes {
                request = request
                    .header(
                        reqwest::header::CONTENT_TYPE,
                        "application/json; charset=UTF-8",
                    )
                    .body(body.clone());
            }
            match request.send().await {
                Ok(response) => {
                    let status = response.status().as_u16();
                    match response.text().await {
                        Ok(text) => {
                            response_text = Some((status, text));
                            break;
                        }
                        Err(err) if attempt + 1 < attempts => {
                            last_network = Some(network_error(err));
                            tokio::time::sleep(Duration::from_millis(200 * (attempt as u64 + 1)))
                                .await;
                        }
                        Err(err) => return Err(network_error(err)),
                    }
                }
                Err(err) if attempt + 1 < attempts => {
                    last_network = Some(network_error(err));
                    tokio::time::sleep(Duration::from_millis(200 * (attempt as u64 + 1))).await;
                }
                Err(err) => return Err(network_error(err)),
            }
        }
        let (status, text) = response_text.ok_or_else(|| {
            last_network.unwrap_or_else(|| Error::Network("request failed".into()))
        })?;
        let json: serde_json::Value =
            serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);

        if status == 401 && token.is_some() {
            let message = message_of(&json).unwrap_or_else(|| "unauthorized".into());
            if let Some(token) = &token {
                self.inner.auth.expire(token.epoch).await;
            }
            return Err(Error::Unauthorized { message });
        }
        if !(200..300).contains(&status) {
            return Err(http_error(status, &json));
        }
        let json = if json.is_null() {
            serde_json::from_str(&text).map_err(|err| Error::Deserialize(err.to_string()))?
        } else {
            json
        };
        if let Some(code) = json.get("code").and_then(|c| c.as_i64())
            && code != 200
        {
            return Err(http_error(status, &json));
        }
        let data = json.get("data").cloned().unwrap_or(serde_json::Value::Null);
        match serde_json::from_value(data.clone()) {
            Ok(value) => Ok(value),
            Err(err) => {
                // 没有返回数据的接口，`data` 可能是 null、缺失或空对象。
                let empty =
                    data.is_null() || data.as_object().is_some_and(|object| object.is_empty());
                if empty {
                    serde_json::from_value(serde_json::Value::Null)
                        .or_else(|_| serde_json::from_value(serde_json::json!({})))
                        .map_err(|_| Error::Deserialize(format!("{err}; data: {data}")))
                } else {
                    Err(Error::Deserialize(format!("{err}; data: {data}")))
                }
            }
        }
    }

    fn signed_headers(
        &self,
        method: &Method,
        path_and_query: &str,
        quality: Option<&str>,
        token: Option<&TokenSnapshot>,
    ) -> Result<HeaderMap> {
        let config = &self.inner.config;
        let app = &config.app;
        let time = Timestamp::now().as_second().to_string();
        let signature = signature(
            &config.signing.secret,
            path_and_query,
            &time,
            &config.app.nonce,
            method.as_str(),
            &config.signing.api_key,
        );
        let mut headers = HeaderMap::new();
        let mut put = |name: &'static str, value: &str| -> Result<()> {
            let value = HeaderValue::from_str(value)
                .map_err(|_| Error::InvalidArgument(format!("invalid header {name}")))?;
            headers.insert(HeaderName::from_static(name), value);
            Ok(())
        };
        put("api-key", &config.signing.api_key)?;
        put("accept", &app.accept)?;
        put("app-channel", &app.channel)?;
        put("time", &time)?;
        put("nonce", &app.nonce)?;
        put("signature", &signature)?;
        put("app-version", &app.version)?;
        put("app-uuid", &app.app_uuid)?;
        put("app-platform", &app.platform)?;
        put("app-build-version", &app.build_version)?;
        put("user-agent", &app.user_agent)?;
        put("image-quality", quality.unwrap_or(&app.image_quality))?;
        if let Some(token) = token {
            put("authorization", &token.token)?;
        }
        Ok(headers)
    }
}

fn probe_client(
    overrides: &HashMap<String, Vec<IpAddr>>,
    proxy: Option<&str>,
    config: &Config,
) -> Result<reqwest::Client> {
    let mut builder = tls(reqwest::Client::builder())
        .dns_resolver(Arc::new(RouteResolver::new(overrides.clone())))
        .connect_timeout(Duration::from_secs(config.network.probe_timeout_secs));
    if let Some(proxy) = proxy {
        builder = builder.proxy(
            reqwest::Proxy::all(proxy).map_err(|err| Error::InvalidArgument(err.to_string()))?,
        );
    }
    builder.build().map_err(network_error)
}

fn unreachable_result(host: String, ip: Option<IpAddr>, err: Error) -> ProbeResult {
    ProbeResult {
        host,
        ip,
        outcome: crate::pica_route::ProbeOutcome::Unreachable,
        status: None,
        elapsed: Duration::ZERO,
        error: Some(err.to_string()),
    }
}

/// 并发执行一组 future，不额外依赖 futures crate。
async fn futures_join<F: Future<Output = ProbeResult>>(tasks: Vec<F>) -> Vec<ProbeResult> {
    use std::task::Poll;
    let mut tasks: Vec<_> = tasks.into_iter().map(Box::pin).collect();
    let mut results: Vec<Option<ProbeResult>> = tasks.iter().map(|_| None).collect();
    std::future::poll_fn(|cx| {
        let mut pending = false;
        for (index, task) in tasks.iter_mut().enumerate() {
            if results[index].is_none() {
                match task.as_mut().poll(cx) {
                    Poll::Ready(result) => results[index] = Some(result),
                    Poll::Pending => pending = true,
                }
            }
        }
        if pending {
            Poll::Pending
        } else {
            Poll::Ready(results.iter_mut().map(|r| r.take().unwrap()).collect())
        }
    })
    .await
}

fn message_of(json: &serde_json::Value) -> Option<String> {
    json.get("message")
        .and_then(|m| m.as_str())
        .map(str::to_string)
}

fn http_error(status: u16, json: &serde_json::Value) -> Error {
    Error::Http {
        status,
        code: json.get("code").and_then(|c| c.as_i64()),
        error: json
            .get("error")
            .and_then(|e| e.as_str())
            .map(str::to_string),
        message: message_of(json).unwrap_or_else(|| "request error".into()),
    }
}
