//! 哔咔漫画 API 客户端。
//!
//! 配置缺省时使用 2.6.79 的默认值。`nonce` 和 `app_uuid` 未提供时随机生成。
//! 使用说明见仓库中的 `README.md` 和 `docs/`。

mod device;
mod entities;
mod errors;
mod pica_api;
mod pica_client;
mod pica_dns;
mod pica_image;
mod pica_route;
mod session;
mod settings;
mod signing;

pub use device::{generate_app_uuid, generate_nonce};
pub use entities::DEFAULT_RECOMMENDATION_LIMIT;
pub use entities::*;
pub use errors::{Error, Result};
pub use pica_client::{Client, ClientBuilder};
pub use pica_image::{ImageStream, image_url};
pub use pica_route::{CandidateIps, CandidateLine, ImageRoute, ProbeOutcome, ProbeResult};
pub use session::{AuthEvent, BoxFuture, TokenStore, token_expiry};
pub use settings::{
    AppConfig, Config, ConfigBuilder, ImageConfig, NetworkConfig, RouteConfig, RoutesConfig,
    ServicesConfig, SigningConfig, SubdomainOverride,
};
pub use signing::signature;
