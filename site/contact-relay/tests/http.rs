//! The service over HTTP, with mails written to files.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, StatusCode};
use base64::Engine;
use http_body_util::BodyExt;
use serde_json::Value;
use sha2::Sha256;
use tower::ServiceExt;

use contact_relay::config::Settings;
use contact_relay::mail::Mailer;
use contact_relay::server::{AppState, router};

const ORIGIN: &str = "https://strax-edit.dev";

/// A service whose mails land in a fresh folder, reached from `peer`.
fn service(name: &str, limits: &str, peer: &str) -> (Router, PathBuf) {
    let directory =
        std::env::temp_dir().join(format!("contact-relay-test-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).unwrap();
    let text = format!(
        r#"
        listen = "127.0.0.1:0"
        trust_forwarded_for = true

        [altcha]
        cost = 10
        counter_min = 5
        counter_max = 30

        [limits]
        {limits}

        [mail]
        from = "Kontaktformular <kontakt@example.org>"

        [mail.file]
        directory = "{}"

        [[site]]
        name = "strax-edit.dev"
        origins = ["{ORIGIN}"]
        to = "Tim <tim@example.org>"
        subject_prefix = "[Strax]"
        "#,
        directory.display()
    );
    let settings = Settings::parse(&text).unwrap();
    let mailer = Mailer::new(&settings.transport, None).unwrap();
    let state = Arc::new(AppState::new(&settings, mailer).unwrap());
    let peer: SocketAddr = peer.parse().unwrap();
    (router(state).layer(MockConnectInfo(peer)), directory)
}

async fn send(
    service: &Router,
    request: Request<Body>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let response = service.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, json)
}

fn get_challenge() -> Request<Body> {
    Request::get("/challenge")
        .header("origin", ORIGIN)
        .body(Body::empty())
        .unwrap()
}

fn post_message(body: &Value, forwarded_for: Option<&str>) -> Request<Body> {
    let mut request = Request::post("/message")
        .header("origin", ORIGIN)
        .header("content-type", "application/json");
    if let Some(address) = forwarded_for {
        request = request.header("x-forwarded-for", address);
    }
    request.body(Body::from(body.to_string())).unwrap()
}

/// Solves a challenge like the widget: counters from zero until the derived
/// key starts with the prefix.
fn solve(challenge: &Value) -> String {
    let parameters = &challenge["parameters"];
    let bytes = |key: &str| unhex(parameters[key].as_str().unwrap());
    let (nonce, salt) = (bytes("nonce"), bytes("salt"));
    let cost = parameters["cost"].as_u64().unwrap() as u32;
    let prefix = parameters["keyPrefix"].as_str().unwrap();
    for counter in 0u32.. {
        let mut password = nonce.clone();
        password.extend_from_slice(&counter.to_be_bytes());
        let mut key = [0u8; 32];
        pbkdf2::pbkdf2_hmac::<Sha256>(&password, &salt, cost, &mut key);
        let key: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        if key.starts_with(prefix) {
            let payload = serde_json::json!({
                "challenge": challenge,
                "solution": { "counter": counter, "derivedKey": key },
            });
            return base64::engine::general_purpose::STANDARD.encode(payload.to_string());
        }
    }
    unreachable!("the counter range is finite")
}

fn unhex(text: &str) -> Vec<u8> {
    (0..text.len())
        .step_by(2)
        .map(|index| u8::from_str_radix(&text[index..index + 2], 16).unwrap())
        .collect()
}

async fn solved_form(service: &Router, email: &str) -> Value {
    let (status, _, challenge) = send(service, get_challenge()).await;
    assert_eq!(status, StatusCode::OK);
    serde_json::json!({
        "name": "Ada",
        "email": email,
        "message": "Hallo Tim,\nStrax gefällt mir.",
        "altcha": solve(&challenge),
    })
}

fn mails(directory: &Path) -> Vec<String> {
    std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
}

#[tokio::test]
async fn a_solved_form_arrives_as_a_mail() {
    let (service, directory) = service("arrives", "", "198.51.100.7:4000");
    let form = solved_form(&service, "ada@example.org").await;
    let (status, headers, _) = send(&service, post_message(&form, None)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(headers["access-control-allow-origin"], ORIGIN);
    let mails = mails(&directory);
    assert_eq!(mails.len(), 1);
    assert!(
        mails[0].contains("Reply-To: Ada <ada@example.org>"),
        "{}",
        mails[0]
    );
    assert!(
        mails[0].contains("Strax gef=C3=A4llt mir.") || mails[0].contains("Strax gefällt mir.")
    );
    assert!(
        !mails[0].contains("198.51.100.7"),
        "the address must not be in the mail"
    );
}

#[tokio::test]
async fn one_solution_sends_one_message() {
    let (service, directory) = service("once", "", "198.51.100.7:4000");
    let form = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&form, None)).await;
    let (status, _, body) = send(&service, post_message(&form, None)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "altcha_used");
    assert_eq!(mails(&directory).len(), 1);
}

#[tokio::test]
async fn a_sender_over_the_limit_has_to_wait() {
    let (service, _) = service("limit", "messages_per_hour = 1", "198.51.100.7:4000");
    let form = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&form, None)).await;
    let second = solved_form(&service, "ada@example.org").await;
    let (status, headers, body) = send(&service, post_message(&second, None)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"], "rate_limited");
    let wait: u64 = headers["retry-after"].to_str().unwrap().parse().unwrap();
    assert!((3590..=3600).contains(&wait), "{wait}");
}

#[tokio::test]
async fn the_page_can_read_how_long_to_wait() {
    // Browsers hide Retry-After from scripts on other origins, so the wait
    // is in the body as well.
    let (service, _) = service("wait", "messages_per_hour = 1", "198.51.100.7:4000");
    let form = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&form, None)).await;
    let second = solved_form(&service, "ada@example.org").await;
    let (_, headers, body) = send(&service, post_message(&second, None)).await;
    assert_eq!(
        body["retry_after"].as_u64().map(|wait| wait.to_string()),
        Some(headers["retry-after"].to_str().unwrap().to_owned())
    );
}

#[tokio::test]
async fn behind_the_web_server_each_client_has_its_own_limit() {
    let (service, directory) = service("forwarded", "messages_per_hour = 1", "127.0.0.1:4000");
    let first = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&first, Some("203.0.113.1"))).await;
    let second = solved_form(&service, "bob@example.org").await;
    let (status, _, _) = send(
        &service,
        post_message(&second, Some("192.0.2.1, 203.0.113.2")),
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(mails(&directory).len(), 2);
}

#[tokio::test]
async fn a_forwarded_address_from_outside_is_ignored() {
    let (service, _) = service("spoofed", "messages_per_hour = 1", "198.51.100.7:4000");
    let first = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&first, Some("203.0.113.1"))).await;
    let second = solved_form(&service, "ada@example.org").await;
    let (status, _, _) = send(&service, post_message(&second, Some("203.0.113.2"))).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn all_senders_together_have_a_daily_limit() {
    let (service, directory) = service(
        "total",
        "messages_per_day_all_senders = 1",
        "127.0.0.1:4000",
    );
    let first = solved_form(&service, "ada@example.org").await;
    send(&service, post_message(&first, Some("203.0.113.1"))).await;
    let second = solved_form(&service, "bob@example.org").await;
    let (status, _, body) = send(&service, post_message(&second, Some("203.0.113.2"))).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"], "busy");
    assert_eq!(mails(&directory).len(), 1);
}

#[tokio::test]
async fn a_wrong_address_is_reported_before_anything_is_sent() {
    let (service, directory) = service("address", "", "198.51.100.7:4000");
    let form = solved_form(&service, "not an address").await;
    let (status, _, body) = send(&service, post_message(&form, None)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "invalid_email");
    assert!(mails(&directory).is_empty());
}

#[tokio::test]
async fn a_form_without_work_is_refused() {
    let (service, directory) = service("unsolved", "", "198.51.100.7:4000");
    let form = serde_json::json!({
        "email": "ada@example.org",
        "message": "Hi",
        "altcha": base64::engine::general_purpose::STANDARD.encode("{}"),
    });
    let (status, _, body) = send(&service, post_message(&form, None)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "altcha_invalid");
    assert!(mails(&directory).is_empty());
}

#[tokio::test]
async fn a_page_from_another_origin_gets_no_challenge() {
    let (service, _) = service("origin", "", "198.51.100.7:4000");
    let request = Request::get("/challenge")
        .header("origin", "https://example.com")
        .body(Body::empty())
        .unwrap();
    let (status, headers, body) = send(&service, request).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "unknown_origin");
    assert!(headers.get("access-control-allow-origin").is_none());
}

#[tokio::test]
async fn the_browser_may_post_json_from_the_site() {
    let (service, _) = service("preflight", "", "198.51.100.7:4000");
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/message")
        .header("origin", ORIGIN)
        .header("access-control-request-method", "POST")
        .header("access-control-request-headers", "content-type")
        .body(Body::empty())
        .unwrap();
    let (status, headers, _) = send(&service, request).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(headers["access-control-allow-origin"], ORIGIN);
    assert_eq!(headers["access-control-allow-headers"], "content-type");
}

#[tokio::test]
async fn challenges_are_never_cached() {
    let (service, _) = service("cache", "", "198.51.100.7:4000");
    let (_, headers, _) = send(&service, get_challenge()).await;
    assert_eq!(headers["cache-control"], "no-store");
}

#[tokio::test]
async fn too_many_challenges_are_refused() {
    let (service, _) = service(
        "challenges",
        "challenges_per_minute = 2",
        "198.51.100.7:4000",
    );
    send(&service, get_challenge()).await;
    send(&service, get_challenge()).await;
    let (status, headers, _) = send(&service, get_challenge()).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert!(headers.contains_key("retry-after"));
}
