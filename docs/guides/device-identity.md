# 设备身份：nonce 和 app_uuid

每个 API 请求都带两个标识设备的请求头：

| 请求头 | 配置字段 | 作用 |
| --- | --- | --- |
| `nonce` | `app.nonce` | 参与签名。官方客户端在安装后生成一次并保存 |
| `app-uuid` | `app.app_uuid` | 标识设备。官方客户端根据设备信息生成并保存 |

它们写在配置里，创建客户端时不再单独传入：

```rust
let client = Client::builder(config).build().await?;
```

`nonce` 和 `app_uuid` 在 JSON 中缺失、为 `null` 或空字符串时，SDK 会随机生成。包含空格或非 ASCII 字符的值会在校验配置时被拒绝。

## 生成

```rust
let nonce = pica::generate_nonce()?;       // 32 个小写字母或数字
let app_uuid = pica::generate_app_uuid()?; // 32 个小写十六进制字符
```

格式与官方客户端一致。`Config::builder().build()` 和 `Config::from_json` 在未提供这两个值时也会调用同样的生成方法。

## 使用时机

- 未提供身份时，每次加载配置都会重新随机生成。
- 正式应用应在首次启动时生成一次，把结果写回保存的配置，之后一直复用。
- 重新登录、切换账号时读取并复用同一组值。
- 不要每次请求或每次创建 `Client` 时重新生成。
- 不要把同一组值写死在分发给所有用户的程序里，否则所有用户会共用同一个设备标识。

示例配置不包含这两个字段，因此每次从示例文件加载都会得到新的身份，只适合本地试用。

```rust
fn load_or_create(path: &str, generate: fn() -> pica::Result<String>) -> pica::Result<String> {
    if let Ok(value) = std::fs::read_to_string(path) {
        let value = value.trim().to_string();
        if !value.is_empty() {
            return Ok(value);
        }
    }
    let value = generate()?;
    std::fs::write(path, &value).map_err(|e| pica::Error::InvalidArgument(e.to_string()))?;
    Ok(value)
}

let mut config = pica::Config::from_file("config.json")?;
config.app.nonce = load_or_create("pica_nonce", pica::generate_nonce)?;
config.app.app_uuid = load_or_create("pica_uuid", pica::generate_app_uuid)?;
```

`Client::nonce()` 和 `Client::app_uuid()` 可以读回当前值。
