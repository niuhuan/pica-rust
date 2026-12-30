# 设备身份：nonce 和 app_uuid

每个 API 请求都带两个标识设备的请求头：

| 请求头 | 作用 |
| --- | --- |
| `nonce` | 参与签名。官方客户端在安装后生成一次并保存 |
| `app-uuid` | 标识设备。官方客户端根据设备信息生成并保存 |

SDK 要求在创建客户端时传入这两个值：

```rust
let client = Client::builder(config, nonce, app_uuid).build().await?;
```

SDK 不会自动生成它们，空值或包含空格、非 ASCII 字符的值会被拒绝。

## 生成

```rust
let nonce = pica::generate_nonce()?;       // 32 个小写字母或数字
let app_uuid = pica::generate_app_uuid()?; // 32 个小写十六进制字符
```

格式与官方客户端一致。

## 使用时机

- 应用首次启动时，如果本地没有保存，就各生成一次并保存。
- 之后每次启动、重新登录、切换账号，都读取并复用同一组值。
- 不要每次请求或每次创建 `Client` 时重新生成。
- 不要把同一组值写死在分发给所有用户的程序里，否则所有用户会共用同一个设备标识。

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

let nonce = load_or_create("pica_nonce", pica::generate_nonce)?;
let app_uuid = load_or_create("pica_uuid", pica::generate_app_uuid)?;
```

`Client::nonce()` 和 `Client::app_uuid()` 可以读回当前值。
