#![allow(dead_code)]

use std::sync::{Arc, Mutex};

use pica::{BoxFuture, Client, Config, TokenStore};

pub const NONCE: &str = "0123456789abcdefghijklmnopqrstuv";
pub const APP_UUID: &str = "0123456789abcdef0123456789abcdef";

pub fn config() -> Config {
    let mut config = Config::from_json(include_str!("../../examples/config.2.6.79.json")).unwrap();
    config.app.nonce = NONCE.to_string();
    config.app.app_uuid = APP_UUID.to_string();
    config
}

/// 指向本地 mock 服务的客户端。
pub async fn client(base_url: &str) -> Client {
    Client::builder(config())
        .api_base(base_url)
        .build()
        .await
        .unwrap()
}

/// 内存中的 TokenStore，并记录调用次数。
#[derive(Default)]
pub struct MemoryStore {
    pub token: Mutex<Option<String>>,
    pub saves: Mutex<usize>,
    pub clears: Mutex<usize>,
    pub fail: bool,
}

impl MemoryStore {
    pub fn with_token(token: &str) -> Arc<Self> {
        Arc::new(Self {
            token: Mutex::new(Some(token.to_string())),
            ..Default::default()
        })
    }
}

impl TokenStore for MemoryStore {
    fn load(&self) -> BoxFuture<'_, Result<Option<String>, String>> {
        Box::pin(async move {
            if self.fail {
                return Err("disk error".into());
            }
            Ok(self.token.lock().unwrap().clone())
        })
    }

    fn save<'a>(&'a self, token: &'a str) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move {
            if self.fail {
                return Err("disk error".into());
            }
            *self.saves.lock().unwrap() += 1;
            *self.token.lock().unwrap() = Some(token.to_string());
            Ok(())
        })
    }

    fn clear(&self) -> BoxFuture<'_, Result<(), String>> {
        Box::pin(async move {
            *self.clears.lock().unwrap() += 1;
            *self.token.lock().unwrap() = None;
            Ok(())
        })
    }
}

/// 生成一个带 `exp` 的假 JWT。
pub fn jwt(exp: i64) -> String {
    let payload = data_encoding::BASE64URL_NOPAD.encode(format!("{{\"exp\":{exp}}}").as_bytes());
    format!("e30.{payload}.sig")
}
