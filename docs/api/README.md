# 接口总览

每个接口都列出 SDK 方法、HTTP 请求、用途，以及官方 Android 客户端 2.6.79 在哪个界面使用它。界面名称来自官方客户端的导航路由，例如 `ComicDetail` 是漫画详情页。无法从反编译代码确认的标注为“未确认”。

除特别说明外，所有接口都需要登录，SDK 会自动签名并带上 token。业务请求返回可 `.await` 的 builder，链式设置参数后才会发送。

| 分类 | 内容 |
| --- | --- |
| [account.md](account.md) | 注册、登录、个人信息、打卡、修改资料 |
| [comics.md](comics.md) | 分类、列表、详情、章节、图片、收藏、排行、推荐 |
| [comments.md](comments.md) | 漫画和游戏评论、回复、点赞、举报 |
| [games.md](games.md) | 游戏列表、详情、点赞 |
| [services.md](services.md) | 图片下载、推荐服务、候选 IP、初始化配置、测速 |

## 客户端方法

这些方法不访问业务接口：

| 方法 | 作用 |
| --- | --- |
| `Client::builder` | 创建客户端 |
| `login`、`token`、`set_token`、`logout` | 登录状态，见 [../guides/authentication.md](../guides/authentication.md) |
| `token_expires_at`、`is_token_valid`、`is_token_expired` | 检查 token |
| `subscribe_auth_events` | 订阅登录失效和持久化错误事件 |
| `route`、`set_route`、`route_ips`、`set_route_ips` | 线路 |
| `image_route`、`set_image_route` | 图片线路 |
| `set_proxy` | 代理 |
| `nonce`、`app_uuid`、`config` | 读取当前设置 |
