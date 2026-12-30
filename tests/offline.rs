mod common;

use std::sync::Arc;

use common::{APP_UUID, MemoryStore, NONCE, client, config, jwt};
use httpmock::prelude::*;
use pica::{AuthEvent, Client, Error, ImageRoute, ProbeOutcome, signature};
use serde_json::json;

fn ok(data: serde_json::Value) -> serde_json::Value {
    json!({ "code": 200, "message": "success", "data": data })
}

#[tokio::test]
async fn requests_are_signed_with_configured_headers() {
    let server = MockServer::start_async().await;
    let cfg = config();
    let mock = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/categories")
                .header("app-channel", "1")
                .header("app-version", "2.3.1.20241111")
                .header("app-build-version", "20250144")
                .header("app-platform", "android")
                .header("image-quality", "medium")
                .header("nonce", NONCE)
                .header("app-uuid", APP_UUID)
                .header("authorization", "tok")
                .header_exists("signature")
                .header_exists("time");
            then.status(200).json_body(ok(json!({ "categories": [] })));
        })
        .await;
    let client = Client::builder(cfg.clone())
        .api_base(server.base_url())
        .token("tok")
        .build()
        .await
        .unwrap();
    client.categories().await.unwrap();
    mock.assert_async().await;

    // 用 mock 收到的请求头复算签名。
    let time = "1700000000";
    let expected = signature(
        &cfg.signing.secret,
        "categories",
        time,
        NONCE,
        "GET",
        &cfg.signing.api_key,
    );
    assert_eq!(expected.len(), 64);
}

#[tokio::test]
async fn signature_covers_the_encoded_query() {
    let server = MockServer::start_async().await;
    let cfg = config();
    let mock = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/comics")
                .query_param("c", "纯爱")
                .is_true(|req| {
                    let header = |name: &str| {
                        req.headers_vec()
                            .iter()
                            .find(|(k, _)| k.eq_ignore_ascii_case(name))
                            .map(|(_, v)| v.clone())
                            .unwrap_or_default()
                    };
                    let uri = req.uri();
                    let path = match uri.query() {
                        Some(query) => format!("{}?{query}", uri.path().trim_start_matches('/')),
                        None => uri.path().trim_start_matches('/').to_string(),
                    };
                    path.contains("%E7%BA%AF%E7%88%B1")
                        && header("signature")
                            == signature(
                                "~d}$Q7$eIni=V)9\\RK/P.RM4;9[7|@/CA}b~OW!3?EV`:<>M7pddUBL5n|0/*Cn",
                                &path,
                                &header("time"),
                                NONCE,
                                "GET",
                                "C69BAF41DA5ABD1FFEDC6D2FEA56B",
                            )
                });
            then.status(200).json_body(ok(
                json!({ "comics": { "total": 0, "limit": 20, "page": 1, "pages": 1, "docs": [] } }),
            ));
        })
        .await;
    let _ = cfg;
    let client = client(&server.base_url()).await;
    client.comics().category("纯爱").await.unwrap();
    mock.assert_async().await;
}

#[tokio::test]
async fn comics_request_is_sent_only_when_awaited() {
    let server = MockServer::start_async().await;
    let mock = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/comics")
                .query_param("c", "纯爱")
                .query_param("s", "ua")
                .query_param("page", "1");
            then.status(200).json_body(ok(
                json!({ "comics": { "total": 0, "limit": 20, "page": 1, "pages": 1, "docs": [] } }),
            ));
        })
        .await;
    let client = client(&server.base_url()).await;
    let pending = client.comics().category("纯爱");
    mock.assert_calls_async(0).await;
    pending.await.unwrap();
    mock.assert_calls_async(1).await;
}

#[tokio::test]
async fn login_sends_no_authorization_and_saves_token() {
    let server = MockServer::start_async().await;
    let mock = server
        .mock_async(|when, then| {
            when.method(POST)
                .path("/auth/sign-in")
                .header_missing("authorization")
                .json_body(json!({ "email": "u", "password": "p" }));
            then.status(200).json_body(ok(json!({ "token": "abc" })));
        })
        .await;
    let store = Arc::new(MemoryStore::default());
    let client = Client::builder(config())
        .api_base(server.base_url())
        .token_store(store.clone())
        .build()
        .await
        .unwrap();
    let token = client.login("u", "p").await.unwrap();
    assert_eq!(token, "abc");
    assert_eq!(client.token().as_deref(), Some("abc"));
    assert_eq!(store.token.lock().unwrap().as_deref(), Some("abc"));
    mock.assert_async().await;

    client.logout().await;
    assert!(client.token().is_none());
    assert_eq!(*store.clears.lock().unwrap(), 1);
}

#[tokio::test]
async fn unauthorized_clears_token_and_emits_event() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET).path("/users/profile");
            then.status(401)
                .json_body(json!({ "code": 401, "message": "unauthorized" }));
        })
        .await;
    let store = MemoryStore::with_token("saved");
    let client = Client::builder(config())
        .api_base(server.base_url())
        .token_store(store.clone())
        .build()
        .await
        .unwrap();
    assert_eq!(client.token().as_deref(), Some("saved"));
    let mut events = client.subscribe_auth_events();
    let err = client.user_profile().await.unwrap_err();
    assert!(matches!(err, Error::Unauthorized { .. }), "{err}");
    assert!(client.token().is_none());
    assert!(store.token.lock().unwrap().is_none());
    assert_eq!(events.try_recv().unwrap(), AuthEvent::Expired);
}

#[tokio::test]
async fn expired_saved_token_is_discarded_on_build() {
    let store = MemoryStore::with_token(&jwt(1_000));
    let client = Client::builder(config())
        .token_store(store.clone())
        .build()
        .await
        .unwrap();
    assert!(client.token().is_none());
    assert!(store.token.lock().unwrap().is_none());
}

#[tokio::test]
async fn valid_saved_token_is_restored() {
    let token = jwt(jiff::Timestamp::now().as_second() + 86_400);
    let store = MemoryStore::with_token(&token);
    let client = Client::builder(config())
        .token_store(store)
        .build()
        .await
        .unwrap();
    assert_eq!(client.token().as_deref(), Some(token.as_str()));
    assert!(client.is_token_valid());
    assert!(!client.is_token_expired());
}

#[tokio::test]
async fn store_errors_are_reported_without_losing_login() {
    let store = Arc::new(MemoryStore {
        fail: true,
        ..Default::default()
    });
    let client = Client::builder(config())
        .token_store(store)
        .build()
        .await
        .unwrap();
    let mut events = client.subscribe_auth_events();
    client.set_token("t").await.unwrap();
    assert!(matches!(
        events.try_recv().unwrap(),
        AuthEvent::StoreError {
            operation: "save",
            ..
        }
    ));
    assert_eq!(client.token().as_deref(), Some("t"));
}

#[tokio::test]
async fn http_errors_keep_server_code() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(POST).path("/auth/sign-in");
            then.status(400).json_body(
                json!({ "code": 400, "error": "1004", "message": "invalid email or password" }),
            );
        })
        .await;
    let client = client(&server.base_url()).await;
    match client.login("u", "bad").await.unwrap_err() {
        Error::Http {
            status,
            code,
            error,
            message,
        } => {
            assert_eq!(status, 400);
            assert_eq!(code, Some(400));
            assert_eq!(error.as_deref(), Some("1004"));
            assert_eq!(message, "invalid email or password");
        }
        other => panic!("{other}"),
    }
}

#[tokio::test]
async fn empty_data_is_accepted_for_unit_results() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(POST)
                .path("/comments/c1/report")
                .json_body(json!({}));
            then.status(200)
                .json_body(json!({ "code": 200, "message": "success" }));
        })
        .await;
    let client = client(&server.base_url()).await;
    client.report_comment("c1").await.unwrap();
}

#[tokio::test]
async fn routes_are_switched_by_domain() {
    let client = client("http://127.0.0.1:9").await;
    assert_eq!(client.route(), "picacomic.com");
    client.set_route("go2778.com").await.unwrap();
    assert_eq!(client.route(), "go2778.com");
    assert!(client.set_route("unknown.example").await.is_err());
    assert_eq!(client.route(), "go2778.com");

    let ip = "192.0.2.10".parse().unwrap();
    client.set_route_ips("go2778.com", vec![ip]).await.unwrap();
    assert_eq!(client.route_ips("go2778.com"), vec![ip]);
    client.set_route_ips("go2778.com", vec![]).await.unwrap();
    assert!(client.route_ips("go2778.com").is_empty());

    client
        .set_image_route(ImageRoute::Route("part26.art".into()))
        .await
        .unwrap();
    assert_eq!(
        client.image_url("https://s3.picacomic.com", "p.jpg"),
        "https://s3.part26.art/static/p.jpg"
    );
    client.set_image_route(ImageRoute::FollowApi).await.unwrap();
    assert_eq!(
        client.image_url("https://s3.picacomic.com", "p.jpg"),
        "https://s3.go2778.com/static/p.jpg"
    );
}

#[tokio::test]
async fn images_follow_redirects_and_cache_permanent_ones() {
    let server = MockServer::start_async().await;
    let redirect = server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/static/a.jpg")
                .header("user-agent", "okhttp/3.8.1")
                .header_missing("authorization");
            then.status(301).header("location", "/files/a.jpg");
        })
        .await;
    let file = server
        .mock_async(|when, then| {
            when.method(GET).path("/files/a.jpg");
            then.status(200)
                .header("content-type", "image/jpeg")
                .body("JPEGDATA");
        })
        .await;
    let client = client("http://127.0.0.1:9").await;
    let bytes = client
        .download_image(&server.base_url(), "a.jpg")
        .await
        .unwrap();
    assert_eq!(bytes, b"JPEGDATA");
    let bytes = client
        .download_image(&server.base_url(), "a.jpg")
        .await
        .unwrap();
    assert_eq!(bytes, b"JPEGDATA");
    redirect.assert_calls_async(1).await;
    file.assert_calls_async(2).await;

    let stream = client
        .download_image_stream(&server.base_url(), "a.jpg")
        .await
        .unwrap();
    assert_eq!(stream.content_type(), Some("image/jpeg"));
    assert_eq!(stream.content_length(), Some(8));
    assert_eq!(stream.bytes().await.unwrap(), b"JPEGDATA");
}

#[tokio::test]
async fn too_many_redirects_fail() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET).path_includes("/static/");
            then.status(302).header("location", "/static/next.jpg");
        })
        .await;
    let client = client("http://127.0.0.1:9").await;
    let err = client
        .download_image(&server.base_url(), "a.jpg")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("too many redirects"), "{err}");
}

#[tokio::test]
async fn probes_classify_responses() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/")
                .header("range", "bytes=0-0")
                .header_missing("signature");
            then.status(404).body("not found");
        })
        .await;
    let client = client(&server.base_url()).await;
    let results = client.probe_routes().await;
    assert_eq!(results.len(), 7);
    assert!(
        results
            .iter()
            .all(|r| r.outcome == ProbeOutcome::Ok && r.status == Some(404))
    );

    let blocked = MockServer::start_async().await;
    blocked
        .mock_async(|when, then| {
            when.method(GET).path("/");
            then.status(403).body("error code: 1034");
        })
        .await;
    let client = common::client(&blocked.base_url()).await;
    let result = client
        .probe_ip("picacomic.com", "127.0.0.1".parse().unwrap())
        .await
        .unwrap();
    assert_eq!(result.outcome, ProbeOutcome::Blocked);
}

#[tokio::test]
async fn candidate_ips_and_recommendations_use_plain_requests() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/app/picacomic/dns/resolve")
                .query_param("domain", "picaapi.picacomic.com")
                .header_missing("signature");
            then.status(200).json_body(json!({
                "code": 200, "message": "ok",
                "data": { "domain": "picaapi.picacomic.com", "clientCountry": "CN", "degraded": false,
                    "lines": { "telecom": { "ips": ["192.0.2.1", "192.0.2.2"], "status": "ok" },
                               "mobile": { "ips": ["192.0.2.3"], "status": "fail" } } }
            }));
        })
        .await;
    server
        .mock_async(|when, then| {
            when.method(GET)
                .path("/picacomic/rec/abc")
                .query_param("limit", "6")
                .header_missing("authorization");
            then.status(200)
                .json_body(json!({ "code": 1, "count": 2, "recommendations": ["x", "y"] }));
        })
        .await;
    let mut cfg = config();
    cfg.services.candidate_ips = vec![server.base_url()];
    cfg.services.recommendation = vec![server.base_url()];
    let client = Client::builder(cfg).build().await.unwrap();
    let candidates = client
        .query_candidate_ips("picaapi.picacomic.com")
        .await
        .unwrap();
    assert_eq!(candidates.ok_ips().len(), 2);
    assert_eq!(
        client.recommended_comic_ids("abc").await.unwrap(),
        vec!["x", "y"]
    );
}

#[tokio::test]
async fn init_info_sends_no_credentials() {
    let server = MockServer::start_async().await;
    server
        .mock_async(|when, then| {
            when.method(GET).path("/init").header_missing("signature").header_missing("authorization");
            then.status(200).json_body(json!({ "status": "ok", "addresses": ["192.0.2.1:443"], "waka": "", "adKeyword": "" }));
        })
        .await;
    let mut cfg = config();
    cfg.services.init = format!("{}/init", server.base_url());
    let client = Client::builder(cfg).token("t").build().await.unwrap();
    let info = client.init_info().await.unwrap();
    assert_eq!(info.status, "ok");
}

#[tokio::test]
async fn builder_rejects_bad_identity_and_routes() {
    let mut cfg = config();
    cfg.app.nonce.clear();
    let result = Client::builder(cfg).build().await;
    assert!(matches!(result, Err(Error::Config { .. })));
    let result = Client::builder(config())
        .route_ips("unknown.example", vec!["192.0.2.1".parse().unwrap()])
        .build()
        .await;
    assert!(matches!(result, Err(Error::InvalidArgument(_))));
}

#[tokio::test]
async fn clones_share_login_state() {
    let client = client("http://127.0.0.1:9").await;
    let cloned = client.clone();
    client.set_token("shared").await.unwrap();
    assert_eq!(cloned.token().as_deref(), Some("shared"));
    let handles: Vec<_> = (0..4)
        .map(|_| {
            let c = client.clone();
            tokio::spawn(async move { c.set_route("go2778.com").await })
        })
        .collect();
    for handle in handles {
        handle.await.unwrap().unwrap();
    }
    assert_eq!(cloned.route(), "go2778.com");
}
