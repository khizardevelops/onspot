// SPDX-License-Identifier: AGPL-3.0-or-later

//! Google Drive sign-in for the desktop app: the core's `oauth.*` calls.
//!
//! Google's installed-app flow, as the Svelte desktop build runs it
//! (`adapters/sync/google/oauth.ts` with the Tauri loopback listener): the
//! browser opens Google's consent page, Google redirects to a one-shot
//! listener on `127.0.0.1`, and the code is exchanged with a PKCE verifier.
//! Only the app-private Drive folder is requested.
//!
//! The refresh token and the account's label live in the credential store;
//! access tokens stay in memory. The window opens the browser (only a frame
//! can reach the system), so [`GoogleAuth::connect`] takes a page opener.

use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use futures::executor::block_on;
use onspot_ports::{CancelToken, CoreError, HttpClient, HttpRequest};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use super::keys::{KeySlot, KeyStore};

const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://www.googleapis.com/oauth2/v3/userinfo";

/// The app-private folder (never in the learner's Drive listing), and who signed in.
const SCOPES: &str = "openid email https://www.googleapis.com/auth/drive.appdata";

/// Where the refresh token and the account's label are kept.
const REFRESH_TOKEN_SLOT: &str = "google-drive";
const ACCOUNT_LABEL_SLOT: &str = "google-drive-account";

/// Shown when Google does not say who signed in.
const DEFAULT_LABEL: &str = "Google Drive";

/// Sign-in needs a person; five minutes is generous without hanging forever.
const SIGN_IN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// How long one browser connection may stay silent before it is dropped.
const REQUEST_READ_TIMEOUT: Duration = Duration::from_secs(30);
/// How often the listener looks for the browser's connection.
const ACCEPT_POLL: Duration = Duration::from_millis(100);
/// The most of a redirect request read before giving up on it.
const MAX_REQUEST_BYTES: usize = 8 * 1024;
/// Token and account calls give up after this long.
const HTTP_TIMEOUT_MS: u64 = 30_000;
/// Refresh a minute early, so an upload never starts with a dying token.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);

/// The codes the core and the copy table know.
const NOT_CONFIGURED: &str = "sync.google_not_configured";
const SIGN_IN_FAILED: &str = "sync.google_sign_in_failed";
const RECONNECT_REQUIRED: &str = "sync.reconnect_required";

const SUCCESS_PAGE: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>onspot</title></head><body style=\"font-family: system-ui, sans-serif; max-width: 32rem; \
margin: 4rem auto; line-height: 1.5\"><h1>Google Drive connected</h1>\
<p>You can close this window and return to onspot.</p></body></html>";

const ERROR_PAGE: &str = "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<title>onspot</title></head><body style=\"font-family: system-ui, sans-serif; max-width: 32rem; \
margin: 4rem auto; line-height: 1.5\"><h1>Google Drive was not connected</h1>\
<p>Return to onspot and try again.</p></body></html>";

/// An access token and when it stops working.
struct AccessToken {
    value: String,
    expires_at: Instant,
}

/// Google sign-in for one app process.
pub struct GoogleAuth {
    /// The OAuth client this build signs in with; `None` when the build has none.
    client_id: Option<&'static str>,
    cached: Mutex<Option<AccessToken>>,
}

/// What the network and the credential store are, for one call.
pub struct GoogleContext<'a> {
    pub keys: &'a KeyStore,
    pub http: &'a dyn HttpClient,
}

impl GoogleAuth {
    pub fn new(client_id: Option<&'static str>) -> Self {
        Self {
            client_id,
            cached: Mutex::new(None),
        }
    }

    fn client_id(&self) -> Result<&'static str, CoreError> {
        self.client_id.ok_or_else(|| {
            CoreError::new(
                NOT_CONFIGURED,
                "this build has no Google client id (ONSPOT_GOOGLE_CLIENT_ID_DESKTOP)",
            )
        })
    }

    /// `oauth.connect`: signs in through the browser and keeps the refresh
    /// token. Returns the account's label (its email when Google gives it).
    pub fn connect(
        &self,
        context: &GoogleContext<'_>,
        open_page: &dyn Fn(String),
    ) -> Result<Value, CoreError> {
        let client_id = self.client_id()?;
        let verifier = random_token(64)?;
        let state = random_token(32)?;

        let listener = TcpListener::bind("127.0.0.1:0")
            .map_err(|error| sign_in_failed(format!("no loopback listener: {error}")))?;
        let port = listener
            .local_addr()
            .map_err(|error| sign_in_failed(format!("no loopback address: {error}")))?
            .port();
        let redirect_uri = format!("http://127.0.0.1:{port}");

        open_page(authorization_url(
            client_id,
            &redirect_uri,
            &challenge_for(&verifier),
            &state,
        ));
        let code = wait_for_code(&listener, &state, SIGN_IN_TIMEOUT)?;

        let form = form(&[
            ("code", &code),
            ("client_id", client_id),
            ("redirect_uri", &redirect_uri),
            ("grant_type", "authorization_code"),
            ("code_verifier", &verifier),
        ]);
        let tokens = token_call(context.http, form, SIGN_IN_FAILED)?;
        let access = self.keep(context.keys, tokens)?;

        let label = account_label(context.http, &access);
        write_slot(context.keys, ACCOUNT_LABEL_SLOT, &label)?;
        Ok(json!({ "label": label }))
    }

    /// `oauth.access_token`: a token for Drive, refreshed when it is about to
    /// expire or `force_refresh` asks (after a 401).
    pub fn access_token(
        &self,
        context: &GoogleContext<'_>,
        force_refresh: bool,
    ) -> Result<Value, CoreError> {
        if !force_refresh && let Some(token) = self.fresh_token() {
            return Ok(json!({ "accessToken": token }));
        }

        let client_id = self.client_id()?;
        let refresh_token = read_slot(context.keys, REFRESH_TOKEN_SLOT)?
            .ok_or_else(|| CoreError::new(RECONNECT_REQUIRED, "Connect Google Drive first."))?;
        let form = form(&[
            ("client_id", client_id),
            ("refresh_token", &refresh_token),
            ("grant_type", "refresh_token"),
        ]);
        let tokens = match token_call(context.http, form, RECONNECT_REQUIRED) {
            Ok(tokens) => tokens,
            Err(error) => {
                if error.message.contains("HTTP 400") {
                    // Revoked or expired for good: this device must sign in again.
                    write_slot(context.keys, REFRESH_TOKEN_SLOT, "")?;
                }
                return Err(error);
            }
        };
        let access = self.keep(context.keys, tokens)?;
        Ok(json!({ "accessToken": access }))
    }

    /// `oauth.account`: the signed-in account's label, or null when this
    /// device must connect.
    pub fn account(&self, context: &GoogleContext<'_>) -> Result<Value, CoreError> {
        let label = match read_slot(context.keys, REFRESH_TOKEN_SLOT)? {
            Some(_) => Some(
                read_slot(context.keys, ACCOUNT_LABEL_SLOT)?
                    .unwrap_or_else(|| String::from(DEFAULT_LABEL)),
            ),
            None => None,
        };
        Ok(json!({ "label": label }))
    }

    /// `oauth.disconnect`: forgets this device's sign-in. The Drive file stays.
    pub fn disconnect(&self, context: &GoogleContext<'_>) -> Result<Value, CoreError> {
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) = None;
        write_slot(context.keys, REFRESH_TOKEN_SLOT, "")?;
        write_slot(context.keys, ACCOUNT_LABEL_SLOT, "")?;
        Ok(json!({}))
    }

    fn fresh_token(&self) -> Option<String> {
        let cached = self.cached.lock().unwrap_or_else(PoisonError::into_inner);
        cached
            .as_ref()
            .filter(|token| token.expires_at > Instant::now() + EXPIRY_MARGIN)
            .map(|token| token.value.clone())
    }

    /// Caches the access token and stores a new refresh token; returns the access token.
    fn keep(&self, keys: &KeyStore, tokens: TokenResponse) -> Result<String, CoreError> {
        let access = tokens
            .access_token
            .filter(|token| !token.is_empty())
            .ok_or_else(|| sign_in_failed("Google did not return an access token"))?;
        let lifetime = Duration::from_secs(tokens.expires_in.unwrap_or(3600));
        *self.cached.lock().unwrap_or_else(PoisonError::into_inner) = Some(AccessToken {
            value: access.clone(),
            expires_at: Instant::now() + lifetime,
        });
        if let Some(refresh) = tokens.refresh_token.filter(|token| !token.is_empty()) {
            write_slot(keys, REFRESH_TOKEN_SLOT, &refresh)?;
        }
        Ok(access)
    }
}

/// Google's consent page for this sign-in.
fn authorization_url(client_id: &str, redirect_uri: &str, challenge: &str, state: &str) -> String {
    let query = form(&[
        ("client_id", client_id),
        ("redirect_uri", redirect_uri),
        ("response_type", "code"),
        ("scope", SCOPES),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
        ("access_type", "offline"),
        ("prompt", "consent"),
        ("state", state),
    ]);
    format!("{AUTH_URL}?{query}")
}

/// The PKCE challenge for `verifier` (S256).
fn challenge_for(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// `bytes` random bytes, URL-safe.
fn random_token(bytes: usize) -> Result<String, CoreError> {
    let mut buffer = vec![0_u8; bytes];
    getrandom::fill(&mut buffer)
        .map_err(|error| sign_in_failed(format!("no randomness: {error}")))?;
    Ok(URL_SAFE_NO_PAD.encode(buffer))
}

fn form(pairs: &[(&str, &str)]) -> String {
    let mut serializer = form_urlencoded::Serializer::new(String::new());
    for (name, value) in pairs {
        serializer.append_pair(name, value);
    }
    serializer.finish()
}

/// What Google's redirect carried.
#[derive(Debug, Default, PartialEq, Eq)]
struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

impl Callback {
    /// Reads a request line's target (`/?code=…&state=…`); `None` for a
    /// request that is not the redirect (the browser asking for a favicon).
    fn from_target(target: &str) -> Option<Self> {
        let query = target.split_once('?')?.1;
        let mut callback = Self::default();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            match name.as_ref() {
                "code" => callback.code = Some(value.into_owned()),
                "state" => callback.state = Some(value.into_owned()),
                "error" => callback.error = Some(value.into_owned()),
                _ => {}
            }
        }
        (callback.code.is_some() || callback.error.is_some()).then_some(callback)
    }
}

/// Waits for the browser to bring Google's answer to the loopback listener.
///
/// A browser may open connections that never send the redirect (a
/// speculative preconnect, a favicon), so each connection is read on a thread
/// of its own and only the redirect ends the wait.
fn wait_for_code(
    listener: &TcpListener,
    expected_state: &str,
    timeout: Duration,
) -> Result<String, CoreError> {
    listener
        .set_nonblocking(true)
        .map_err(|error| sign_in_failed(format!("the listener would not wait: {error}")))?;
    let (callbacks, answered) = mpsc::channel::<Callback>();
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        if let Ok(callback) = answered.try_recv() {
            return code_from(callback, expected_state);
        }
        match listener.accept() {
            Ok((stream, _)) => {
                let callbacks = callbacks.clone();
                std::thread::spawn(move || {
                    if let Some(callback) = answer_browser(stream) {
                        let _ = callbacks.send(callback);
                    }
                });
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(ACCEPT_POLL);
            }
            Err(error) => return Err(sign_in_failed(format!("the listener failed: {error}"))),
        }
    }
    Err(sign_in_failed("Google sign-in timed out"))
}

/// The authorization code, if the redirect is Google's answer to this request.
fn code_from(callback: Callback, expected_state: &str) -> Result<String, CoreError> {
    if let Some(error) = callback.error {
        return Err(sign_in_failed(format!("Google refused: {error}")));
    }
    match (callback.code, callback.state) {
        (Some(code), Some(state)) if state == expected_state => Ok(code),
        _ => Err(sign_in_failed(
            "the sign-in answer did not match this request",
        )),
    }
}

/// Reads one browser request and answers it; the redirect's values, if it was one.
fn answer_browser(mut stream: TcpStream) -> Option<Callback> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(REQUEST_READ_TIMEOUT));

    let mut request = Vec::new();
    let mut chunk = [0_u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n")
        && request.len() < MAX_REQUEST_BYTES
    {
        match stream.read(&mut chunk) {
            Ok(0) | Err(_) => break,
            Ok(read) => request.extend_from_slice(&chunk[..read]),
        }
    }

    let text = String::from_utf8_lossy(&request);
    let target = text.lines().next()?.split_whitespace().nth(1)?.to_owned();
    let callback = Callback::from_target(&target);
    let (status, page) = match &callback {
        Some(found) if found.code.is_some() => ("200 OK", SUCCESS_PAGE),
        Some(_) => ("200 OK", ERROR_PAGE),
        None => ("404 Not Found", ""),
    };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
    callback
}

/// Google's token endpoint answer.
#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
    expires_in: Option<u64>,
    refresh_token: Option<String>,
    error: Option<String>,
    error_description: Option<String>,
}

/// Posts `form` to the token endpoint; a refusal carries `failure_code`.
fn token_call(
    http: &dyn HttpClient,
    form: String,
    failure_code: &str,
) -> Result<TokenResponse, CoreError> {
    let request = HttpRequest {
        method: String::from("POST"),
        url: String::from(TOKEN_URL),
        headers: [(
            String::from("Content-Type"),
            String::from("application/x-www-form-urlencoded"),
        )]
        .into(),
        body: form,
        provider: None,
        timeout_ms: Some(HTTP_TIMEOUT_MS),
    };
    let response = block_on(http.send(&request, &CancelToken::new()))?;
    let tokens: Option<TokenResponse> = serde_json::from_str(&response.body).ok();

    if response.status != 200 {
        let detail = tokens
            .and_then(|tokens| tokens.error_description.or(tokens.error))
            .unwrap_or_default();
        return Err(CoreError::new(
            failure_code,
            format!("Google sign-in failed (HTTP {}) {detail}", response.status),
        ));
    }
    let tokens =
        tokens.ok_or_else(|| CoreError::new(failure_code, "Google's answer was unreadable"))?;
    if let Some(error) = &tokens.error {
        return Err(CoreError::new(
            failure_code,
            format!("Google sign-in failed: {error}"),
        ));
    }
    Ok(tokens)
}

/// The signed-in account's email (or name); the default label when Google
/// does not say. The label is only a label: a failure here is not fatal.
fn account_label(http: &dyn HttpClient, access_token: &str) -> String {
    let request = HttpRequest {
        method: String::from("GET"),
        url: String::from(USERINFO_URL),
        headers: [(
            String::from("Authorization"),
            format!("Bearer {access_token}"),
        )]
        .into(),
        body: String::new(),
        provider: None,
        timeout_ms: Some(HTTP_TIMEOUT_MS),
    };

    #[derive(Deserialize)]
    struct Profile {
        email: Option<String>,
        name: Option<String>,
    }
    block_on(http.send(&request, &CancelToken::new()))
        .ok()
        .filter(|response| response.status == 200)
        .and_then(|response| serde_json::from_str::<Profile>(&response.body).ok())
        .and_then(|profile| profile.email.or(profile.name))
        .unwrap_or_else(|| String::from(DEFAULT_LABEL))
}

fn read_slot(keys: &KeyStore, slot: &str) -> Result<Option<String>, CoreError> {
    let slot = KeySlot::new(slot).expect("a plain slot id");
    keys.read(&slot)
        .map(|value| value.filter(|value| !value.trim().is_empty()))
        .map_err(|error| CoreError::new("http.keys_unavailable", error))
}

/// Stores `value` in `slot`; blank clears it.
fn write_slot(keys: &KeyStore, slot: &str, value: &str) -> Result<(), CoreError> {
    let slot = KeySlot::new(slot).expect("a plain slot id");
    keys.write(&slot, value)
        .map_err(|error| CoreError::new("http.keys_unavailable", error))
}

fn sign_in_failed(message: impl Into<String>) -> CoreError {
    CoreError::new(SIGN_IN_FAILED, message)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;

    use async_trait::async_trait;
    use onspot_ports::HttpResponse;

    use super::*;

    /// Google's endpoints, answered from memory; records every request.
    #[derive(Default)]
    struct FakeGoogle {
        requests: Mutex<Vec<HttpRequest>>,
        refresh_status: Option<u16>,
    }

    #[async_trait]
    impl HttpClient for FakeGoogle {
        async fn send(
            &self,
            request: &HttpRequest,
            _: &CancelToken,
        ) -> Result<HttpResponse, CoreError> {
            self.requests.lock().unwrap().push(request.clone());
            let (status, body) = if request.url == USERINFO_URL {
                (200, json!({ "email": "learner@example.com" }))
            } else if request.body.contains("grant_type=refresh_token") {
                match self.refresh_status {
                    Some(status) => (status, json!({ "error": "invalid_grant" })),
                    None => (
                        200,
                        json!({ "access_token": "refreshed", "expires_in": 3600 }),
                    ),
                }
            } else {
                (
                    200,
                    json!({ "access_token": "first", "expires_in": 3600, "refresh_token": "refresh-1" }),
                )
            };
            Ok(HttpResponse {
                status,
                headers: BTreeMap::new(),
                body: body.to_string(),
            })
        }
    }

    /// Plays the browser: follows the consent page straight back to the
    /// listener with a code, as Google's redirect would.
    fn browser_that_consents(url: String) {
        let query = url.split_once('?').unwrap().1;
        let values: BTreeMap<String, String> = form_urlencoded::parse(query.as_bytes())
            .map(|(name, value)| (name.into_owned(), value.into_owned()))
            .collect();
        let redirect = values["redirect_uri"].clone();
        let state = values["state"].clone();
        std::thread::spawn(move || {
            let address = redirect.trim_start_matches("http://");
            // A speculative connection that never speaks comes first.
            let idle = TcpStream::connect(address).unwrap();
            let mut stream = TcpStream::connect(address).unwrap();
            write!(
                stream,
                "GET /?state={state}&code=the-code&scope=x HTTP/1.1\r\nHost: {address}\r\n\r\n"
            )
            .unwrap();
            let mut page = String::new();
            let _ = stream.read_to_string(&mut page);
            drop(idle);
            assert!(page.contains("Google Drive connected"), "{page}");
        });
    }

    #[test]
    fn connecting_signs_in_keeps_the_refresh_token_and_names_the_account() {
        let google = Arc::new(FakeGoogle::default());
        let keys = KeyStore::memory();
        let auth = GoogleAuth::new(Some("client-id.apps.googleusercontent.com"));
        let context = GoogleContext {
            keys: &keys,
            http: google.as_ref(),
        };

        let connected = auth.connect(&context, &browser_that_consents).unwrap();

        assert_eq!(connected, json!({ "label": "learner@example.com" }));
        let requests = google.requests.lock().unwrap();
        let exchange = &requests[0];
        assert!(exchange.body.contains("code=the-code"));
        assert!(exchange.body.contains("code_verifier="));
        assert!(
            exchange
                .body
                .contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A")
        );
        drop(requests);
        assert_eq!(
            auth.account(&context).unwrap(),
            json!({ "label": "learner@example.com" })
        );
        // The first token is still fresh: no refresh call.
        assert_eq!(
            auth.access_token(&context, false).unwrap(),
            json!({ "accessToken": "first" })
        );
        assert_eq!(
            auth.access_token(&context, true).unwrap(),
            json!({ "accessToken": "refreshed" })
        );
    }

    #[test]
    fn a_refused_refresh_forgets_the_sign_in() {
        let google = FakeGoogle {
            refresh_status: Some(400),
            ..FakeGoogle::default()
        };
        let keys = KeyStore::memory();
        write_slot(&keys, REFRESH_TOKEN_SLOT, "revoked").unwrap();
        let auth = GoogleAuth::new(Some("client"));
        let context = GoogleContext {
            keys: &keys,
            http: &google,
        };

        let error = auth.access_token(&context, true).unwrap_err();

        assert_eq!(error.code, RECONNECT_REQUIRED);
        assert_eq!(auth.account(&context).unwrap(), json!({ "label": null }));
    }

    #[test]
    fn without_a_client_id_google_drive_is_not_offered() {
        let keys = KeyStore::memory();
        let google = FakeGoogle::default();
        let context = GoogleContext {
            keys: &keys,
            http: &google,
        };

        let error = GoogleAuth::new(None)
            .connect(&context, &|_| panic!("no browser without a client"))
            .unwrap_err();

        assert_eq!(error.code, NOT_CONFIGURED);
    }

    #[test]
    fn the_consent_page_asks_for_the_app_folder_with_pkce() {
        let url = authorization_url("client", "http://127.0.0.1:4000", "challenge", "state-1");

        assert!(url.starts_with(AUTH_URL));
        assert!(url.contains("code_challenge_method=S256"));
        assert!(url.contains("drive.appdata"));
        assert!(url.contains("access_type=offline"));
        // RFC 7636's own example.
        assert_eq!(
            challenge_for("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn only_the_redirect_is_a_callback() {
        assert_eq!(Callback::from_target("/favicon.ico"), None);
        assert_eq!(
            Callback::from_target("/?code=a%2Fb&state=s"),
            Some(Callback {
                code: Some(String::from("a/b")),
                state: Some(String::from("s")),
                error: None,
            })
        );
        assert!(
            Callback::from_target("/?error=access_denied")
                .is_some_and(|callback| callback.error.as_deref() == Some("access_denied"))
        );
    }
}
