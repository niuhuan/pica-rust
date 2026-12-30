# 线路、IP 与代理

## 线路

一条线路由根域名标识，例如 `picacomic.com` 或 `go2778.com`。切换线路后：

- API 地址变为 `https://{api_prefix}.{域名}/`。
- 图片地址中的已知图床域名也换成这个域名，除非单独设置了图片线路。

```rust
client.set_route("go2778.com").await?;
println!("{}", client.route());
```

传入配置中不存在的域名会返回错误。

## 指定 IP

默认所有线路使用系统 DNS。可以在运行时为某条线路指定 IP：

```rust
let ips = vec!["192.0.2.1".parse()?, "192.0.2.2".parse()?];
client.set_route_ips("picacomic.com", ips).await?;

// 恢复系统 DNS
client.set_route_ips("picacomic.com", vec![]).await?;
```

指定的 IP 只作用于该线路的根域名及其子域名，例如 `picaapi.picacomic.com` 和 `s3.picacomic.com`。其他域名，包括推荐服务和广告图片，仍然使用系统 DNS。TLS 握手和证书校验仍然使用原域名。

创建客户端时也可以预先指定：

```rust
Client::builder(config, nonce, app_uuid)
    .route_ips("picacomic.com", ips)
    .build()
    .await?;
```

## 查询候选 IP

官方提供了一个查询可用 IP 的接口，官方客户端称之为 SmartDNS：

```rust
let candidates = client.query_candidate_ips("picaapi.picacomic.com").await?;
for ip in candidates.ok_ips() {
    println!("{ip}");
}
```

返回结果按 `telecom`、`mobile`、`unicom`、`overseas` 等分组，`ok_ips()` 返回所有状态为 `ok` 的分组中的 IP。SDK 只返回结果，不会自动使用。

注意：

- 查询请求不带签名和 token，但服务端能看到调用方的公网 IP。
- 实测查询分流域名时，返回的 IP 与官方域名相同，不一定适用于分流域名。使用前请先测速。

## 测速

```rust
for result in client.probe_routes().await {
    println!("{} {:?} {:?}", result.host, result.outcome, result.elapsed);
}

let result = client.probe_ip("picacomic.com", "192.0.2.1".parse()?).await?;
if result.is_ok() {
    client.set_route_ips("picacomic.com", vec![result.ip.unwrap()]).await?;
}
```

测速请求访问 API 根路径，带 `Range: bytes=0-0`，不带签名和 token。判定规则与官方客户端一致：

| 结果 | 条件 |
| --- | --- |
| `Ok` | 收到响应，且不属于下面几种情况 |
| `Blocked` | 状态码为 `probe_blocked_status` 且正文包含 `probe_blocked_body` |
| `ServerError` | 状态码大于等于 `probe_server_error_status` |
| `Failed` | 状态码在 `probe_fail_statuses` 中 |
| `Unreachable` | 连接失败或超时 |

`probe_routes` 并发测试所有线路，并使用各线路当前指定的 IP。

## 图片线路

默认图片请求跟随 API 线路，包括该线路指定的 IP。也可以单独设置：

```rust
use pica::ImageRoute;

client.set_image_route(ImageRoute::FollowApi).await?;
client.set_image_route(ImageRoute::Route("go2778.com".into())).await?;
client.set_image_route(ImageRoute::SystemDns).await?;
client.set_image_route(ImageRoute::Ips(vec!["192.0.2.1".parse()?])).await?;
```

`SystemDns` 和 `Ips` 使用当前 API 线路的域名。

## 代理

```rust
let client = Client::builder(config, nonce, app_uuid)
    .proxy("socks5://127.0.0.1:1080")
    .build()
    .await?;

client.set_proxy(Some("http://127.0.0.1:8080".into())).await?;
client.set_proxy(None).await?;
```

代理同时作用于 API 和图片请求。使用代理时，指定的 IP 由代理服务器连接。
