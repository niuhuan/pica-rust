# 登录状态

## 官方客户端的做法

官方客户端 2.6.79 使用 JWT 作为登录凭证，放在 `authorization` 请求头中，不使用 cookie。

- **保存**：token 用 Android Keystore 中的密钥以 AES/GCM 加密后保存在本地。
- **启动检查**：从线路选择页进入应用时，读取 JWT 的 `exp`，距离过期不足 60 秒就视为失效，并弹出登录框。
- **请求时**：请求拦截器在收到 401 时，只有当前 token 仍然是发出该请求时的那个，才清除 token 并通知界面。这样，较早发出的请求返回的 401 不会清掉刚登录得到的新 token。
- **刷新**：没有刷新 token 的机制，代码中只剩下删除 `refresh_token` 的残留逻辑。
- **记住密码**：勾选后，账号和密码加密保存，只用于回填登录表单，仍由用户提交。

## SDK 的做法

| 官方行为 | SDK |
| --- | --- |
| 加密保存 token | 由应用通过 `TokenStore` 决定如何保存 |
| 启动时检查 `exp` | `build` 时丢弃已过期的 token；`is_token_valid` 使用配置的提前量 |
| 401 时按代次清除 token | 相同。每次设置或清除 token 都会递增代次 |
| 弹出登录框 | 返回 `Error::Unauthorized` 并发送 `AuthEvent::Expired`，由应用决定 |
| 记住密码 | 不保存密码 |

SDK 不自动重新登录。需要时，应用可以在收到 `Expired` 后自行调用 `login`。
