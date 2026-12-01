// SPDX-License-Identifier: AGPL-3.0-or-later

//! The computed offline-support verdict for a language.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{language, Language, LocalServer};

/// Whether one part of a language is ready offline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Readiness {
    Ready,
    Blocked { reason: String },
}

/// Whether the language's LLM side is decided.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum LlmReadiness {
    Decided { cloud: bool, local: bool },
    Undecided { reason: String },
}

/// The three decisions that make a language completely supported offline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(
    export,
    export_to = "../../../drivers/mobile/app/lib/core-client/bindings/"
)]
#[serde(rename_all = "camelCase")]
pub struct OfflineReadiness {
    pub stt: Readiness,
    pub tts: Readiness,
    pub llm: LlmReadiness,
    pub complete: bool,
}

/// Computes the offline-support verdict from the catalog's decisions.
pub fn offline_readiness(id: &str) -> OfflineReadiness {
    let Some(language) = language(id) else {
        let reason = format!("unknown language {id}");
        return OfflineReadiness {
            stt: Readiness::Blocked {
                reason: reason.clone(),
            },
            tts: Readiness::Blocked {
                reason: reason.clone(),
            },
            llm: LlmReadiness::Undecided { reason },
            complete: false,
        };
    };

    let stt = stt_readiness(language);
    let tts = tts_readiness(language);
    let llm = llm_readiness(language);
    let complete = matches!(stt, Readiness::Ready)
        && matches!(tts, Readiness::Ready)
        && matches!(llm, LlmReadiness::Decided { .. });

    OfflineReadiness {
        stt,
        tts,
        llm,
        complete,
    }
}

fn stt_readiness(language: &Language) -> Readiness {
    if !language.local.stt {
        return Readiness::Blocked {
            reason: String::from("local speech recognition is not offered"),
        };
    }
    let Some(stt) = language.stt.as_ref() else {
        return Readiness::Blocked {
            reason: String::from("no speech recognition decision"),
        };
    };
    if stt.local.is_none() {
        return Readiness::Blocked {
            reason: String::from("no local speech recognition model"),
        };
    }
    if stt.approval.status != crate::ApprovalStatus::Approved {
        return Readiness::Blocked {
            reason: format!(
                "local speech recognition is {}",
                stt.approval.status.as_str()
            ),
        };
    }
    Readiness::Ready
}

fn tts_readiness(language: &Language) -> Readiness {
    if !language.local.tts {
        return Readiness::Blocked {
            reason: String::from("local read-back is not offered"),
        };
    }
    let Some(default_voice) = language.default_voice.as_deref() else {
        return Readiness::Blocked {
            reason: String::from("no default voice"),
        };
    };
    let Some(voice) = language
        .tts
        .voices
        .iter()
        .find(|voice| voice.id == default_voice)
    else {
        return Readiness::Blocked {
            reason: format!("default voice {default_voice} is missing"),
        };
    };
    if voice.approval.status != crate::ApprovalStatus::Approved {
        return Readiness::Blocked {
            reason: format!(
                "default voice {default_voice} is {}",
                voice.approval.status.as_str()
            ),
        };
    }
    Readiness::Ready
}

fn llm_readiness(language: &Language) -> LlmReadiness {
    if language.llm.cloud_decision.is_none() {
        return LlmReadiness::Undecided {
            reason: String::from("no cloud model decision"),
        };
    }
    LlmReadiness::Decided {
        cloud: true,
        local: language.llm.local_server == LocalServer::Allowed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn french_has_local_stt_and_read_back_ready() {
        let readiness = offline_readiness("fr");
        assert_eq!(readiness.stt, Readiness::Ready);
        assert_eq!(readiness.tts, Readiness::Ready);
        assert_eq!(
            readiness.llm,
            LlmReadiness::Decided {
                cloud: true,
                local: true
            }
        );
        assert!(readiness.complete);
    }

    #[test]
    fn persian_surfaces_as_blocked_on_stt() {
        let readiness = offline_readiness("fa");
        assert!(matches!(readiness.stt, Readiness::Blocked { .. }));
        assert!(!readiness.complete);
    }

    #[test]
    fn an_unknown_language_is_blocked_everywhere() {
        let readiness = offline_readiness("xx");
        assert!(matches!(readiness.stt, Readiness::Blocked { .. }));
        assert!(matches!(readiness.tts, Readiness::Blocked { .. }));
        assert!(matches!(readiness.llm, LlmReadiness::Undecided { .. }));
        assert!(!readiness.complete);
    }
}
