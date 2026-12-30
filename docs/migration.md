# 从 0.1 迁移

0.2 是一次不兼容升级。

## 创建客户端

0.1：

```rust
let client = Client::new().await;
client.login("user", "pass").await?;
```

0.2：

```rust
let config = Config::from_file("config.json")?;
let client = Client::builder(config).build().await?;
client.login("user", "pass").await?;
```

- 配置可以省略字段，缺省时使用 2.6.79 默认值。`nonce` 和 `app_uuid` 写在可选的 `app.nonce` 和 `app.app_uuid` 中，未提供时随机生成。示例配置见 `examples/config.2.6.79.json`。最短用法：`Client::builder(Config::builder().build()?).build().await?`。
- `Client` 实现了 `Clone`，不再需要 `Arc<Client>`。
- `login` 返回 token。`token()` 返回 `Option<String>`，不再是异步方法。
- `set_token` 改为异步方法。

## 线路和分流

| 0.1 | 0.2 |
| --- | --- |
| `set_switch_addresses(addrs)` | `set_route_ips(domain, ips)` |
| `clear_switch_addresses()` | `set_route_ips(domain, vec![])` |
| `set_host(host)` | `set_route(domain)` |
| `set_image_switch_host(host)` | 不再需要，图片地址按线路自动替换域名 |
| `set_image_use_dns_overrides(bool)` | `set_image_route(ImageRoute::SystemDns)` |
| `set_proxy(proxy)` | 不变 |

0.1 默认把所有域名解析到一组固定 IP。0.2 默认使用系统 DNS。

## 图片

- `download_image` 的参数不变，返回值仍可当作字节使用。
- 新增 `download_image_stream` 和 `image_url`。
- 默认画质从 `original` 改为配置中的 `app.image_quality`，示例配置为 `medium`。

## 数据模型

- 时间字段从 `chrono::DateTime<Utc>` 改为 `jiff::Timestamp`。
- 新增 `Announcement`、`RecommendationResponse` 等类型。

## 错误

- 新增 `Error::Config`、`Error::InvalidArgument`、`Error::Unauthorized`、`Error::NotLoggedIn`。
- `Error::Http` 增加了 `code` 和 `error` 字段。
- 移除了 `Error::InvalidAddress`。

## 已废弃的方法

`comic_recommendation`、`forgot_password`、`reset_password`、`update_password`、`hide_comment` 仍然可用，但已标记为废弃。相关推荐请改用 `recommended_comic_ids`。

## 请求写法

业务请求改为链式 builder，`.await` 时才发送：

```rust
let comics = client.comics().category("嗶咔汉化").page(1).await?;
let pictures = client.comic_ep_pictures(comic_id, ep_order).quality("original").await?;
```

`comics(...)` 的多参数形式、`comics_builder()` 和 `comic_ep_pictures_with_quality(...)` 已移除。页码、排序等未设置时使用默认值。
