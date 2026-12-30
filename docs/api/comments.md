# 评论

漫画评论和游戏评论使用相同的评论结构 `Comment`，子评论也使用相同的接口。

## 漫画评论

- SDK：`comic_comments(comic_id).page(page) -> CommentsResponse`
- 请求：`GET comics/{comicId}/comments?page=`
- 返回：`comments` 分页数据，以及置顶评论
- 界面：`CommentScreen`，从 `ComicDetail` 进入

## 游戏评论

- SDK：`game_comments(game_id).page(page) -> GameCommentsResponseData`
- 请求：`GET games/{gameId}/comments?page=`
- 界面：`GameDetail`

## 子评论

- SDK：`comment_children(comment_id).page(page)`、`game_comment_children(comment_id).page(page)`
- 请求：`GET comments/{commentId}/childrens?page=`
- 界面：`CommentScreen`

## 发表评论

| SDK | 请求 | 界面 |
| --- | --- | --- |
| `post_comment(comic_id, content)` | `POST comics/{comicId}/comments` | `CommentScreen` |
| `post_game_comment(game_id, content)` | `POST games/{gameId}/comments` | `GameDetail` |
| `post_child_comment(comment_id, content)` | `POST comments/{commentId}` | `CommentScreen` |

## 点赞评论

- SDK：`switch_like_comment(comment_id) -> Action`
- 请求：`POST comments/{commentId}/like`
- 界面：`CommentScreen`

## 举报评论

- SDK：`report_comment(comment_id)`
- 请求：`POST comments/{commentId}/report`，正文为 `{}`
- 界面：`CommentScreen`

## 我的评论

- SDK：`my_comments().page(page) -> PageData<MyComment>`
- 请求：`GET users/my-comments?page=`
- 界面：`MyComments`

## 已废弃

| SDK | 请求 | 说明 |
| --- | --- | --- |
| `hide_comment(comment_id)` | `POST comments/{commentId}/delete` | 管理员隐藏评论，2.6.79 中已不再使用 |
