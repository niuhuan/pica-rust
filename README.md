# pica-rust

哔咔漫画 API 的 Rust 客户端，请求行为对齐 Android 客户端 2.6.79。

- 域名、版本号、签名参数和图片规则全部来自外部配置，库里不内置任何取值。
- `Client` 可以随意克隆，所有克隆共享连接池、登录状态和线路。
- 登录后自动持有 token，可选接入应用自己的持久化。
- 支持切换线路、运行时指定 IP、查询候选 IP、线路测速，以及整图和流式下载图片。

## 快速上手

```toml
[dependencies]
pica = { git = "https://github.com/niuhuan/pica-rust.git", branch = "master" }
```

```rust
use pica::{Client, Config, generate_app_uuid, generate_nonce};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::from_file("config.json")?;

    // 首次启动时生成并保存，之后每次启动都读取同一组值。
    let client = Client::builder(config, generate_nonce()?, generate_app_uuid()?)
        .build()
        .await?;

    client.login("username", "password").await?;
    let profile = client.user_profile().await?;
    println!("{}", profile.name);
    Ok(())
}
```

仓库附带一份 2.6.79 的示例配置 [`examples/config.2.6.79.json`](examples/config.2.6.79.json)。交互式示例见下文。

## 文档

| 文档 | 内容 |
| --- | --- |
| [docs/getting-started.md](docs/getting-started.md) | 安装、准备配置、运行示例 |
| [docs/configuration.md](docs/configuration.md) | 每个配置项的作用、类型和取值 |
| [docs/guides/device-identity.md](docs/guides/device-identity.md) | `nonce` 和 `app_uuid` 的生成与复用 |
| [docs/guides/authentication.md](docs/guides/authentication.md) | 登录、token 和持久化 |
| [docs/guides/routing.md](docs/guides/routing.md) | 线路、指定 IP、候选 IP、测速和代理 |
| [docs/guides/images.md](docs/guides/images.md) | 图片地址和下载 |
| [docs/guides/concurrency.md](docs/guides/concurrency.md) | 克隆、多线程和线路切换 |
| [docs/guides/errors.md](docs/guides/errors.md) | 错误类型和处理方式 |
| [docs/api/README.md](docs/api/README.md) | 接口总览，以及每个接口在官方客户端中的使用界面 |
| [docs/internals/signing.md](docs/internals/signing.md) | 签名算法和请求头 |
| [docs/internals/session.md](docs/internals/session.md) | 官方登录状态与 SDK 的对应关系 |
| [docs/internals/networking.md](docs/internals/networking.md) | 官方线路、图片下载和测速行为 |
| [docs/migration.md](docs/migration.md) | 从 0.1 迁移 |

## 示例

```text
cargo run --example basic
```

示例会在终端询问账号和密码，密码每输入一个字符显示一个 `*`，然后依次获取个人信息、头像、分类、列表、漫画详情和章节，并把第一张图片保存到临时目录。

## 测试

```text
cargo test
PICA_USERNAME=... PICA_PASSWORD=... cargo test --test live -- --ignored
```

## 许可证

MIT
