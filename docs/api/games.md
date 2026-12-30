# 游戏

## 游戏列表

- SDK：`game_page().page(page) -> PageData<GameSimple>`
- 请求：`GET games?page=`
- 界面：未确认。官方客户端声明了该接口，游戏详情页为 `GameDetail`

## 游戏详情

- SDK：`game_info(game_id) -> GameInfo`
- 请求：`GET games/{gameId}`
- 返回：介绍、截图、下载链接、是否已喜欢等
- 界面：`GameDetail`

## 喜欢游戏

- SDK：`switch_like_game(game_id) -> Action`
- 请求：`POST games/{gameId}/like`
- 界面：`GameDetail`

## 游戏评论

游戏评论相关接口见 [comments.md](comments.md)。

游戏图标和截图使用与漫画图片相同的 `Image` 结构，下载方式见 [services.md](services.md)。
