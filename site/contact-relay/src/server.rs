//! The HTTP interface: `GET /challenge`, `POST /message` and `GET /health`.
//!
//! Only pages from a configured origin may send messages, and only they get
//! CORS headers. Challenges are also handed out without an `Origin` header,
//! because browsers send none when a page fetches one from its own host.
//! Errors come back as JSON `{"error": "<code>"}`, which the form turns into
//! a sentence; refusals by a limit also say which limit and for how long.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::altcha::{Altcha, Rejection, UsedChallenges};
use crate::config::{Settings, Site};
use crate::mail::{self, Mailer};
use crate::message::{InvalidField, Submission};
use crate::rate_limit::{Pseudonymizer, RateLimit, Refusal, Sender};
use axum::Router;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Request, State};
use axum::http::header::{
    ACCESS_CONTROL_ALLOW_HEADERS, ACCESS_CONTROL_ALLOW_METHODS, ACCESS_CONTROL_ALLOW_ORIGIN,
    ACCESS_CONTROL_MAX_AGE, CACHE_CONTROL, ORIGIN, RETRY_AFTER, VARY,
};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Json, Response};
use axum::routing::{get, post};

/// Largest request body accepted; a full form is far below.
const BODY_MAX: usize = 32 * 1024;
/// How often senders that have gone quiet are forgotten.
const FORGET_INTERVAL: Duration = Duration::from_secs(10 * 60);

/// Everything the handlers share.
pub struct AppState {
    altcha: Altcha,
    used_challenges: Mutex<UsedChallenges>,
    challenge_limit: Mutex<RateLimit>,
    total_challenge_limit: Mutex<RateLimit>,
    message_limit: Mutex<RateLimit>,
    total_limit: Mutex<RateLimit>,
    pseudonymizer: Pseudonymizer,
    trust_forwarded_for: bool,
    min_words: usize,
    sites: Vec<Site>,
    mailer: Mailer,
}

impl AppState {
    /// Prepares the state from checked settings and a ready mailer.
    pub fn new(settings: &Settings, mailer: Mailer) -> Result<Self, getrandom::Error> {
        Ok(Self {
            altcha: Altcha::new(settings.difficulty, settings.challenge_lifetime.as_secs())?,
            used_challenges: Mutex::default(),
            challenge_limit: Mutex::new(RateLimit::new(settings.challenge_rules.clone())),
            total_challenge_limit: Mutex::new(RateLimit::new(
                settings.total_challenge_rules.clone(),
            )),
            message_limit: Mutex::new(RateLimit::new(settings.message_rules.clone())),
            total_limit: Mutex::new(RateLimit::new(settings.total_rules.clone())),
            pseudonymizer: Pseudonymizer::new()?,
            trust_forwarded_for: settings.trust_forwarded_for,
            min_words: settings.min_words,
            sites: settings.sites.clone(),
            mailer,
        })
    }

    fn site_for(&self, headers: &HeaderMap) -> Option<&Site> {
        let origin = headers.get(ORIGIN)?.to_str().ok()?;
        self.sites
            .iter()
            .find(|site| site.origins.iter().any(|allowed| allowed == origin))
    }

    /// The pseudonym of the client. Behind the web server on the same
    /// machine, the client is the last address the web server added to
    /// `X-Forwarded-For`; anything before it came from the client.
    fn sender(&self, peer: SocketAddr, headers: &HeaderMap) -> Sender {
        let forwarded = (self.trust_forwarded_for && peer.ip().is_loopback())
            .then(|| last_forwarded_for(headers))
            .flatten();
        self.pseudonymizer.sender(forwarded.unwrap_or(peer.ip()))
    }
}

/// Builds the routes around `state`.
pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/challenge", get(challenge))
        .route("/message", post(message))
        .route("/health", get(|| async { "ok" }))
        .layer(middleware::from_fn_with_state(Arc::clone(&state), cors))
        .layer(DefaultBodyLimit::max(BODY_MAX))
        .with_state(state)
}

/// Forgets quiet senders from time to time, so that the rate limits only
/// keep what their windows need.
pub async fn forget_idle_senders(state: Arc<AppState>) {
    let mut interval = tokio::time::interval(FORGET_INTERVAL);
    loop {
        interval.tick().await;
        let now = Instant::now();
        for limit in [
            &state.challenge_limit,
            &state.total_challenge_limit,
            &state.message_limit,
            &state.total_limit,
        ] {
            lock(limit).forget_idle(now);
        }
    }
}

async fn cors(State(state): State<Arc<AppState>>, request: Request, next: Next) -> Response {
    let origin = request
        .headers()
        .get(ORIGIN)
        .filter(|_| state.site_for(request.headers()).is_some())
        .cloned();
    if request.method() == Method::OPTIONS {
        let Some(origin) = origin else {
            return StatusCode::FORBIDDEN.into_response();
        };
        let mut response = StatusCode::NO_CONTENT.into_response();
        let headers = response.headers_mut();
        headers.insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
        headers.insert(
            ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST"),
        );
        headers.insert(
            ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("content-type"),
        );
        headers.insert(ACCESS_CONTROL_MAX_AGE, HeaderValue::from_static("600"));
        headers.insert(VARY, HeaderValue::from_static("Origin"));
        return response;
    }
    let mut response = next.run(request).await;
    if let Some(origin) = origin {
        response
            .headers_mut()
            .insert(ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    }
    response
        .headers_mut()
        .insert(VARY, HeaderValue::from_static("Origin"));
    response
}

async fn challenge(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    // No Origin: a page asking its own host, or no browser at all. Neither
    // can send a message without a configured Origin.
    if headers.contains_key(ORIGIN) && state.site_for(&headers).is_none() {
        return error(StatusCode::FORBIDDEN, "unknown_origin");
    }
    let sender = state.sender(peer, &headers);
    let now = Instant::now();
    if let Err(refusal) = lock(&state.challenge_limit).try_acquire(sender, now) {
        return too_many(StatusCode::TOO_MANY_REQUESTS, "rate_limited", refusal);
    }
    if let Err(refusal) = lock(&state.total_challenge_limit).try_acquire(Sender::EVERYONE, now) {
        return too_many(StatusCode::SERVICE_UNAVAILABLE, "busy", refusal);
    }
    match state.altcha.challenge(unix_now()) {
        Ok(challenge) => (
            [(CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            Json(challenge),
        )
            .into_response(),
        Err(cause) => {
            eprintln!("{cause}");
            error(StatusCode::INTERNAL_SERVER_ERROR, "internal")
        }
    }
}

async fn message(
    State(state): State<Arc<AppState>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let Some(site) = state.site_for(&headers) else {
        return error(StatusCode::FORBIDDEN, "unknown_origin");
    };
    // Only messages that pass every check count against the sender, so a
    // typo does not use up one of their messages.
    let sender = state.sender(peer, &headers);
    if let Err(refusal) = lock(&state.message_limit).check(sender, Instant::now()) {
        return too_many(StatusCode::TOO_MANY_REQUESTS, "rate_limited", refusal);
    }
    let Ok(submission) = serde_json::from_slice::<Submission>(&body) else {
        return error(StatusCode::BAD_REQUEST, "invalid_request");
    };
    let contact = match submission.validate(state.min_words) {
        Ok(contact) => contact,
        // The page says how many words are needed.
        Err(InvalidField::TooFewWords) => {
            let body = serde_json::json!({
                "error": InvalidField::TooFewWords.code(),
                "min_words": state.min_words,
            });
            return (StatusCode::BAD_REQUEST, Json(body)).into_response();
        }
        Err(field) => return error(StatusCode::BAD_REQUEST, field.code()),
    };
    let accepted = match state.altcha.verify(&submission.altcha) {
        Ok(accepted) => accepted,
        Err(Rejection::Expired) => return error(StatusCode::FORBIDDEN, "altcha_expired"),
        Err(_) => return error(StatusCode::FORBIDDEN, "altcha_invalid"),
    };
    if !lock(&state.used_challenges).first_use(&accepted, unix_now()) {
        return error(StatusCode::FORBIDDEN, "altcha_used");
    }
    let now = Instant::now();
    if let Err(refusal) = lock(&state.total_limit).check(Sender::EVERYONE, now) {
        eprintln!("daily limit for all senders reached");
        return too_many(StatusCode::SERVICE_UNAVAILABLE, "busy", refusal);
    }
    if let Err(refusal) = lock(&state.message_limit).try_acquire(sender, now) {
        return too_many(StatusCode::TOO_MANY_REQUESTS, "rate_limited", refusal);
    }
    if let Err(refusal) = lock(&state.total_limit).try_acquire(Sender::EVERYONE, now) {
        return too_many(StatusCode::SERVICE_UNAVAILABLE, "busy", refusal);
    }
    let sent = match mail::compose(site, &contact) {
        Ok(mail) => state.mailer.send(mail).await,
        Err(cause) => Err(cause),
    };
    match sent {
        Ok(()) => {
            eprintln!("forwarded a message for {}", site.name);
            StatusCode::NO_CONTENT.into_response()
        }
        Err(cause) => {
            eprintln!("could not forward a message for {}: {cause}", site.name);
            error(StatusCode::BAD_GATEWAY, "mail_failed")
        }
    }
}

fn last_forwarded_for(headers: &HeaderMap) -> Option<IpAddr> {
    let values = headers.get_all("x-forwarded-for");
    let last = values.iter().next_back()?.to_str().ok()?;
    last.rsplit(',').next()?.trim().parse().ok()
}

fn error(status: StatusCode, code: &str) -> Response {
    (status, Json(serde_json::json!({ "error": code }))).into_response()
}

/// A refusal by a limit. The wait goes into `Retry-After` and into the body,
/// because browsers hide that header from scripts of other origins; the body
/// also names the limit (`limit` events per `window` seconds), so that the
/// page can say why.
fn too_many(status: StatusCode, code: &str, refusal: Refusal) -> Response {
    let seconds = round_up_seconds(refusal.wait);
    let body = serde_json::json!({
        "error": code,
        "retry_after": seconds,
        "limit": refusal.rule.limit,
        "window": round_up_seconds(refusal.rule.window),
    });
    let mut response = (status, Json(body)).into_response();
    response
        .headers_mut()
        .insert(RETRY_AFTER, HeaderValue::from(seconds));
    response
}

fn round_up_seconds(duration: Duration) -> u64 {
    duration.as_secs() + u64::from(duration.subsec_nanos() > 0)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A panic while holding the lock leaves plain counters behind, which
    // are still usable.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}
