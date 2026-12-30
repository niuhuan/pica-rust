# 图片与辅助服务

## 图片下载

| SDK | 作用 |
| --- | --- |
| `image_url(file_server, path)` | 按当前图片线路拼出图片地址 |
| `download_image(file_server, path) -> Vec<u8>` | 下载整张图片 |
| `download_image_stream(file_server, path) -> ImageStream` | 流式下载 |

- 请求：`GET {fileServer}/static/{path}`，经过域名替换，见 [../guides/images.md](../guides/images.md)
- 不带签名和 token
- 界面：所有显示封面、头像和漫画页面的地方，包括 `ComicHome`、`ComicList`、`ComicDetail`、`Reader`、`Profile`

## 推荐服务

- SDK：`recommended_comic_ids(comic_id).limit(limit)`
- 请求：`GET {services.recommendation}/picacomic/rec/{comicId}?limit=`
- 返回：`code` 为 1 表示成功，`recommendations` 是漫画 ID 列表
- 按配置顺序尝试各个地址
- 界面：`ComicDetail`

官方客户端还会向推荐服务上报用户行为，SDK 暂未实现。

## 候选 IP

- SDK：`query_candidate_ips(host) -> CandidateIps`
- 请求：`GET {services.candidate_ips}/app/picacomic/dns/resolve?domain=`
- 界面：官方客户端在“智能优选”线路中内部使用，没有单独的界面

## 初始化配置

- SDK：`init_info() -> InitInfo`
- 请求：`GET {services.init}`，不带签名和 token
- 返回：`status`、`addresses`、`waka`、`adKeyword`
- 界面：应用启动时内部调用

2.6.79 中 `addresses` 只被保存，没有看到用于选择线路。

## 测速

| SDK | 作用 |
| --- | --- |
| `probe_routes()` | 并发测试所有线路 |
| `probe_ip(domain, ip)` | 测试某条线路下的单个 IP |

- 请求：`GET https://{api_prefix}.{domain}/`，带 `Range: bytes=0-0`，不带签名和 token
- 界面：官方客户端的线路选择页在内部测速
