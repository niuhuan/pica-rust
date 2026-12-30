# 签名

每个 API 请求都带 `signature` 请求头。

## 计算方式

```text
path   = 请求路径去掉开头的 /，有查询串时加上 ? 和查询串原文
raw    = lower(path + time + nonce + METHOD + api_key)
signature = hex(HMAC-SHA256(secret, raw))
```

- `time`：Unix 秒，同时放在 `time` 请求头中。
- `METHOD`：大写的 HTTP 方法，拼接后再整体转小写。
- `api_key` 和 `secret` 来自配置。

SDK 使用实际发出的 URL 计算路径和查询串，因此查询参数经过 URL 编码后，签名和请求保持一致。实现见 `signature()`。

## 请求头

| 请求头 | 来源 |
| --- | --- |
| `api-key` | `signing.api_key` |
| `accept` | `app.accept` |
| `app-channel` | `app.channel` |
| `time` | 当前 Unix 秒 |
| `nonce` | `app.nonce` |
| `signature` | 按上面的方式计算 |
| `app-version` | `app.version` |
| `app-uuid` | `app.app_uuid` |
| `app-platform` | `app.platform` |
| `app-build-version` | `app.build_version` |
| `User-Agent` | `app.user_agent` |
| `image-quality` | 默认使用 `app.image_quality`，章节图片接口可以单独指定 |
| `authorization` | 当前 token。登录、注册以及没有 token 时不发送 |
| `Content-Type` | 有请求正文时为 `application/json; charset=UTF-8` |

## 响应

```json
{ "code": 200, "message": "success", "data": {} }
```

SDK 先检查 HTTP 状态码，再检查 `code` 是否为 200，最后把 `data` 解析成返回类型。没有返回数据的接口，`data` 可以是 `null`、缺失或空对象。
