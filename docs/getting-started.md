# 快速开始

## 环境

- Rust 1.89 或更高版本。
- 默认启用 `rustls` TLS 后端。需要使用系统 TLS 时，关闭默认特性并启用 `native-tls`：

```toml
pica = { git = "https://github.com/niuhuan/pica-rust.git", default-features = false, features = ["native-tls"] }
```

在 Android 上使用默认的 `rustls` 时，需要在应用启动时初始化证书校验，参见 `rustls-platform-verifier` 的说明。使用 `native-tls` 时不需要这一步。

## 准备配置

库内置 2.6.79 的默认值。最短用法不需要配置文件：

```rust
let client = pica::Client::builder(pica::Config::builder().build()?).build().await?;
```

需要改个别字段时，可以从默认值开始改，或只在 JSON 里写出要覆盖的字段：

```rust
let config = pica::Config::builder()
    .initial_route("go2778.com")
    .build()?;
```

```text
cp examples/config.2.6.79.json config.json
```

每个字段的含义和默认值见 [configuration.md](configuration.md)。缺省字段会回填默认值。

## 设备身份

`app.nonce` 和 `app.app_uuid` 是每台设备的身份。配置里没有提供时，每次加载都会重新随机生成。正式应用应在首次启动时生成一次并写回配置，之后一直复用，详见 [guides/device-identity.md](guides/device-identity.md)。示例配置里不包含这两个字段。

## 第一次调用

```rust
let config = pica::Config::from_file("config.json")?;
let client = pica::Client::builder(config).build().await?;

client.login("username", "password").await?;
let categories = client.categories().await?;
```

登录成功后，`Client` 会在内存中保存 token，后续请求自动带上。

## 运行示例

```text
cargo run --example basic
cargo run --example basic -- path/to/config.json
```

示例依次执行：

1. 在终端输入账号和密码，密码显示为 `*`。
2. 登录并获取个人信息，下载头像。
3. 获取分类，读取第一个可用分类下的漫画列表。
4. 获取第一部漫画的详情和章节。
5. 下载第一章的第一张图片，保存到系统临时目录并打印路径。

## 下一步

- 需要保持登录状态：阅读 [guides/authentication.md](guides/authentication.md)。
- 网络无法直连：阅读 [guides/routing.md](guides/routing.md)。
- 下载漫画图片：阅读 [guides/images.md](guides/images.md)。
