// SPDX-License-Identifier: AGPL-3.0-or-later

//! Cloud sync: a whole-database copy in the learner's own Google Drive or
//! WebDAV folder (the Svelte `SyncSection`).
//!
//! The core compares the two copies, decides which way to go and moves the
//! bytes (`sync.*`). The window keeps what Settings shows: the destination's
//! account, when it last synced, what is running and what went wrong. The
//! WebDAV login stays in the credential store; whoever runs a request adds it
//! ([`SyncTarget::add_login`]), so the window never holds it.

use std::fmt;

use onspot_app::{AppSettings, SyncChoice, SyncComparison, SyncDecision};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{DataRequest, Outcome, SyncAnswer};
use crate::app::State;
use crate::model::{CoreError, Request};

/// The `syncProvider` values.
pub const SYNC_OFF: &str = "off";
pub const GOOGLE_DRIVE: &str = "google-drive";
pub const WEBDAV: &str = "webdav";

/// The credential-store slots the WebDAV login is kept in.
pub const WEBDAV_USERNAME_SLOT: &str = "webdav-username";
pub const WEBDAV_PASSWORD_SLOT: &str = "webdav-password";

/// The Google client this desktop build signs in with, given at build time
/// (`ONSPOT_GOOGLE_CLIENT_ID_DESKTOP`, or the Svelte build's
/// `VITE_GOOGLE_CLIENT_ID_DESKTOP`, so one release variable serves both).
/// A variable set but empty (an unset CI variable) counts as not given.
pub fn google_client_id() -> Option<&'static str> {
    [
        option_env!("ONSPOT_GOOGLE_CLIENT_ID_DESKTOP"),
        option_env!("VITE_GOOGLE_CLIENT_ID_DESKTOP"),
    ]
    .into_iter()
    .flatten()
    .find(|id| !id.trim().is_empty())
}

/// Whether Google Drive can be chosen: a desktop build needs its client id;
/// on the web the page signs in with its own.
pub fn google_drive_offered() -> bool {
    cfg!(target_arch = "wasm32") || google_client_id().is_some()
}

/// Where the backup goes, as the core's `sync.*` commands take it.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncTarget {
    /// [`GOOGLE_DRIVE`] or [`WEBDAV`].
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webdav: Option<WebdavTarget>,
}

/// A WebDAV folder and the login for it. Its `Debug` hides the password.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebdavTarget {
    pub base_url: String,
    pub path: String,
    pub username: String,
    pub password: String,
}

impl SyncTarget {
    /// The destination the settings choose; `None` while sync is off.
    pub fn from_settings(settings: &AppSettings) -> Option<Self> {
        match settings.sync_provider.as_str() {
            GOOGLE_DRIVE => Some(Self {
                provider: String::from(GOOGLE_DRIVE),
                webdav: None,
            }),
            WEBDAV => Some(Self::webdav(&settings.webdav_url, &settings.webdav_path)),
            _ => None,
        }
    }

    /// A WebDAV destination with no login yet.
    pub fn webdav(base_url: &str, path: &str) -> Self {
        Self {
            provider: String::from(WEBDAV),
            webdav: Some(WebdavTarget {
                base_url: base_url.trim().to_owned(),
                path: path.trim().to_owned(),
                username: String::new(),
                password: String::new(),
            }),
        }
    }

    /// This destination with a WebDAV login.
    pub fn with_login(mut self, username: &str, password: &str) -> Self {
        self.add_login(username, password);
        self
    }

    /// Adds the stored WebDAV login (nothing for Google Drive).
    pub fn add_login(&mut self, username: &str, password: &str) {
        if let Some(webdav) = &mut self.webdav {
            webdav.username = username.trim().to_owned();
            webdav.password = password.to_owned();
        }
    }

    /// The command payload: the target itself.
    pub(super) fn payload(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }
}

/// Never prints the password (requests are logged when they fail).
impl fmt::Debug for WebdavTarget {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("WebdavTarget")
            .field("base_url", &self.base_url)
            .field("path", &self.path)
            .field("username", &self.username)
            .field("password", &"[hidden]")
            .finish()
    }
}

/// `sync.now`'s answer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub decision: SyncDecision,
    /// Both sides, for the conflict question.
    pub comparison: SyncComparison,
    /// Whether anything was moved.
    pub completed: bool,
    /// The cloud copy replaced this device's data.
    pub replaced_local: bool,
}

/// The Cloud sync section as the window shows it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SyncPanel {
    /// The destination the rest describes; answers about another are dropped.
    pub provider: String,
    /// The connected account or server, by its label.
    pub account: Option<String>,
    /// When this device last synced with the destination (RFC 3339).
    pub last_synced_at: Option<String>,
    /// One action at a time; only its own button shows it running.
    pub running: Option<SyncAction>,
    pub problem: Option<ConnectionProblem>,
    /// What the last action said, under the row it belongs to.
    pub feedback: Option<Feedback>,
    /// Both copies changed since the last sync: the learner picks one.
    pub conflict: Option<SyncComparison>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncAction {
    Connect,
    Disconnect,
    Sync,
}

/// What the last attempt said about the connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionProblem {
    /// A sync failed for a reason that may pass (the network).
    Failed,
    /// The server or account turned this device away (a failed test, an
    /// expired sign-in): Sync now waits for a connection to succeed again.
    Rejected,
}

/// A line under the account row or the Sync now row.
#[derive(Debug, Clone, PartialEq)]
pub struct Feedback {
    pub place: FeedbackPlace,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackPlace {
    Account,
    Sync,
}

impl SyncPanel {
    fn for_provider(provider: &str) -> Self {
        Self {
            provider: provider.to_owned(),
            ..Self::default()
        }
    }

    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    /// The account is connected and nothing since has said otherwise.
    pub fn shows_connected(&self) -> bool {
        self.account.is_some() && self.problem.is_none()
    }

    pub fn can_sync(&self) -> bool {
        self.account.is_some() && self.problem != Some(ConnectionProblem::Rejected)
    }

    /// What has to happen before Sync now can run; `None` when it can.
    pub fn sync_blocker(&self) -> Option<&'static str> {
        if self.can_sync() {
            None
        } else if self.provider == WEBDAV {
            Some("Test the connection first")
        } else if self.account.is_some() {
            Some("Connect again first")
        } else {
            Some("Connect first")
        }
    }

    /// What the last action said under the row at `place`.
    pub fn feedback_at(&self, place: FeedbackPlace) -> Option<&Outcome> {
        self.feedback
            .as_ref()
            .filter(|feedback| feedback.place == place)
            .map(|feedback| &feedback.outcome)
    }

    /// Starts `action`; the last action's line goes.
    fn start(&mut self, action: SyncAction) {
        self.running = Some(action);
        self.feedback = None;
    }

    fn tell(&mut self, place: FeedbackPlace, outcome: Outcome) {
        self.feedback = Some(Feedback { place, outcome });
    }
}

/// Codes that mean this device has to connect again.
fn needs_reconnect(error: &CoreError) -> bool {
    matches!(
        error.code.as_str(),
        "sync.reconnect_required" | "sync.unauthorized"
    )
}

impl State {
    /// Reads the destination's account and when it last synced, after
    /// Settings opens or the destination or its login changes.
    pub fn refresh_sync(&mut self) {
        let Some(target) = SyncTarget::from_settings(&self.settings) else {
            self.data.sync = SyncPanel::for_provider(SYNC_OFF);
            return;
        };
        if self.data.sync.provider != target.provider {
            self.data.sync = SyncPanel::for_provider(&target.provider);
        }
        self.send(Request::Data(DataRequest::SyncStatus {
            provider: target.provider.clone(),
        }));
        self.send(Request::Data(DataRequest::SyncAccount { target }));
    }

    /// Chooses where backups go (`off`, Google Drive or WebDAV).
    pub fn choose_sync_provider(&mut self, provider: &str) {
        self.data.sync = SyncPanel::for_provider(provider);
        // The settings reply re-reads the account (`follow_settings`).
        self.change_setting("syncProvider", Value::from(provider));
    }

    /// Signs in to Google Drive, or tests the WebDAV login.
    pub fn connect_sync(&mut self) {
        self.run_sync(SyncAction::Connect, |target| DataRequest::SyncConnect {
            target,
        });
    }

    /// Forgets this device's sign-in; the cloud copy stays.
    pub fn disconnect_sync(&mut self) {
        self.run_sync(SyncAction::Disconnect, |target| {
            DataRequest::SyncDisconnect { target }
        });
    }

    /// Compares this device with the cloud copy and moves the newer one.
    pub fn sync_now(&mut self) {
        self.run_sync(SyncAction::Sync, |target| DataRequest::SyncNow {
            target,
            choice: None,
        });
    }

    /// Answers a conflict: keep this device's copy or use the cloud's.
    pub fn choose_sync_copy(&mut self, choice: SyncChoice) {
        self.data.sync.conflict = None;
        self.run_sync(SyncAction::Sync, |target| DataRequest::SyncNow {
            target,
            choice: Some(choice),
        });
    }

    /// Leaves both copies as they are.
    pub fn dismiss_sync_conflict(&mut self) {
        self.data.sync.conflict = None;
    }

    fn run_sync(&mut self, action: SyncAction, request: impl FnOnce(SyncTarget) -> DataRequest) {
        if self.data.sync.busy() {
            return;
        }
        let Some(target) = SyncTarget::from_settings(&self.settings) else {
            return;
        };
        self.data.sync.start(action);
        self.send(Request::Data(request(target)));
    }

    /// Folds one sync answer into the section.
    pub(super) fn take_sync(&mut self, provider: &str, answer: SyncAnswer) {
        if provider != self.data.sync.provider {
            return; // The learner chose another destination meanwhile.
        }
        let sync = &mut self.data.sync;
        match answer {
            SyncAnswer::Account(result) => {
                sync.account = result
                    .inspect_err(|error| eprintln!("[onspot-rune] sync account: {error}"))
                    .ok()
                    .flatten();
            }
            SyncAnswer::Status(result) => {
                sync.last_synced_at = result
                    .inspect_err(|error| eprintln!("[onspot-rune] sync status: {error}"))
                    .ok()
                    .flatten();
            }
            SyncAnswer::Connected(result) => {
                sync.running = None;
                match result {
                    Ok(label) => {
                        sync.account = Some(label);
                        sync.problem = None;
                    }
                    Err(error) => {
                        eprintln!("[onspot-rune] sync connect failed: {error}");
                        sync.problem = Some(ConnectionProblem::Rejected);
                        sync.tell(FeedbackPlace::Account, Outcome::Failed(error));
                    }
                }
                self.refresh_sync();
            }
            SyncAnswer::Disconnected(result) => {
                sync.running = None;
                match result {
                    Ok(()) => {
                        sync.account = None;
                        sync.problem = None;
                        sync.last_synced_at = None;
                        sync.tell(
                            FeedbackPlace::Account,
                            Outcome::Done(String::from(
                                "Disconnected; the cloud backup is unchanged",
                            )),
                        );
                    }
                    Err(error) => {
                        eprintln!("[onspot-rune] sync disconnect failed: {error}");
                        sync.tell(FeedbackPlace::Account, Outcome::Failed(error));
                    }
                }
                self.refresh_sync();
            }
            SyncAnswer::Synced(result) => {
                sync.running = None;
                match result {
                    Ok(outcome) => self.take_sync_outcome(outcome),
                    Err(error) => {
                        eprintln!("[onspot-rune] sync failed: {error}");
                        let sync = &mut self.data.sync;
                        sync.problem = Some(if needs_reconnect(&error) {
                            ConnectionProblem::Rejected
                        } else {
                            ConnectionProblem::Failed
                        });
                        sync.tell(FeedbackPlace::Sync, Outcome::Failed(error));
                    }
                }
                // A refused token or a replaced database can change what is connected.
                self.refresh_sync();
            }
        }
    }

    fn take_sync_outcome(&mut self, outcome: SyncOutcome) {
        let sync = &mut self.data.sync;
        sync.problem = None;
        let words = match outcome.decision {
            SyncDecision::NeedsChoice => {
                sync.conflict = Some(outcome.comparison);
                return;
            }
            SyncDecision::Upload => "Backup uploaded to the cloud",
            SyncDecision::Download => "Cloud backup restored",
            SyncDecision::UpToDate => "This device and the cloud backup are already in sync",
        };
        sync.tell(FeedbackPlace::Sync, Outcome::Done(String::from(words)));
        if outcome.replaced_local {
            self.reload_replaced_database();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_choose_the_target_and_off_chooses_none() {
        let mut settings = AppSettings::default();
        assert_eq!(SyncTarget::from_settings(&settings), None);

        settings.sync_provider = String::from(WEBDAV);
        settings.webdav_url = String::from(" https://dav.example.com/files/me ");
        settings.webdav_path = String::from("/onspot.sqlite");
        let target = SyncTarget::from_settings(&settings).expect("webdav");
        let webdav = target.webdav.as_ref().expect("webdav fields");
        assert_eq!(webdav.base_url, "https://dav.example.com/files/me");
        assert_eq!(webdav.username, "");

        settings.sync_provider = String::from(GOOGLE_DRIVE);
        let drive = SyncTarget::from_settings(&settings).expect("drive");
        assert_eq!(drive.webdav, None);
        assert_eq!(
            drive.payload(),
            serde_json::json!({ "provider": "google-drive" })
        );
    }

    #[test]
    fn a_logged_target_never_shows_its_password() {
        let target =
            SyncTarget::webdav("https://dav.example.com", "/b.sqlite").with_login("me", "hunter2");

        assert!(!format!("{target:?}").contains("hunter2"));
    }

    #[test]
    fn sync_now_waits_for_a_working_connection() {
        let mut panel = SyncPanel::for_provider(WEBDAV);
        assert_eq!(panel.sync_blocker(), Some("Test the connection first"));

        panel.account = Some(String::from("dav.example.com"));
        assert_eq!(panel.sync_blocker(), None);

        panel.problem = Some(ConnectionProblem::Failed);
        assert_eq!(panel.sync_blocker(), None, "a network failure may pass");

        panel.problem = Some(ConnectionProblem::Rejected);
        assert!(panel.sync_blocker().is_some());
    }
}
