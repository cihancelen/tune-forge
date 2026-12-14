//! End-to-end API tests. Each test gets its own freshly migrated database, so
//! a reachable Postgres is required: set DATABASE_URL (or use the project's
//! .env) before running `cargo test`.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use api::{create_router, AppState};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::Router;
use common::AppConfig;
use infra::StorageService;
use serde_json::{json, Value};
use sqlx::PgPool;
use tower::ServiceExt;

const WEBHOOK_SECRET: &str = "whsec_test";

fn test_config(stripe_api_base: &str) -> AppConfig {
    AppConfig {
        database_url: String::new(),
        jwt_secret: "test-secret".into(),
        jwt_expiry_hours: 1,
        minio_endpoint: String::new(),
        minio_access_key: String::new(),
        minio_secret_key: String::new(),
        minio_bucket: String::new(),
        stripe_secret_key: "sk_test_123".into(),
        stripe_webhook_secret: WEBHOOK_SECRET.into(),
        stripe_api_base: stripe_api_base.into(),
        stripe_currency: "usd".into(),
        server_host: "127.0.0.1".into(),
        server_port: 0,
        cors_origins: Vec::new(),
    }
}

fn app_with_stripe(pool: PgPool, stripe_api_base: &str) -> Router {
    create_router(AppState::from_parts(
        test_config(stripe_api_base),
        pool,
        StorageService::in_memory(),
    ))
}

fn app(pool: PgPool) -> Router {
    // Nothing listens here; tests that reach Stripe start a mock instead.
    app_with_stripe(pool, "http://127.0.0.1:9")
}

async fn send_raw(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    headers: &[(&str, &str)],
    body: Vec<u8>,
) -> (StatusCode, Vec<u8>) {
    let mut request = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, bytes.to_vec())
}

async fn send(
    app: &Router,
    method: &str,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let (headers, bytes): (&[(&str, &str)], Vec<u8>) = match &body {
        Some(json) => (&[("content-type", "application/json")], serde_json::to_vec(json).unwrap()),
        None => (&[], Vec::new()),
    };
    let (status, bytes) = send_raw(app, method, uri, token, headers, bytes).await;
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

/// Signs up a user and returns `(token, user_id)`.
async fn signup(app: &Router, handle: &str) -> (String, String) {
    let (status, body) = send(
        app,
        "POST",
        "/auth/signup",
        None,
        Some(json!({ "handle": handle, "display_name": "Test User", "password": "password123" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    (
        body["data"]["token"].as_str().unwrap().to_string(),
        body["data"]["user"]["id"].as_str().unwrap().to_string(),
    )
}

async fn create_project(app: &Router, token: &str, is_public: bool) -> String {
    let (status, body) = send(
        app,
        "POST",
        "/projects",
        Some(token),
        Some(json!({
            "title": "Test Song", "bpm": 120, "key": "C",
            "time_signature": "4/4", "is_public": is_public
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["data"]["id"].as_str().unwrap().to_string()
}

/// Adds a drum track with a one-bar clip and returns the track id.
async fn add_track_with_clip(app: &Router, token: &str, project_id: &str) -> String {
    let (status, body) = send(
        app,
        "POST",
        &format!("/projects/{project_id}/tracks"),
        Some(token),
        Some(json!({ "track_type": "Drums", "volume": 0.8, "pan": 0.0, "order_index": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    let track_id = body["data"]["id"].as_str().unwrap().to_string();

    let (status, body) = send(
        app,
        "POST",
        &format!("/tracks/{track_id}/clips"),
        Some(token),
        Some(json!({
            "start_bar": 0, "length_bars": 1,
            "pattern_json": { "steps": [1, 0, 0, 0], "sound": "kick" }
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    track_id
}

#[sqlx::test(migrations = "../../migrations")]
async fn public_routes_need_no_token(pool: PgPool) {
    let app = app(pool);

    for uri in ["/health", "/feed", "/presets"] {
        let (status, body) = send(&app, "GET", uri, None, None).await;
        assert_eq!(status, StatusCode::OK, "{uri}: {body}");
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn protected_routes_reject_missing_or_invalid_tokens(pool: PgPool) {
    let app = app(pool);
    let project = json!({
        "title": "Test Song", "bpm": 120, "key": "C", "time_signature": "4/4", "is_public": true
    });

    for token in [None, Some("not-a-jwt")] {
        let (status, _) = send(&app, "GET", "/me", token, None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);

        let (status, body) = send(&app, "POST", "/projects", token, Some(project.clone())).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert!(body["error"].is_string());
    }
}

#[sqlx::test(migrations = "../../migrations")]
async fn signup_login_and_me(pool: PgPool) {
    let app = app(pool);
    let credentials = json!({ "handle": "alice", "display_name": "Alice", "password": "password123" });

    let (status, body) = send(&app, "POST", "/auth/signup", None, Some(credentials.clone())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(body["data"]["user"]["handle"], "alice");
    assert!(body["data"]["user"].get("pw_hash").is_none(), "password hash must not leak");

    // Same handle again
    let (status, _) = send(&app, "POST", "/auth/signup", None, Some(credentials)).await;
    assert_eq!(status, StatusCode::CONFLICT);

    // Password too short
    let (status, _) = send(
        &app,
        "POST",
        "/auth/signup",
        None,
        Some(json!({ "handle": "bob", "display_name": "Bob", "password": "short" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _) = send(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "handle": "alice", "password": "wrong-password" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, body) = send(
        &app,
        "POST",
        "/auth/login",
        None,
        Some(json!({ "handle": "alice", "password": "password123" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let token = body["data"]["token"].as_str().unwrap();

    let (status, body) = send(&app, "GET", "/me", Some(token), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["handle"], "alice");
}

#[sqlx::test(migrations = "../../migrations")]
async fn private_projects_are_hidden_and_only_owners_can_edit(pool: PgPool) {
    let app = app(pool);
    let (owner, _) = signup(&app, "owner").await;
    let (other, _) = signup(&app, "other").await;
    let track = json!({ "track_type": "Bass", "volume": 1.0, "pan": 0.0, "order_index": 0 });

    let private_id = create_project(&app, &owner, false).await;
    let uri = format!("/projects/{private_id}");
    assert_eq!(send(&app, "GET", &uri, Some(&owner), None).await.0, StatusCode::OK);
    assert_eq!(send(&app, "GET", &uri, Some(&other), None).await.0, StatusCode::NOT_FOUND);
    assert_eq!(send(&app, "GET", &uri, None, None).await.0, StatusCode::NOT_FOUND);

    let public_id = create_project(&app, &owner, true).await;
    let tracks_uri = format!("/projects/{public_id}/tracks");
    let (status, _) = send(&app, "POST", &tracks_uri, Some(&other), Some(track.clone())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let track_id = add_track_with_clip(&app, &owner, &public_id).await;
    let (status, _) = send(
        &app,
        "POST",
        &format!("/tracks/{track_id}/clips"),
        Some(&other),
        Some(json!({ "start_bar": 0, "length_bars": 1, "pattern_json": {} })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Invalid input is a 400 with a message
    let (status, body) = send(
        &app,
        "POST",
        &tracks_uri,
        Some(&owner),
        Some(json!({ "track_type": "Kazoo", "volume": 1.0, "pan": 0.0, "order_index": 0 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().contains("Track type"));

    // Only public projects reach the feed
    let (_, feed) = send(&app, "GET", "/feed", None, None).await;
    assert_eq!(feed["data"]["total"], 1);
    assert_eq!(feed["data"]["data"][0]["id"], public_id.as_str());
}

#[sqlx::test(migrations = "../../migrations")]
async fn likes_comments_and_fork(pool: PgPool) {
    let app = app(pool);
    let (owner, _) = signup(&app, "owner").await;
    let (fan, fan_id) = signup(&app, "fan").await;
    let project_id = create_project(&app, &owner, true).await;
    add_track_with_clip(&app, &owner, &project_id).await;

    // Liking is idempotent and is reflected on the project
    let like_uri = format!("/projects/{project_id}/like");
    for _ in 0..2 {
        let (status, body) = send(&app, "POST", &like_uri, Some(&fan), None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["like_count"], 1);
    }
    let (_, project) = send(&app, "GET", &format!("/projects/{project_id}"), None, None).await;
    assert_eq!(project["data"]["like_count"], 1);
    assert_eq!(project["data"]["tracks"][0]["clips"].as_array().unwrap().len(), 1);

    let (status, body) = send(&app, "DELETE", &like_uri, Some(&fan), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["like_count"], 0);

    // Comments are stored and listed
    let comments_uri = format!("/projects/{project_id}/comments");
    let (status, _) =
        send(&app, "POST", &comments_uri, Some(&fan), Some(json!({ "body": "   " }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    for text in ["first", "second", "third"] {
        let (status, body) =
            send(&app, "POST", &comments_uri, Some(&fan), Some(json!({ "body": text }))).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body["data"]["user_id"], fan_id.as_str());
    }
    let (status, page) = send(&app, "GET", &format!("{comments_uri}?per_page=2&page=2"), None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["data"]["total"], 3);
    assert_eq!(page["data"]["total_pages"], 2);
    assert_eq!(page["data"]["data"].as_array().unwrap().len(), 1);
    assert_eq!(page["data"]["data"][0]["body"], "third");

    // A fork copies tracks and clips and points back at its parent
    let (status, fork) =
        send(&app, "POST", &format!("/projects/{project_id}/fork"), Some(&fan), None).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(fork["data"]["owner_id"], fan_id.as_str());
    assert_eq!(fork["data"]["parent_project_id"], project_id.as_str());
    let fork_id = fork["data"]["id"].as_str().unwrap();
    assert_ne!(fork_id, project_id);

    let (_, detail) = send(&app, "GET", &format!("/projects/{fork_id}"), None, None).await;
    let tracks = detail["data"]["tracks"].as_array().unwrap();
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0]["track_type"], "Drums");
    assert_eq!(tracks[0]["clips"][0]["pattern_json"]["sound"], "kick");

    // The fan owns the fork and can extend it
    add_track_with_clip(&app, &fan, fork_id).await;
}

async fn wait_for_render(app: &Router, job_id: &str) -> Value {
    for _ in 0..100 {
        let (status, body) = send(app, "GET", &format!("/render-jobs/{job_id}"), None, None).await;
        assert_eq!(status, StatusCode::OK);
        let state = body["data"]["status"].as_str().unwrap();
        if state == "Completed" || state == "Failed" {
            return body["data"].clone();
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("render job {job_id} did not finish");
}

#[sqlx::test(migrations = "../../migrations")]
async fn render_produces_downloadable_wav(pool: PgPool) {
    let app = app(pool);
    let (owner, _) = signup(&app, "owner").await;
    let project_id = create_project(&app, &owner, true).await;
    add_track_with_clip(&app, &owner, &project_id).await;

    let (status, body) =
        send(&app, "POST", &format!("/projects/{project_id}/render"), Some(&owner), None).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    let job_id = body["data"]["id"].as_str().unwrap();
    let audio_uri = format!("/render-jobs/{job_id}/audio");

    let job = wait_for_render(&app, job_id).await;
    assert_eq!(job["status"], "Completed", "{job}");
    assert_eq!(job["asset_url"], audio_uri.as_str());

    let (status, wav) = send_raw(&app, "GET", &audio_uri, None, &[], Vec::new()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(&wav[..4], b"RIFF");
    // One bar at 120 bpm (2 s) plus the tail, 16-bit stereo at 44.1 kHz
    assert!(wav.len() > 44 + 2 * 44_100 * 4);
}

#[sqlx::test(migrations = "../../migrations")]
async fn rendering_an_empty_project_fails_with_a_reason(pool: PgPool) {
    let app = app(pool);
    let (owner, _) = signup(&app, "owner").await;
    let project_id = create_project(&app, &owner, true).await;

    let (status, body) =
        send(&app, "POST", &format!("/projects/{project_id}/render"), Some(&owner), None).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let job_id = body["data"]["id"].as_str().unwrap();

    let job = wait_for_render(&app, job_id).await;
    assert_eq!(job["status"], "Failed");
    assert!(job["error_message"].as_str().unwrap().contains("no audible clips"));

    let (status, _) = send(&app, "GET", &format!("/render-jobs/{job_id}/audio"), None, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

/// Starts a stand-in for the Stripe API and returns its base URL together
/// with the form bodies it received.
async fn mock_stripe() -> (String, Arc<Mutex<Vec<String>>>) {
    let received = Arc::new(Mutex::new(Vec::new()));
    let log = received.clone();
    let router = Router::new().route(
        "/v1/payment_intents",
        axum::routing::post(move |body: String| {
            let log = log.clone();
            async move {
                log.lock().unwrap().push(body);
                axum::Json(json!({ "id": "pi_test_123", "client_secret": "pi_test_123_secret_abc" }))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (base, received)
}

async fn create_preset(app: &Router, token: &str, price_cents: u32) -> String {
    let (status, body) = send(
        app,
        "POST",
        "/presets",
        Some(token),
        Some(json!({
            "name": "Kick Pattern", "category": "Drums",
            "data_json": { "pattern": [1, 0, 1, 0] }, "price_cents": price_cents
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    body["data"]["id"].as_str().unwrap().to_string()
}

async fn send_webhook(app: &Router, payload: &Value, signature: &str) -> StatusCode {
    let body = serde_json::to_vec(payload).unwrap();
    send_raw(app, "POST", "/webhooks/stripe", None, &[("stripe-signature", signature)], body)
        .await
        .0
}

#[sqlx::test(migrations = "../../migrations")]
async fn preset_purchase_flow(pool: PgPool) {
    let (stripe_base, stripe_requests) = mock_stripe().await;
    let app = app_with_stripe(pool.clone(), &stripe_base);
    let (seller, _) = signup(&app, "seller").await;
    let (buyer, buyer_id) = signup(&app, "buyer").await;

    let paid_id = create_preset(&app, &seller, 999).await;
    let free_id = create_preset(&app, &seller, 0).await;
    let paid_uri = format!("/presets/{paid_id}");
    let checkout_uri = format!("/checkout/preset/{paid_id}");

    // The listing is paginated and hides the contents of paid presets
    let (_, listing) = send(&app, "GET", "/presets?per_page=1", None, None).await;
    assert_eq!(listing["data"]["total"], 2);
    assert_eq!(listing["data"]["total_pages"], 2);
    assert_eq!(listing["data"]["data"].as_array().unwrap().len(), 1);

    let (_, preset) = send(&app, "GET", &paid_uri, Some(&buyer), None).await;
    assert!(preset["data"]["data_json"].is_null());
    let (_, preset) = send(&app, "GET", &format!("/presets/{free_id}"), None, None).await;
    assert_eq!(preset["data"]["data_json"]["pattern"], json!([1, 0, 1, 0]));

    // Checkout guards
    let (status, _) = send(&app, "POST", &checkout_uri, Some(&seller), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "sellers cannot buy their own preset");
    let (status, _) =
        send(&app, "POST", &format!("/checkout/preset/{free_id}"), Some(&buyer), None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "free presets need no checkout");
    let unknown = "/checkout/preset/00000000-0000-0000-0000-000000000000";
    assert_eq!(send(&app, "POST", unknown, Some(&buyer), None).await.0, StatusCode::NOT_FOUND);

    // Checkout charges the price stored in the database
    let (status, checkout) = send(&app, "POST", &checkout_uri, Some(&buyer), None).await;
    assert_eq!(status, StatusCode::OK, "{checkout}");
    assert_eq!(checkout["data"]["payment_intent_id"], "pi_test_123");
    assert_eq!(checkout["data"]["client_secret"], "pi_test_123_secret_abc");
    let request = stripe_requests.lock().unwrap()[0].clone();
    assert!(request.contains("amount=999"), "{request}");
    assert!(request.contains(&buyer_id), "{request}");

    // Creating the intent is not a purchase yet
    let (_, preset) = send(&app, "GET", &paid_uri, Some(&buyer), None).await;
    assert!(preset["data"]["data_json"].is_null());

    let event = json!({
        "type": "payment_intent.succeeded",
        "data": { "object": {
            "id": "pi_test_123", "amount": 999, "amount_received": 999,
            "metadata": { "buyer_id": buyer_id, "preset_id": paid_id }
        }}
    });
    let body = serde_json::to_vec(&event).unwrap();
    let now = time::OffsetDateTime::now_utc().unix_timestamp();

    // Forged and stale signatures are rejected
    let forged = infra::sign_webhook_payload("wrong-secret", now, &body);
    assert_eq!(send_webhook(&app, &event, &forged).await, StatusCode::UNAUTHORIZED);
    let stale = infra::sign_webhook_payload(WEBHOOK_SECRET, now - 3600, &body);
    assert_eq!(send_webhook(&app, &event, &stale).await, StatusCode::UNAUTHORIZED);
    let (_, preset) = send(&app, "GET", &paid_uri, Some(&buyer), None).await;
    assert!(preset["data"]["data_json"].is_null());

    // A valid event records the purchase exactly once, even when redelivered
    let valid = infra::sign_webhook_payload(WEBHOOK_SECRET, now, &body);
    assert_eq!(send_webhook(&app, &event, &valid).await, StatusCode::OK);
    assert_eq!(send_webhook(&app, &event, &valid).await, StatusCode::OK);
    let purchases: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM purchases")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(purchases, 1);

    // The buyer now sees the contents and cannot pay twice
    let (_, preset) = send(&app, "GET", &paid_uri, Some(&buyer), None).await;
    assert_eq!(preset["data"]["data_json"]["pattern"], json!([1, 0, 1, 0]));
    let (status, _) = send(&app, "POST", &checkout_uri, Some(&buyer), None).await;
    assert_eq!(status, StatusCode::CONFLICT);
}
