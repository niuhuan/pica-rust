//! 线路、指定 IP 和测速结果。

use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};

use reqwest::header::RANGE;

use crate::errors::{Error, Result};
use crate::settings::NetworkConfig;

/// 图片请求使用的线路。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ImageRoute {
    /// 跟随 API 线路，包括该线路指定的 IP。
    #[default]
    FollowApi,
    /// 使用另一条线路的域名和 IP。
    Route(String),
    /// 使用当前 API 线路的域名，但用系统 DNS 解析。
    SystemDns,
    /// 使用当前 API 线路的域名，但解析到这些 IP。
    Ips(Vec<IpAddr>),
}

/// 测速结论。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// 边缘节点正常应答。
    Ok,
    /// 返回了配置中视为失败的状态码。
    Failed,
    /// 被边缘节点拦截。
    Blocked,
    /// 服务端错误。
    ServerError,
    /// 无法连接或超时。
    Unreachable,
}

/// 一次测速的结果。
#[derive(Clone, Debug)]
pub struct ProbeResult {
    /// 被测的主机名。
    pub host: String,
    /// 指定的 IP，使用系统 DNS 时为 `None`。
    pub ip: Option<IpAddr>,
    /// 结论。
    pub outcome: ProbeOutcome,
    /// HTTP 状态码，连接失败时为 `None`。
    pub status: Option<u16>,
    /// 耗时。
    pub elapsed: Duration,
    /// 失败原因。
    pub error: Option<String>,
}

impl ProbeResult {
    /// 是否可以正常使用。
    pub fn is_ok(&self) -> bool {
        self.outcome == ProbeOutcome::Ok
    }
}

/// 候选 IP 查询结果。
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct CandidateIps {
    /// 查询的域名。
    #[serde(default)]
    pub domain: String,
    /// 服务端看到的调用方国家或地区。
    #[serde(default, rename = "clientCountry")]
    pub client_country: String,
    /// 结果是否降级。
    #[serde(default)]
    pub degraded: bool,
    /// 按线路分组的候选 IP，键为 `telecom`、`mobile`、`unicom`、`overseas` 等。
    #[serde(default)]
    pub lines: HashMap<String, CandidateLine>,
}

/// 一组候选 IP。
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct CandidateLine {
    /// 可用 IP。
    #[serde(default)]
    pub ips: Vec<IpAddr>,
    /// 被污染的 IP。
    #[serde(default, rename = "pollutedIps")]
    pub polluted_ips: Vec<IpAddr>,
    /// 该组的状态，`ok` 表示可用。
    #[serde(default)]
    pub status: String,
}

impl CandidateIps {
    /// 所有状态为 `ok` 的分组里的 IP，去重并保持顺序。
    pub fn ok_ips(&self) -> Vec<IpAddr> {
        let mut out = Vec::new();
        let mut names: Vec<_> = self.lines.keys().collect();
        names.sort();
        for name in names {
            let line = &self.lines[name];
            if line.status == "ok" {
                for ip in &line.ips {
                    if !out.contains(ip) {
                        out.push(*ip);
                    }
                }
            }
        }
        out
    }
}

#[derive(serde::Deserialize)]
struct CandidateResponse {
    code: i64,
    #[serde(default)]
    message: String,
    data: Option<CandidateIps>,
}

/// 依次尝试各个查询服务。
pub(crate) async fn query_candidates(
    client: &reqwest::Client,
    bases: &[String],
    host: &str,
) -> Result<CandidateIps> {
    let mut last = Error::Network("no candidate IP service configured".into());
    for base in bases {
        let url = format!(
            "{}/app/picacomic/dns/resolve?domain={}",
            base.trim_end_matches('/'),
            host
        );
        let result = async {
            let response = client
                .get(&url)
                .send()
                .await
                .map_err(|e| Error::Network(e.to_string()))?;
            let status = response.status().as_u16();
            let text = response
                .text()
                .await
                .map_err(|e| Error::Network(e.to_string()))?;
            let body: CandidateResponse =
                serde_json::from_str(&text).map_err(|e| Error::Deserialize(e.to_string()))?;
            match body.data {
                Some(data) if body.code == 200 => Ok(data),
                _ => Err(Error::Http {
                    status,
                    code: Some(body.code),
                    error: None,
                    message: body.message,
                }),
            }
        }
        .await;
        match result {
            Ok(data) => return Ok(data),
            Err(err) => last = err,
        }
    }
    Err(last)
}

/// 请求 API 根路径，带 `Range: bytes=0-0`，不带签名和 token。
pub(crate) async fn probe(
    client: &reqwest::Client,
    network: &NetworkConfig,
    url: &str,
    host: &str,
    ip: Option<IpAddr>,
) -> ProbeResult {
    let started = Instant::now();
    let response = client
        .get(url)
        .header(RANGE, "bytes=0-0")
        .timeout(Duration::from_secs(network.probe_timeout_secs))
        .send()
        .await;
    let elapsed = started.elapsed();
    let mut result = ProbeResult {
        host: host.to_string(),
        ip,
        outcome: ProbeOutcome::Unreachable,
        status: None,
        elapsed,
        error: None,
    };
    let response = match response {
        Ok(response) => response,
        Err(err) => {
            result.error = Some(err.to_string());
            return result;
        }
    };
    let status = response.status().as_u16();
    result.status = Some(status);
    let body = if status == network.probe_blocked_status {
        response.text().await.unwrap_or_default()
    } else {
        String::new()
    };
    result.outcome = classify(network, status, &body);
    result
}

pub(crate) fn classify(network: &NetworkConfig, status: u16, body: &str) -> ProbeOutcome {
    if status == network.probe_blocked_status
        && body
            .to_ascii_lowercase()
            .contains(&network.probe_blocked_body.to_ascii_lowercase())
    {
        ProbeOutcome::Blocked
    } else if status >= network.probe_server_error_status {
        ProbeOutcome::ServerError
    } else if network.probe_fail_statuses.contains(&status) {
        ProbeOutcome::Failed
    } else {
        ProbeOutcome::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Config;

    #[test]
    fn classifies_like_the_official_probe() {
        let network = Config::from_json(include_str!("../examples/config.2.6.79.json"))
            .unwrap()
            .network;
        assert_eq!(classify(&network, 404, ""), ProbeOutcome::Ok);
        assert_eq!(classify(&network, 206, ""), ProbeOutcome::Ok);
        assert_eq!(
            classify(&network, 403, "error code: 1034\n"),
            ProbeOutcome::Blocked
        );
        assert_eq!(classify(&network, 403, "forbidden"), ProbeOutcome::Ok);
        assert_eq!(classify(&network, 502, ""), ProbeOutcome::ServerError);
    }
}
