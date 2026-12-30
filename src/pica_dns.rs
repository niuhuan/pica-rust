//! 按线路域名指定 IP 的 DNS 解析。

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

/// 根域名到 IP 列表的映射。只作用于根域名本身和它的子域名，其余域名走系统 DNS。
#[derive(Clone, Debug, Default)]
pub(crate) struct RouteResolver {
    overrides: HashMap<String, Vec<IpAddr>>,
}

impl RouteResolver {
    pub fn new(overrides: HashMap<String, Vec<IpAddr>>) -> Self {
        Self { overrides }
    }

    /// 找到与主机名匹配的最长根域名。
    pub fn lookup(&self, host: &str) -> Option<&[IpAddr]> {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        self.overrides
            .iter()
            .filter(|(domain, _)| host == **domain || host.ends_with(&format!(".{domain}")))
            .max_by_key(|(domain, _)| domain.len())
            .map(|(_, ips)| ips.as_slice())
    }
}

impl Resolve for RouteResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let fixed = self.lookup(name.as_str()).map(<[IpAddr]>::to_vec);
        Box::pin(async move {
            if let Some(ips) = fixed {
                // 端口 0 会由 reqwest 按协议替换成默认端口。
                let addrs: Vec<SocketAddr> =
                    ips.into_iter().map(|ip| SocketAddr::new(ip, 0)).collect();
                let iter: Addrs = Box::new(addrs.into_iter());
                return Ok(iter);
            }
            let host = name.as_str().to_owned();
            let addrs = tokio::net::lookup_host((host.as_str(), 0)).await?;
            let iter: Addrs = Box::new(addrs.collect::<Vec<_>>().into_iter());
            Ok(iter)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overrides_only_apply_to_the_route_zone() {
        let ip: IpAddr = "192.0.2.1".parse().unwrap();
        let resolver = RouteResolver::new(HashMap::from([("picacomic.com".to_string(), vec![ip])]));
        assert_eq!(resolver.lookup("picaapi.picacomic.com"), Some(&[ip][..]));
        assert_eq!(resolver.lookup("picacomic.com"), Some(&[ip][..]));
        assert_eq!(resolver.lookup("S3.PicaComic.com."), Some(&[ip][..]));
        assert!(resolver.lookup("notpicacomic.com").is_none());
        assert!(resolver.lookup("macapi1.com").is_none());
    }

    #[test]
    fn longest_matching_domain_wins() {
        let a: IpAddr = "192.0.2.1".parse().unwrap();
        let b: IpAddr = "192.0.2.2".parse().unwrap();
        let resolver = RouteResolver::new(HashMap::from([
            ("example.com".to_string(), vec![a]),
            ("img.example.com".to_string(), vec![b]),
        ]));
        assert_eq!(resolver.lookup("s1.img.example.com"), Some(&[b][..]));
    }
}
