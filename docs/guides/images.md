# 图片

## 获取图片信息

封面、头像和章节图片都使用同一个结构 `Image`，包含 `file_server` 和 `path`：

```rust
let pictures = client.comic_ep_pictures(comic_id, ep_order).await?;
let first = &pictures.docs[0].media;
```

画质由章节图片接口根据 `image-quality` 请求头决定，体现在返回的 `path` 中。默认画质来自配置，也可以单独指定：

```rust
client
    .comic_ep_pictures(comic_id, ep_order)
    .quality("original")
    .await?;
```

## 图片地址

`Client::image_url` 按官方规则拼出地址：

1. 拼成 `{file_server}/{static_path}/{path}`。`file_server` 已经以 `static_path` 结尾时不再重复添加。
2. 地址包含 `exclude_keywords` 中的关键词时，直接使用拼好的地址。
3. 图床主机属于 `rewrite_domains` 时，把根域名换成当前图片线路的域名，保留子域名。`subdomain_overrides` 中的域名换成固定子域名，例如 `storage1.{线路域名}`。
4. 合并路径中重复的斜杠。地址中不含 `image.official_domain` 时，把重复的 `/static/static/` 收成一个。

```rust
let url = client.image_url(&first.file_server, &first.path);
```

不使用 `Client` 时，可以直接调用 `pica::image_url(&config.image, route_domain, file_server, path)`。

## 下载

```rust
// 整张图片
let bytes: Vec<u8> = client.download_image(&first.file_server, &first.path).await?;

// 流式下载
let mut stream = client.download_image_stream(&first.file_server, &first.path).await?;
println!("{:?} {:?}", stream.content_type(), stream.content_length());
while let Some(chunk) = stream.chunk().await? {
    // 写入文件
}
```

- 图片请求不带签名和 token，只带配置中的 `image.user_agent`。
- 整图下载受 `network.timeout_secs` 限制。流式下载只限制连接超时和读取空闲时间。
- 图片客户端不自动跟随重定向，而是手动跟随，最多 `image.max_redirects` 次。301 和 308 的结果会被缓存，最多 `network.redirect_cache_size` 条。
- 图片请求使用独立的连接池，解析方式由图片线路决定，见 [routing.md](routing.md)。

## SDK 不做的事情

图片缓存、下载队列、失败重试和并发控制由应用负责。官方客户端在线阅读时使用 Coil 缓存，离线下载时失败后按退避策略重试。
