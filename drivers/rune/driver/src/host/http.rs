// SPDX-License-Identifier: AGPL-3.0-or-later

//! `http.request`: the core's LLM calls, sent with the provider's key.
//!
//! The core builds the request and names the provider; [`with_key`] adds the
//! stored key as a bearer token (as the Svelte host does), and a transport
//! ([`NativeHttp`] in the app, a fake in tests) sends it. Every status comes
//! back as a response, so the core's pacing sees a 429 or a 401 itself.

use std::collections::BTreeMap;
use std::time::Duration;

use async_trait::async_trait;
use onspot_ports::{CancelToken, CoreError, HttpClient, HttpRequest, HttpResponse};

use super::keys::{KeySlot, KeyStore};

/// The wait when the core does not set one.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(120);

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
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .build()
            .into();

        let method = request.method.to_ascii_uppercase();
        let response = if method == "GET" {
            // A GET (the model list) carries no body, even an empty one.
            let mut call = agent.get(&request.url);
            for (name, value) in &request.headers {
                call = call.header(name, value);
            }
            call.call()
        } else {
            let mut call = match method.as_str() {
                "PUT" => agent.put(&request.url),
                "PATCH" => agent.patch(&request.url),
                "DELETE" => agent.delete(&request.url).force_send_body(),
                _ => agent.post(&request.url),
            };
            for (name, value) in &request.headers {
                call = call.header(name, value);
            }
            call.send(request.body.as_str())
        }
        .map_err(|error| CoreError::new("http.request_failed", error.to_string()))?;

        let status = response.status().as_u16();
        let headers: BTreeMap<String, String> = response
            .headers()
            .iter()
            .filter_map(|(name, value)| {
                Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned()))
            })
            .collect();
        let body = response
            .into_body()
            .read_to_string()
            .map_err(|error| CoreError::new("http.request_failed", error.to_string()))?;
        Ok(HttpResponse {
            status,
            headers,
            body,
        })
    }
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
