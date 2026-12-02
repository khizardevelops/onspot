// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage monitor's driver side: account probes and the resolved settings
//! the core needs to price each step (R4).
//!
//! The core keeps the device's ledger and counts every LLM request itself;
//! keys and the account probes stay here, so the bridge receives settings, key
//! hashes and account readings, never credentials (the Svelte
//! `lib/usage/coreMonitor.ts`).

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use futures::executor::block_on;
use onspot_app::providers::{EndpointSettings, resolve_endpoint};
use onspot_app::{
    AccountReading, AppSettings, DeepSeekAccount, DeepSeekBalance, ElevenLabsSubscription,
    UsageInput, UsageSnapshot,
};
use onspot_bridge::practice::USAGE_SNAPSHOT;
use onspot_ports::{CancelToken, HttpRequest, HttpResponse};
use serde::Deserialize;
use serde_json::{Value, json};

use super::CoreError;
use super::worker::command;
use crate::host::Host;
use crate::host::keys::{KeySlot, key_id};

/// How long an account probe may take before it is treated as failed.
const PROBE_TIMEOUT_MS: u64 = 20_000;

const ELEVENLABS_HOST: &str = "api.elevenlabs.io";
const ELEVENLABS_SUBSCRIPTION: &str = "https://api.elevenlabs.io/v1/user/subscription";
const DEEPSEEK_BALANCE: &str = "https://api.deepseek.com/user/balance";

/// Reads the account APIs in use, builds the core's input and asks it for a
/// snapshot (the Svelte `refreshAccountUsage` + `recompute`).
pub(super) fn load(
    core: &onspot_bridge::Core,
    host: &Host,
    settings: &AppSettings,
) -> Result<UsageSnapshot, CoreError> {
    let now = now_ms();
    let groq_key = read_key(host, "groq");
    let deepseek_key = read_key(host, "deepseek");
    let elevenlabs_key = read_key(host, "elevenlabs");

    let api_key = endpoint_key(settings, host);
    let resolved = resolve_endpoint(&EndpointSettings {
        correction_mode: &settings.correction_mode,
        local_llm_url: &settings.local_llm_url,
        local_llm_model: &settings.local_llm_model,
        llm_provider: &settings.llm_provider,
        llm_model: &settings.llm_model,
        custom_base_url: &settings.custom_base_url,
        custom_model: &settings.custom_model,
        target_language: &settings.target_language,
        instruction_language: &settings.instruction_language,
        api_key: &api_key,
    });

    let (tts_host, tts_model, tts_key_slot) = if settings.tts_cloud_provider == "elevenlabs" {
        (
            String::from(ELEVENLABS_HOST),
            settings.eleven_labs_model.clone(),
            "elevenlabs",
        )
    } else {
        (
            host_of(&settings.tts_api_base_url),
            settings.tts_api_model.clone(),
            "openai-tts",
        )
    };
    let tts_key = read_key(host, tts_key_slot);

    let elevenlabs = (settings.tts_mode == "cloud"
        && settings.tts_cloud_provider == "elevenlabs"
        && !elevenlabs_key.is_empty())
    .then(|| {
        let reading = probe_elevenlabs(host, &elevenlabs_key, now);
        AccountReading {
            key_id: key_id(&elevenlabs_key),
            ..reading
        }
    });
    let deepseek = (settings.correction_mode == "cloud"
        && settings.llm_provider == "deepseek"
        && !deepseek_key.is_empty())
    .then(|| {
        let reading = probe_deepseek(host, &deepseek_key, now);
        AccountReading {
            key_id: key_id(&deepseek_key),
            ..reading
        }
    });

    let input = UsageInput {
        stt_mode: settings.stt_mode.clone(),
        correction_mode: settings.correction_mode.clone(),
        llm_provider: settings.llm_provider.clone(),
        llm_host: host_of(&resolved.base_url),
        llm_model: resolved.model.clone(),
        llm_fallback_models: resolved.fallback_models.clone(),
        llm_key_id: key_id(&api_key),
        tts_mode: settings.tts_mode.clone(),
        tts_cloud_provider: settings.tts_cloud_provider.clone(),
        tts_host,
        tts_model,
        tts_key_id: key_id(&tts_key),
        groq_key_id: key_id(&groq_key),
        deepseek_key_id: key_id(&deepseek_key),
        elevenlabs_key_id: key_id(&elevenlabs_key),
        is_tauri: true,
        now,
        ledger: Default::default(),
        elevenlabs,
        deepseek,
        groq_models: Vec::new(),
        labels: BTreeMap::new(),
    };

    let response = command(core, USAGE_SNAPSHOT, json!({ "input": input }))?;
    serde_json::from_value(response)
        .map_err(|error| CoreError::new("driver.unexpected_response", error.to_string()))
}

fn endpoint_key(settings: &AppSettings, host: &Host) -> String {
    let slot = if settings.correction_mode == "local" {
        "local"
    } else {
        settings.llm_provider.as_str()
    };
    read_key(host, slot)
}

fn read_key(host: &Host, slot: &str) -> String {
    let Some(slot) = KeySlot::new(slot) else {
        return String::new();
    };
    match host.keys().read(&slot) {
        Ok(key) => key.unwrap_or_default(),
        Err(error) => {
            eprintln!("[onspot-rune] the key store could not be read: {error}");
            String::new()
        }
    }
}

fn probe_elevenlabs(host: &Host, key: &str, now: u64) -> AccountReading<ElevenLabsSubscription> {
    match get(host, ELEVENLABS_SUBSCRIPTION, ("xi-api-key", key)) {
        Ok(response) if response.status == 401 || response.status == 403 => failed_reading(
            "This ElevenLabs key cannot read its plan. Give it the \"User: Read\" permission to see usage here.",
            now,
        ),
        Ok(response) if !(200..300).contains(&response.status) => failed_reading(
            format!(
                "ElevenLabs usage could not be read (HTTP {}).",
                response.status
            ),
            now,
        ),
        Ok(response) => match serde_json::from_str::<SubscriptionResponse>(&response.body) {
            Ok(data) => match (data.character_count, data.character_limit) {
                (Some(character_count), Some(character_limit)) => AccountReading {
                    key_id: String::new(),
                    data: Some(ElevenLabsSubscription {
                        tier: data.tier.unwrap_or_else(|| String::from("unknown")),
                        character_count,
                        character_limit,
                        resets_at: data
                            .next_character_count_reset_unix
                            .map(|seconds| (seconds * 1_000.0) as u64),
                    }),
                    error: None,
                    loading: false,
                    fetched_at: Some(now),
                },
                _ => failed_reading("ElevenLabs returned usage in an unexpected shape.", now),
            },
            Err(_) => failed_reading("ElevenLabs returned usage in an unexpected shape.", now),
        },
        Err(error) => failed_reading(error, now),
    }
}

fn probe_deepseek(host: &Host, key: &str, now: u64) -> AccountReading<DeepSeekAccount> {
    match get(
        host,
        DEEPSEEK_BALANCE,
        ("Authorization", &format!("Bearer {key}")),
    ) {
        Ok(response) if response.status == 401 => {
            failed_reading("DeepSeek refused the API key.", now)
        }
        Ok(response) if !(200..300).contains(&response.status) => failed_reading(
            format!(
                "DeepSeek balance could not be read (HTTP {}).",
                response.status
            ),
            now,
        ),
        Ok(response) => match serde_json::from_str::<BalanceResponse>(&response.body) {
            Ok(data) => AccountReading {
                key_id: String::new(),
                data: Some(DeepSeekAccount {
                    is_available: data.is_available.unwrap_or(false),
                    balances: data
                        .balance_infos
                        .unwrap_or_default()
                        .into_iter()
                        .map(|info| DeepSeekBalance {
                            currency: info.currency.unwrap_or_default(),
                            total: amount(info.total_balance.as_ref()),
                            granted: amount(info.granted_balance.as_ref()),
                        })
                        .collect(),
                }),
                error: None,
                loading: false,
                fetched_at: Some(now),
            },
            Err(_) => failed_reading("DeepSeek returned its balance in an unexpected shape.", now),
        },
        Err(error) => failed_reading(error, now),
    }
}

fn get(host: &Host, url: &str, header: (&str, &str)) -> Result<HttpResponse, String> {
    let request = HttpRequest {
        method: String::from("GET"),
        url: String::from(url),
        headers: BTreeMap::from([(String::from(header.0), String::from(header.1))]),
        body: String::new(),
        provider: None,
        timeout_ms: Some(PROBE_TIMEOUT_MS),
    };
    block_on(host.http().send(&request, &CancelToken::new()))
        .map_err(|error| CoreError::from(error).message)
}

fn failed_reading<T>(message: impl Into<String>, now: u64) -> AccountReading<T> {
    AccountReading {
        key_id: String::new(),
        data: None,
        error: Some(message.into()),
        loading: false,
        fetched_at: Some(now),
    }
}

/// The host of a URL, as the core's meters group by it.
fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or(url)
        .to_owned()
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct SubscriptionResponse {
    tier: Option<String>,
    character_count: Option<f64>,
    character_limit: Option<f64>,
    next_character_count_reset_unix: Option<f64>,
}

#[derive(Deserialize)]
struct BalanceResponse {
    is_available: Option<bool>,
    balance_infos: Option<Vec<BalanceInfo>>,
}

#[derive(Deserialize)]
struct BalanceInfo {
    currency: Option<String>,
    total_balance: Option<Value>,
    granted_balance: Option<Value>,
}

/// DeepSeek sends amounts as decimal strings ("110.00").
fn amount(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(number)) => number.as_f64().unwrap_or_default(),
        Some(Value::String(text)) => text.parse().unwrap_or_default(),
        _ => 0.0,
    }
}
