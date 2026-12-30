# 错误处理

所有方法返回 `pica::Result<T>`，错误类型是 `pica::Error`。

| 错误 | 含义 | 建议处理 |
| --- | --- | --- |
| `Config { path, message }` | 配置缺失、格式错误或取值无效，`path` 是字段路径 | 修正配置 |
| `InvalidArgument` | 创建客户端或修改线路时参数无效，例如未知的线路域名、空的 `nonce` | 修正调用参数 |
| `Http { status, code, error, message }` | 服务端返回非 2xx，或响应中的业务码不是 200 | 根据 `message` 提示用户 |
| `Unauthorized { message }` | 带 token 的请求返回 401，登录已失效 | 引导用户重新登录 |
| `Deserialize` | 响应无法解析成预期的数据 | 记录响应，检查服务端是否变更 |
| `Network` | 连接失败、超时或读取失败 | 重试，或切换线路、指定 IP、设置代理 |
| `NotLoggedIn` | 预留给需要登录的场景 | 先登录 |

## 服务端错误码

`Http` 保留了 HTTP 状态码，以及响应 JSON 中的 `code` 和 `error`。例如登录失败时：

```rust
match client.login(user, pass).await {
    Err(pica::Error::Http { error: Some(code), message, .. }) if code == "1004" => {
        println!("账号或密码错误: {message}");
    }
    Err(err) => println!("{err}"),
    Ok(_) => {}
}
```

## 登录失效

```rust
if let Err(pica::Error::Unauthorized { .. }) = client.user_profile().await {
    // token 已被清除，提示用户重新登录
}
```

## 网络问题

请求失败且错误是 `Network` 时，可以先测速再决定是否切换线路或指定 IP：

```rust
let results = client.probe_routes().await;
if let Some(best) = results.iter().filter(|r| r.is_ok()).min_by_key(|r| r.elapsed) {
    println!("最快的线路: {}", best.host);
}
```

SDK 不会自动切换线路或重试请求。
