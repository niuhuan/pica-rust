# 账号

## 登录

- SDK：`login(email, password) -> String`
- 请求：`POST auth/sign-in`，正文 `{ "email", "password" }`，不带 token
- 返回：token，SDK 会自动保存
- 界面：登录对话框。官方客户端在启动时发现 token 失效，或用户执行需要登录的操作时弹出

`email` 是登录名，不一定是邮箱。

## 注册

- SDK：`register(RegisterDto)`
- 请求：`POST auth/register`，不带 token
- 正文：`email`、`password`、`name`、`birthday`、`gender`、三组密保问题和答案 `question1..3`、`answer1..3`
- 界面：未确认。官方客户端声明了该接口

## 个人信息

- SDK：`user_profile() -> UserProfile`
- 请求：`GET users/profile`
- 返回：`data.user`，包含昵称、等级、经验、头像、是否已打卡等
- 界面：`Profile`（我的）、`ComicHome`，以及需要显示当前用户信息的页面

## 打卡

- SDK：`punch_in() -> PunchStatus`
- 请求：`POST users/punch-in`
- 返回：`data.res.status`
- 界面：`Profile`

## 修改签名

- SDK：`update_slogan(slogan)`
- 请求：`PUT users/profile`，正文 `{ "slogan" }`
- 界面：`Profile` 的编辑资料

## 修改头像

- SDK：`update_avatar(jpeg_bytes)`
- 请求：`PUT users/avatar`，正文 `{ "avatar": "data:image/jpeg;base64,..." }`
- 界面：`Profile` 的编辑资料

头像地址在 `UserProfile.avatar` 中，下载方式见 [services.md](services.md)。

## 已废弃

这些接口在 2.6.79 中已不再使用，SDK 保留并标记为 `#[deprecated]`：

| SDK | 请求 | 说明 |
| --- | --- | --- |
| `forgot_password(email)` | `POST auth/forgot-password` | 获取密保问题 |
| `reset_password(email, question_no, answer)` | `POST auth/reset-password` | 用密保答案重置密码 |
| `update_password(old, new)` | `PUT users/password` | 修改密码，字段为 `old_password`、`new_password` |
