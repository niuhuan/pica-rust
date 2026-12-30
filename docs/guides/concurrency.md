# 并发与复用

`Client` 内部持有 `Arc`，克隆的代价很低：

```rust
let client = Client::builder(config, nonce, app_uuid).build().await?;

let mut tasks = Vec::new();
for id in comic_ids {
    let client = client.clone();
    tasks.push(tokio::spawn(async move { client.comic_info(id).await }));
}
```

所有克隆共享：

- API 和图片各自的连接池
- 登录状态和 token
- 当前线路、指定的 IP 和代理
- 永久重定向缓存

因此只需要登录一次，也不需要把 `Client` 再包一层 `Arc`。

## 切换线路和登录

切换线路、修改 IP、设置代理时，SDK 先创建新的连接，再整体替换。已经发出的请求继续使用原来的连接，新请求使用新的设置。

在一个克隆上登录、退出或切换线路，其他克隆立即看到变化。

## 同时收到多个 401

多个请求同时因为 token 失效返回 401 时，只有第一个会清除 token 并发送一次 `AuthEvent::Expired`。如果期间已经重新登录，旧请求的 401 不会影响新的登录状态。
