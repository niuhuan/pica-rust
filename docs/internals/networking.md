# 网络行为

## 官方客户端的线路

2.6.79 提供这些线路模式：

| 模式 | 域名 | 解析方式 |
| --- | --- | --- |
| 官方直连（默认） | `picacomic.com` | 系统 DNS |
| 官方增强 | `picacomic.com` | 固定 IP `172.66.173.71`、`104.20.42.9` |
| 分流 1 到 6 | `go2778.com`、`part26.art`、`part26.click`、`part26.help`、`part26.sbs`、`part26.top` | 系统 DNS；开启边缘优选后使用优选出的 IP |
| 智能优选 | `picacomic.com` | 从候选 IP 中测速选出最多 8 个 |

API 和图片使用各自独立的 HTTP 客户端和连接池，但跟随同一条线路和同一种解析方式。指定的 IP 作用于整条线路的根域名及其子域名，其他域名使用系统 DNS。

## SDK 的对应关系

| 官方模式 | SDK 做法 |
| --- | --- |
| 官方直连、分流（默认） | `set_route(domain)`，使用系统 DNS |
| 官方增强 | `set_route("picacomic.com")` 后 `set_route_ips("picacomic.com", ips)`，IP 由调用方提供 |
| 智能优选、边缘优选 | SDK 提供 `query_candidate_ips`、`probe_ip` 和 `set_route_ips`，选择过程由调用方完成 |

SDK 同样为 API 和图片分别创建客户端，图片默认跟随 API 线路，也可以通过 `set_image_route` 单独设置。

## 官方客户端的其他网络行为

这些行为 SDK 没有实现，由应用按需处理：

- 连接失败时更换 IP 重试，最多 2 次。
- 把返回拦截页面的 IP 加入黑名单。
- 智能优选中的候选 IP 收集、测速和定期更新。
- 通过公共 DNS 服务器查询。

## 图片下载流程

官方客户端下载一张漫画图片的过程：

1. 请求 `comics/{comicId}/order/{order}/pages`，通过 `image-quality` 选择画质。
2. 拼出 `{fileServer}/static/{path}`。
3. 已知图床换成当前线路的域名。
4. 用图片客户端请求，不带签名和 token。
5. 手动跟随重定向，并缓存永久重定向。
6. 在线阅读时交给图片加载库缓存；离线下载时失败重试并写入文件。

SDK 实现了第 2 到 5 步，并提供整图和流式下载。第 1 步由调用方发起，第 6 步由应用负责。

## 测速

官方客户端测试一个 IP 时，请求 `https://picaapi.{domain}/`，带 `Range: bytes=0-0`。连接失败视为不可达，403 且正文包含 `error code: 1034` 视为被拦截，5xx 视为服务端错误，其他响应视为可用。SDK 的 `probe_routes` 和 `probe_ip` 使用相同的请求和判定规则，阈值来自配置。
