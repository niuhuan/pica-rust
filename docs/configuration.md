# 配置

配置是一个 JSON 对象，分为 `app`、`signing`、`routes`、`image`、`services`、`network` 六组。字段都可以省略：缺整个分组或分组内缺字段时，使用 2.6.79 的默认值。JSON 里写了的字段覆盖默认值。数组字段一旦出现就整段替换，不和默认数组合并。出现未知字段会报错。

`Config::builder()` 从同一套默认值开始。`Config::from_json`、`Config::from_file` 和 `ConfigBuilder::build` 会自动校验，直接构造 `Config` 时可以调用 `Config::validate`。

`app.nonce` 和 `app.app_uuid` 未提供、为 `null` 或空字符串时随机生成。每次加载都会重新生成，正式应用若要复用应把生成结果写回配置，见 [guides/device-identity.md](guides/device-identity.md)。

默认值取自 [`examples/config.2.6.79.json`](../examples/config.2.6.79.json)。

## app

请求头中的应用身份。服务端可能根据这些值决定返回内容。

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `app.version` | 字符串 | `app-version` 请求头 | `"2.3.1.20241111"` |
| `app.build_version` | 字符串 | `app-build-version` 请求头 | `"20250144"` |
| `app.channel` | 字符串 | `app-channel` 请求头 | `"1"` |
| `app.platform` | 字符串 | `app-platform` 请求头。官方 iOS 客户端也发送 `android` | `"android"` |
| `app.user_agent` | 字符串 | API 请求的 `User-Agent` | `"okhttp/3.8.1"` |
| `app.accept` | 字符串 | `accept` 请求头，声明 API 版本 | `"application/vnd.picacomic.com.v1+json"` |
| `app.image_quality` | 字符串 | 默认的 `image-quality` 请求头，影响章节图片接口返回的图片路径。可选 `low`、`medium`、`high`、`original` | `"medium"` |
| `app.nonce` | 字符串 | `nonce` 请求头，同时参与签名。每台设备生成一次并保存，格式见 [guides/device-identity.md](guides/device-identity.md) | 未提供时随机生成 |
| `app.app_uuid` | 字符串 | `app-uuid` 请求头。每台设备生成一次并保存 | 未提供时随机生成 |

## signing

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `signing.api_key` | 字符串 | `api-key` 请求头，同时参与签名 | `"C69BAF41DA5ABD1FFEDC6D2FEA56B"` |
| `signing.secret` | 字符串 | HMAC-SHA256 签名密钥。`Debug` 输出中显示为 `***` | 见示例配置 |

## routes

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `routes.initial` | 字符串 | 创建客户端时使用的线路，必须是 `routes.items` 中某条线路的域名 | `"picacomic.com"` |
| `routes.api_prefix` | 字符串 | API 主机的子域名前缀。线路域名为 `go2778.com` 时，API 地址是 `https://picaapi.go2778.com/` | `"picaapi"` |
| `routes.items` | 数组 | 可选线路，至少一条 | 见下 |
| `routes.items[].name` | 字符串 | 线路的显示名称，只用于展示 | `"分流1"` |
| `routes.items[].domain` | 字符串 | 线路根域名，线路的唯一标识，不能重复。切换线路、指定 IP 都使用这个域名 | `"go2778.com"` |

配置中不包含 IP。默认所有线路都使用系统 DNS，需要时在运行时通过 `Client::set_route_ips` 指定，见 [guides/routing.md](guides/routing.md)。

## image

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `image.static_path` | 字符串 | 图片路径前缀，拼在图床地址和图片路径之间。不能以 `/` 开头或结尾 | `"static"` |
| `image.rewrite_domains` | 字符串数组 | 这些根域名及其子域名会被替换成当前图片线路的域名，替换时保留子域名 | `["manhuabika.com", "diwodiwo.xyz", "picacomic.com", "go2778.com", ...]` |
| `image.rewrite_domains[]` | 字符串 | 单个可替换的图床根域名 | `"manhuabika.com"` |
| `image.subdomain_overrides` | 数组 | 替换域名时固定使用某个子域名，优先级高于保留原有子域名 | 见下 |
| `image.subdomain_overrides[].domain` | 字符串 | 原图床根域名 | `"diwodiwo.xyz"` |
| `image.subdomain_overrides[].subdomain` | 字符串 | 替换后使用的子域名 | `"storage1"` |
| `image.exclude_keywords` | 字符串数组 | 地址中包含这些关键词时不做域名替换，例如广告图片 | `["ad-channel", "pica-ad-api"]` |
| `image.exclude_keywords[]` | 字符串 | 单个排除关键词 | `"ad-channel"` |
| `image.user_agent` | 字符串 | 图片请求的 `User-Agent` | `"okhttp/3.8.1"` |
| `image.max_redirects` | 整数 | 下载图片时手动跟随重定向的最大次数，`0` 表示不跟随 | `5` |
| `image.official_domain` | 字符串 | 地址中包含该域名时保留重复的 `/static/static/`，其他地址会收成一个 `/static/` | `"picacomic.com"` |

## services

主站以外的服务。这些请求不带签名和 token。

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `services.recommendation` | URL 数组 | 推荐服务地址，按顺序尝试，前一个失败时换下一个 | `["https://macapi1.com", "https://macapi2.com", "https://macapi3.top"]` |
| `services.recommendation[]` | URL | 单个推荐服务地址 | `"https://macapi1.com"` |
| `services.candidate_ips` | URL 数组 | 候选 IP 查询服务地址，按顺序尝试 | 同上 |
| `services.candidate_ips[]` | URL | 单个候选 IP 查询服务地址 | `"https://macapi1.com"` |
| `services.init` | URL | 初始化配置地址，`init_info` 使用 | `"http://68.183.234.72/init"` |

## network

| 字段 | 类型 | 作用 | 默认值 |
| --- | --- | --- | --- |
| `network.timeout_secs` | 整数 | API 请求和整图下载的总超时，单位秒，必须大于 0 | `30` |
| `network.connect_timeout_secs` | 整数 | 建立连接的超时，单位秒 | `30` |
| `network.read_timeout_secs` | 整数 | 流式下载时两次读取之间允许的最长空闲时间，单位秒 | `30` |
| `network.probe_timeout_secs` | 整数 | 线路和 IP 测速的超时，单位秒 | `5` |
| `network.probe_fail_statuses` | 整数数组 | 测速时视为失败的 HTTP 状态码。官方测速只把拦截和服务端错误视为失败，所以默认为空数组 | `[]` |
| `network.probe_server_error_status` | 整数 | 大于等于该状态码的测速响应视为服务端错误 | `500` |
| `network.probe_blocked_status` | 整数 | 与 `probe_blocked_body` 一起判断请求是否被边缘节点拦截 | `403` |
| `network.probe_blocked_body` | 字符串 | 响应为上述状态码且正文包含该片段时视为被拦截，不区分大小写 | `"error code: 1034"` |
| `network.token_early_expiry_secs` | 整数 | token 距离过期不足这么多秒时，`is_token_valid` 返回 `false`。官方客户端使用 60 | `60` |
| `network.redirect_cache_size` | 整数 | 缓存的永久重定向（301、308）条数上限，`0` 表示不缓存 | `500` |

## 不属于配置的内容

- token：登录后由 `Client` 持有。
- IP 和代理：运行时设置。
