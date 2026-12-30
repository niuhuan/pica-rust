# 漫画

## 分类

- SDK：`categories() -> Vec<Category>`
- 请求：`GET categories`
- 界面：`Category`、`ComicList`。分类的 `is_web` 为真时，官方客户端用网页打开 `link`

## 首页合集

- SDK：`collections() -> Vec<Collection>`
- 请求：`GET collections`
- 界面：`ComicHome`

## 公告

- SDK：`announcements().page(page).platform(platform) -> PageData<Announcement>`。未设置时 `page` 为 1，`platform` 使用配置中的 `app.platform`
- 请求：`GET announcements?page=&platform=`
- 界面：`ComicHome` 和 `AnnouncementList`

## 漫画列表

- SDK：`comics().category().tag().author().creator_id().chinese_team().sort().page()`。未设置时 `sort` 为默认排序，`page` 为 1。请求在 `.await` 时发送
- 请求：`GET comics?c=&t=&a=&ca=&ct=&s=&page=`
- 界面：`ComicList`，从分类、标签、作者、上传者等入口进入

排序 `Sort`：

| 常量 | 值 | 含义 |
| --- | --- | --- |
| `SORT_DEFAULT` | `ua` | 默认 |
| `SORT_TIME_NEWEST` | `dd` | 新到旧 |
| `SORT_TIME_OLDEST` | `da` | 旧到新 |
| `SORT_LIKE_MOST` | `ld` | 最多喜欢 |
| `SORT_VIVE_MOST` | `vd` | 最多观看 |

## 搜索

- SDK：`advanced_search(keyword).sort().page().categories()`
- 请求：`POST comics/advanced-search?page=`，正文 `{ "keyword", "sort", "categories"? }`
- 界面：`Search`

## 热搜词

- SDK：`hot_keywords() -> Vec<String>`
- 请求：`GET keywords`
- 界面：`Search`

## 随机

- SDK：`comics_random() -> Vec<ComicSimple>`
- 请求：`GET comics/random`
- 界面：未确认

## 排行榜

- SDK：`leaderboard(leaderboard_type)`，取值为 `H24`、`D7`、`D30`
- 请求：`GET comics/leaderboard?tt=&ct=VC`
- 界面：`Leaderboard`

## 骑士榜

- SDK：`leaderboard_of_knight() -> Vec<Knight>`
- 请求：`GET comics/knight-leaderboard`
- 界面：`KnightLeaderboard`

## 漫画详情

- SDK：`comic_info(comic_id) -> ComicInfo`
- 请求：`GET comics/{comicId}`
- 界面：`ComicDetail`

## 章节

- SDK：`comic_eps(comic_id).page(page) -> PageData<ComicEp>`
- 请求：`GET comics/{comicId}/eps?page=`
- 界面：`ComicDetail`

## 章节图片

- SDK：`comic_ep_pictures(comic_id, ep_order).page(page).quality(image_quality)`
- 请求：`GET comics/{comicId}/order/{order}/pages?page=`，画质由 `image-quality` 请求头决定
- 界面：`Reader`

返回的每一项包含 `media.file_server` 和 `media.path`，下载方式见 [services.md](services.md)。

## 喜欢与收藏

| SDK | 请求 | 界面 |
| --- | --- | --- |
| `switch_like(comic_id)` | `POST comics/{comicId}/like` | `ComicDetail`、`Reader` |
| `switch_favourite(comic_id)` | `POST comics/{comicId}/favourite` | `ComicDetail` |
| `favourite_comics().sort(sort).page(page)` | `GET users/favourite?s=&page=` | `Favorites`、`Bookshelf` |

## 推荐

- SDK：`recommended_comic_ids(comic_id).limit(limit) -> Vec<String>`。未设置时 `limit` 为 6
- 请求：推荐服务 `GET /picacomic/rec/{comicId}?limit=`，不带签名和 token，见 [services.md](services.md)
- 返回：漫画 ID 列表，需要再调用 `comic_info` 获取详情
- 界面：`ComicDetail`

## 已废弃

| SDK | 请求 | 说明 |
| --- | --- | --- |
| `comic_recommendation(comic_id)` | `GET comics/{comicId}/recommendation` | 旧版相关推荐，2.6.79 改用推荐服务 |
