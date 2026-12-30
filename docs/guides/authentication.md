# 登录与 token

## 基本流程

1. 调用 `login(账号, 密码)`。SDK 发送登录请求，成功后在内存中保存返回的 token。
2. 之后的请求自动带上 token。
3. 密码只在 `login` 调用期间使用，SDK 不保存密码，也不会自动重新登录。

```rust
let token = client.login("username", "password").await?;
let profile = client.user_profile().await?;
```

登录和注册请求不带 `authorization`，其他请求在有 token 时带上。

## 保持登录

token 是一个 JWT，可以用 `token_expires_at()` 读取过期时间，用 `is_token_valid()` 判断是否可用。距离过期不足 `network.token_early_expiry_secs` 秒时视为失效。

下次启动时恢复登录有两种方式。

### 应用自己保存

```rust
// 登录后
let token = client.login(user, pass).await?;
save_to_disk(&token);

// 下次启动
let client = Client::builder(config, nonce, app_uuid)
    .token(load_from_disk())
    .build()
    .await?;
```

### 实现 TokenStore

```rust
struct FileStore;

impl pica::TokenStore for FileStore {
    fn load(&self) -> pica::BoxFuture<'_, Result<Option<String>, String>> {
        Box::pin(async { Ok(std::fs::read_to_string("token").ok()) })
    }
    fn save<'a>(&'a self, token: &'a str) -> pica::BoxFuture<'a, Result<(), String>> {
        Box::pin(async move { std::fs::write("token", token).map_err(|e| e.to_string()) })
    }
    fn clear(&self) -> pica::BoxFuture<'_, Result<(), String>> {
        Box::pin(async { std::fs::remove_file("token").or(Ok(())).map_err(|e| e.to_string()) })
    }
}

let client = Client::builder(config, nonce, app_uuid)
    .token_store(std::sync::Arc::new(FileStore))
    .build()
    .await?;
```

SDK 会：

- 创建客户端时读取 token。已过期的 token 会被清除。
- 登录或调用 `set_token` 后保存。
- 调用 `logout` 或 token 失效时清除。
- 按顺序执行读写，避免旧状态覆盖新状态。

读写失败时，内存中的登录状态照常生效，并通过事件通知应用。

## 登录失效

带 token 的请求返回 401 时：

- 该方法返回 `Error::Unauthorized`。
- 如果期间没有重新登录或更换 token，SDK 清除 token 并发送 `AuthEvent::Expired`。旧请求的 401 不会清掉刚登录得到的新 token。

```rust
let mut events = client.subscribe_auth_events();
tokio::spawn(async move {
    while let Ok(event) = events.recv().await {
        match event {
            pica::AuthEvent::Expired => { /* 提示用户重新登录 */ }
            pica::AuthEvent::StoreError { operation, message } => {
                eprintln!("token {operation} 失败: {message}");
            }
        }
    }
});
```

服务端没有提供刷新 token 的接口。需要自动重新登录的应用，可以在收到 `Expired` 后自行登录。

## 其他方法

| 方法 | 作用 |
| --- | --- |
| `token()` | 当前 token |
| `set_token(token)` | 直接设置 token |
| `logout()` | 清除 token |
| `token_expires_at()` | token 的过期时间 |
| `is_token_valid()` | 是否有可用的 token |
| `is_token_expired()` | 有 token 但已失效 |
