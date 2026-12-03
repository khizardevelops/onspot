// SPDX-License-Identifier: AGPL-3.0-or-later

//! `http.request`: the core's LLM calls, sent with the provider's key; and
//! `http.sync`: cloud sync's binary requests ([`sync`]).
//!
//! The core builds the request and names the provider; [`with_key`] adds the
//! stored key as a bearer token (as the Svelte host does), and a transport
//! ([`NativeHttp`] in the app, a fake in tests) sends it. Every status comes
//! back as a response, so the core's pacing sees a 429 or a 401 itself.

use std::collections::BTreeMap;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use futures::executor::block_on;
use onspot_ports::{
    CancelToken, CoreError, HttpBytesRequest, HttpBytesResponse, HttpClient, HttpRequest,
    HttpResponse,
};
use serde::Deserialize;
use serde_json::{Value, json};
use ureq::http::{Method, Request};

use super::keys::{KeySlot, KeyStore};

/// The wait when the core does not set one.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

/// A sync moves the whole database, which can take a while on a slow line.
const SYNC_TIMEOUT: Duration = Duration::from_secs(15 * 60);

/// `request` with its provider's stored key added.
pub fn with_key(mut request: HttpRequest, keys: &KeyStore) -> Result<HttpRequest, CoreError> {
    let Some(slot) = request.provider.as_deref().and_then(KeySlot::new) else {
        return Ok(request);
    };
    let key = keys
        .read(&slot)
        .map_err(|error| CoreError::new("http.keys_unavailable", error))?;
    if let Some(key) = key.filter(|key| !key.trim().is_empty()) {
        request.headers.insert(
            String::from("Authorization"),
            format!("Bearer {}", key.trim()),
        );
    }
    Ok(request)
}

/// Sends requests over the network with ureq.
pub struct NativeHttp;

#[async_trait]
impl HttpClient for NativeHttp {
    async fn send(
        &self,
        request: &HttpRequest,
        _token: &CancelToken,
    ) -> Result<HttpResponse, CoreError> {
        let timeout = request
            .timeout_ms
            .map_or(DEFAULT_TIMEOUT, Duration::from_millis);
        let answer = exchange(
            &request.method,
            &request.url,
            &request.headers,
            request.body.as_bytes(),
            timeout,
        )?;
        let body = String::from_utf8(answer.body)
            .map_err(|error| CoreError::new("http.request_failed", error.to_string()))?;
        Ok(HttpResponse {
            status: answer.status,
            headers: answer.headers,
            body,
        })
    }

    async fn send_bytes(
        &self,
        request: &HttpBytesRequest,
        _token: &CancelToken,
    ) -> Result<HttpBytesResponse, CoreError> {
        exchange(
            &request.method,
            &request.url,
            &request.headers,
            &request.body,
            SYNC_TIMEOUT,
        )
    }
}

/// Sends one request; every status comes back as a response.
fn exchange(
    method: &str,
    url: &str,
    headers: &BTreeMap<String, String>,
    body: &[u8],
    timeout: Duration,
) -> Result<HttpBytesResponse, CoreError> {
    let failed =
        |error: &dyn std::fmt::Display| CoreError::new("http.request_failed", error.to_string());
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        // WebDAV's PROPFIND and MKCOL.
        .allow_non_standard_methods(true)
        .timeout_global(Some(timeout))
        .build()
        .into();

    let method = Method::from_bytes(method.to_ascii_uppercase().as_bytes())
        .map_err(|error| failed(&error))?;
    let mut builder = Request::builder().method(method.clone()).uri(url);
    for (name, value) in headers {
        builder = builder.header(name, value);
    }
    // A GET or HEAD (the model list, a download) carries no body, even an empty one.
    let response = if body.is_empty() && matches!(method, Method::GET | Method::HEAD) {
        agent.run(builder.body(()).map_err(|error| failed(&error))?)
    } else {
        agent.run(builder.body(body).map_err(|error| failed(&error))?)
    }
    .map_err(|error| failed(&error))?;

    let status = response.status().as_u16();
    let headers: BTreeMap<String, String> = response
        .headers()
        .iter()
        .filter_map(|(name, value)| {
            Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
        })
        .collect();
    // A whole-database backup may be far larger than ureq's default limit.
    let body = response
        .into_body()
        .with_config()
        .limit(u64::MAX)
        .read_to_vec()
        .map_err(|error| failed(&error))?;
    Ok(HttpBytesResponse {
        status,
        headers,
        body,
    })
}

/// `http.sync`'s payload: a sync request with its body in base64.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncHttpRequest {
    method: String,
    url: String,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    body_base64: String,
}

/// `http.sync`: sends a cloud-sync request (the backup's bytes, a WebDAV
/// listing) and answers with the bytes back, base64 both ways.
pub fn sync(http: &dyn HttpClient, request: SyncHttpRequest) -> Result<Value, CoreError> {
    let body = BASE64.decode(&request.body_base64).map_err(|error| {
        CoreError::new("bridge.invalid_payload", format!("http.sync body: {error}"))
    })?;
    let request = HttpBytesRequest {
        method: request.method,
        url: request.url,
        headers: request.headers,
        body,
    };
    let response = block_on(http.send_bytes(&request, &CancelToken::new()))?;
    Ok(json!({
        "status": response.status,
        "headers": response.headers,
        "bodyBase64": BASE64.encode(response.body),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(provider: Option<&str>) -> HttpRequest {
        HttpRequest {
            method: String::from("POST"),
            url: String::from("https://api.example.invalid/v1/chat/completions"),
            headers: BTreeMap::new(),
            body: String::new(),
            provider: provider.map(str::to_owned),
            timeout_ms: None,
        }
    }

    /// Serves one exchange on this machine: returns its address, and a
    /// handle that yields the request it received once the reply is sent.
    fn serve_once(reply: Vec<u8>) -> (String, std::thread::JoinHandle<Vec<u8>>) {
        use std::io::{Read, Write};

        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut received = Vec::new();
            let mut chunk = [0_u8; 4096];
            let head_end = loop {
                let read = stream.read(&mut chunk).unwrap();
                received.extend_from_slice(&chunk[..read]);
                if let Some(at) = received.windows(4).position(|window| window == b"\r\n\r\n") {
                    break at + 4;
                }
            };
            let head = String::from_utf8_lossy(&received[..head_end]).to_ascii_lowercase();
            let length: usize = head
                .lines()
                .find_map(|line| line.strip_prefix("content-length: "))
                .map_or(0, |value| value.trim().parse().unwrap());
            while received.len() < head_end + length {
                let read = stream.read(&mut chunk).unwrap();
                received.extend_from_slice(&chunk[..read]);
            }
            stream.write_all(&reply).unwrap();
            received
        });
        (address, server)
    }

    #[test]
    fn a_webdav_request_and_a_large_reply_cross_the_native_transport() {
        // Larger than ureq's default 10 MB body limit, as a real backup can be.
        let backup = vec![7_u8; 12 * 1024 * 1024];
        let mut reply = format!(
            "HTTP/1.1 207 Multi-Status\r\nContent-Length: {}\r\nETag: \"v1\"\r\nConnection: close\r\n\r\n",
            backup.len()
        )
        .into_bytes();
        reply.extend_from_slice(&backup);
        let (address, server) = serve_once(reply);

        let request = HttpBytesRequest {
            method: String::from("PROPFIND"),
            url: format!("{address}/onspot.sqlite"),
            headers: BTreeMap::from([(String::from("Depth"), String::from("0"))]),
            body: b"<propfind/>".to_vec(),
        };
        let response = block_on(NativeHttp.send_bytes(&request, &CancelToken::new())).unwrap();
        let received = String::from_utf8_lossy(&server.join().unwrap()).into_owned();

        assert!(
            received.starts_with("PROPFIND /onspot.sqlite HTTP/1.1"),
            "{received}"
        );
        assert!(received.ends_with("<propfind/>"));
        assert_eq!(response.status, 207);
        assert_eq!(
            response.headers.get("etag").map(String::as_str),
            Some("\"v1\"")
        );
        assert_eq!(response.body.len(), backup.len());
    }

    #[test]
    fn the_providers_key_is_added_and_a_local_server_sends_none() {
        let keys = KeyStore::memory();
        keys.write(&KeySlot::new("groq").unwrap(), "gsk_secret")
            .unwrap();

        let groq = with_key(request(Some("groq")), &keys).unwrap();
        let local = with_key(request(None), &keys).unwrap();

        assert_eq!(
            groq.headers.get("Authorization").map(String::as_str),
            Some("Bearer gsk_secret")
        );
        assert!(local.headers.is_empty());
    }
}
