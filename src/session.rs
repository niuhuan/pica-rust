//! 登录状态：token、过期时间、持久化和事件。

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

use data_encoding::BASE64URL_NOPAD;
use jiff::Timestamp;
use tokio::sync::broadcast;

use crate::errors::{Error, Result};

/// 异步方法返回的 future。
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// token 的持久化接口，由应用实现。
///
/// SDK 在创建客户端时调用 [`load`](TokenStore::load)，登录或设置 token 后调用
/// [`save`](TokenStore::save)，退出登录或 token 失效时调用 [`clear`](TokenStore::clear)。
pub trait TokenStore: Send + Sync {
    /// 读取保存的 token，没有时返回 `None`。
    fn load(&self) -> BoxFuture<'_, std::result::Result<Option<String>, String>>;
    /// 保存 token。
    fn save<'a>(&'a self, token: &'a str) -> BoxFuture<'a, std::result::Result<(), String>>;
    /// 删除保存的 token。
    fn clear(&self) -> BoxFuture<'_, std::result::Result<(), String>>;
}

/// 登录状态变化事件。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthEvent {
    /// token 已失效并被清除，需要重新登录。
    Expired,
    /// 读写 [`TokenStore`] 失败。内存中的登录状态不受影响。
    StoreError {
        /// 失败的操作：`load`、`save` 或 `clear`。
        operation: &'static str,
        /// 应用返回的错误信息。
        message: String,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TokenState {
    pub token: Option<String>,
    pub epoch: u64,
}

/// 一次请求发出时使用的 token 和代次。
#[derive(Clone, Debug)]
pub(crate) struct TokenSnapshot {
    pub token: String,
    pub epoch: u64,
}

pub(crate) struct Auth {
    state: Mutex<TokenState>,
    store: Option<Arc<dyn TokenStore>>,
    /// 串行化对 store 的写入，避免旧状态覆盖新状态。
    store_lock: tokio::sync::Mutex<()>,
    events: broadcast::Sender<AuthEvent>,
    early_expiry_secs: i64,
}

impl Auth {
    pub fn new(store: Option<Arc<dyn TokenStore>>, early_expiry_secs: i64) -> Self {
        let (events, _) = broadcast::channel(64);
        Self {
            state: Mutex::new(TokenState::default()),
            store,
            store_lock: tokio::sync::Mutex::new(()),
            events,
            early_expiry_secs,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AuthEvent> {
        self.events.subscribe()
    }

    fn emit(&self, event: AuthEvent) {
        let _ = self.events.send(event);
    }

    pub fn token(&self) -> Option<String> {
        self.state.lock().unwrap().token.clone()
    }

    pub fn snapshot(&self) -> Option<TokenSnapshot> {
        let state = self.state.lock().unwrap();
        state.token.clone().map(|token| TokenSnapshot {
            token,
            epoch: state.epoch,
        })
    }

    /// 创建客户端时从 store 读取 token。已过期的 token 会被清除。
    pub async fn restore(&self) {
        let Some(store) = &self.store else { return };
        let _guard = self.store_lock.lock().await;
        match store.load().await {
            Ok(Some(token)) if !token.is_empty() => {
                if self.is_expired(&token) {
                    if let Err(message) = store.clear().await {
                        self.emit(AuthEvent::StoreError {
                            operation: "clear",
                            message,
                        });
                    }
                } else {
                    let mut state = self.state.lock().unwrap();
                    state.token = Some(token);
                    state.epoch += 1;
                }
            }
            Ok(_) => {}
            Err(message) => self.emit(AuthEvent::StoreError {
                operation: "load",
                message,
            }),
        }
    }

    /// 设置 token 并写入 store。
    pub async fn set(&self, token: String) -> Result<()> {
        if token.is_empty() {
            return Err(Error::InvalidArgument("token is empty".into()));
        }
        let _guard = self.store_lock.lock().await;
        {
            let mut state = self.state.lock().unwrap();
            state.token = Some(token.clone());
            state.epoch += 1;
        }
        if let Some(store) = &self.store
            && let Err(message) = store.save(&token).await
        {
            self.emit(AuthEvent::StoreError {
                operation: "save",
                message,
            });
        }
        Ok(())
    }

    /// 清除 token。
    pub async fn clear(&self) {
        let _guard = self.store_lock.lock().await;
        {
            let mut state = self.state.lock().unwrap();
            state.token = None;
            state.epoch += 1;
        }
        self.clear_store().await;
    }

    /// 请求返回 401 时调用。只有代次没变才清除 token，返回是否清除。
    pub async fn expire(&self, epoch: u64) -> bool {
        let _guard = self.store_lock.lock().await;
        {
            let mut state = self.state.lock().unwrap();
            if state.token.is_none() || state.epoch != epoch {
                return false;
            }
            state.token = None;
            state.epoch += 1;
        }
        self.clear_store().await;
        self.emit(AuthEvent::Expired);
        true
    }

    async fn clear_store(&self) {
        if let Some(store) = &self.store
            && let Err(message) = store.clear().await
        {
            self.emit(AuthEvent::StoreError {
                operation: "clear",
                message,
            });
        }
    }

    pub fn expires_at(&self) -> Option<Timestamp> {
        self.token().as_deref().and_then(token_expiry)
    }

    pub fn is_valid(&self) -> bool {
        match self.token() {
            Some(token) => !self.is_expired(&token),
            None => false,
        }
    }

    fn is_expired(&self, token: &str) -> bool {
        match token_expiry(token) {
            Some(exp) => Timestamp::now().as_second() + self.early_expiry_secs >= exp.as_second(),
            None => false,
        }
    }
}

/// 读取 JWT 的 `exp`。不是 JWT 或没有 `exp` 时返回 `None`。
pub fn token_expiry(token: &str) -> Option<Timestamp> {
    let payload = token.split('.').nth(1)?;
    let bytes = BASE64URL_NOPAD.decode(payload.as_bytes()).ok()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let exp = value.get("exp")?;
    let seconds = exp
        .as_i64()
        .or_else(|| exp.as_f64().map(|v| v as i64))
        .or_else(|| exp.as_str().and_then(|s| s.parse().ok()))?;
    Timestamp::from_second(seconds).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jwt(exp: i64) -> String {
        let payload = BASE64URL_NOPAD.encode(format!("{{\"exp\":{exp}}}").as_bytes());
        format!("e30.{payload}.sig")
    }

    #[test]
    fn reads_expiry_from_jwt() {
        assert_eq!(
            token_expiry(&jwt(1_800_000_000)).unwrap().as_second(),
            1_800_000_000
        );
        assert!(token_expiry("not-a-jwt").is_none());
    }

    #[tokio::test]
    async fn stale_401_does_not_clear_new_token() {
        let auth = Auth::new(None, 60);
        auth.set("old".into()).await.unwrap();
        let old = auth.snapshot().unwrap();
        auth.set("new".into()).await.unwrap();
        assert!(!auth.expire(old.epoch).await);
        assert_eq!(auth.token().as_deref(), Some("new"));
        let new = auth.snapshot().unwrap();
        assert!(auth.expire(new.epoch).await);
        assert!(auth.token().is_none());
    }

    #[test]
    fn token_near_expiry_is_invalid() {
        let auth = Auth::new(None, 60);
        auth.state.lock().unwrap().token = Some(jwt(Timestamp::now().as_second() + 30));
        assert!(!auth.is_valid());
        auth.state.lock().unwrap().token = Some(jwt(Timestamp::now().as_second() + 3600));
        assert!(auth.is_valid());
    }
}
