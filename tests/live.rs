//! 线上只读测试，默认忽略。运行方式：
//!
//! ```text
//! PICA_USERNAME=... PICA_PASSWORD=... cargo test --test live -- --ignored
//! ```
//!
//! 可选：`PICA_CONFIG` 指定配置文件，默认使用 `examples/config.2.6.79.json`。
//! 测试不会打印密码或 token，也不会改动账号数据。

use std::sync::OnceLock;

use pica::{Client, Config, Sort};
use tokio::sync::Mutex;

static CLIENT: OnceLock<Mutex<Option<Client>>> = OnceLock::new();

fn config() -> Config {
    let path = std::env::var("PICA_CONFIG").unwrap_or_else(|_| {
        concat!(env!("CARGO_MANIFEST_DIR"), "/examples/config.2.6.79.json").to_string()
    });
    Config::from_file(path).expect("config")
}

async fn anonymous_client() -> Client {
    Client::builder(config()).build().await.expect("client")
}

async fn client() -> Client {
    let lock = CLIENT.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().await;
    if let Some(client) = guard.as_ref() {
        return client.clone();
    }
    let client = anonymous_client().await;
    let username = std::env::var("PICA_USERNAME").expect("PICA_USERNAME");
    let password = std::env::var("PICA_PASSWORD").expect("PICA_PASSWORD");
    client.login(&username, &password).await.expect("login");
    *guard = Some(client.clone());
    client
}

#[tokio::test]
#[ignore]
async fn profile_categories_and_list() {
    let client = client().await;
    let profile = client.user_profile().await.unwrap();
    assert!(!profile.id.is_empty());
    let categories = client.categories().await.unwrap();
    assert!(!categories.is_empty());
    let comics = client
        .comics(None, None, None, None, None, Sort::SORT_DEFAULT, 1)
        .await
        .unwrap();
    assert!(!comics.docs.is_empty());
}

#[tokio::test]
#[ignore]
async fn comic_detail_chapters_and_first_image() {
    let client = client().await;
    let comics = client
        .comics(None, None, None, None, None, Sort::SORT_DEFAULT, 1)
        .await
        .unwrap();
    let comic = &comics.docs[0];
    let detail = client.comic_info(comic.id.clone()).await.unwrap();
    assert_eq!(detail.id, comic.id);
    let eps = client.comic_eps(comic.id.clone(), 1).await.unwrap();
    let ep = eps.docs.iter().min_by_key(|ep| ep.order).unwrap();
    let pictures = client
        .comic_ep_pictures(comic.id.clone(), ep.order, 1)
        .await
        .unwrap();
    let first = &pictures.docs[0];
    let bytes = client
        .download_image(&first.media.file_server, &first.media.path)
        .await
        .unwrap();
    assert!(bytes.len() > 1000);
}

#[tokio::test]
#[ignore]
async fn read_only_endpoints() {
    let client = client().await;
    client.collections().await.unwrap();
    client.hot_keywords().await.unwrap();
    client.comics_random().await.unwrap();
    client.leaderboard("H24").await.unwrap();
    client.announcements(1, "android").await.unwrap();
    client
        .favourite_comics(Sort::SORT_DEFAULT, 1)
        .await
        .unwrap();
    client.my_comments(1).await.unwrap();
    client.game_page(1).await.unwrap();
    // 随机漫画里经常没有推荐结果。最新列表里的漫画目前能拿到推荐。
    let comics = client
        .comics(None, None, None, None, None, Sort::SORT_TIME_NEWEST, 1)
        .await
        .unwrap();
    assert!(!comics.docs.is_empty());
    let mut recommended = Vec::new();
    for comic in &comics.docs {
        recommended = client.recommended_comic_ids(&comic.id, 6).await.unwrap();
        if !recommended.is_empty() {
            client.comic_comments(comic.id.clone(), 1).await.unwrap();
            break;
        }
    }
    assert!(!recommended.is_empty());
}

#[tokio::test]
#[ignore]
async fn route_probe_and_candidate_ips() {
    let client = anonymous_client().await;
    let results = client.probe_routes().await;
    assert!(results.iter().any(|r| r.is_ok()), "{results:?}");
    let candidates = client
        .query_candidate_ips("picaapi.picacomic.com")
        .await
        .unwrap();
    assert!(!candidates.ok_ips().is_empty());
}
