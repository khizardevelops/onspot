// SPDX-License-Identifier: AGPL-3.0-or-later

//! The usage monitor: what each step of the setup has used and what is left
//! (R4). The core prices it; the driver only draws the snapshot.

use std::time::{SystemTime, UNIX_EPOCH};

use onspot_app::{ServiceUsage, UsageMeter, format_portion, format_quantity, format_reset};
use rune::{El, col, el, row, text};

use super::parts::{caption, section, sheet};
use crate::app::{Loaded, State};
use crate::theme::{Theme, radius, space};

/// A meter gauge's width, in points.
const GAUGE_WIDTH: f32 = 200.0;

/// The Settings section: one row per step in the setup.
pub fn settings_section(state: &State, theme: &Theme) -> El {
    match &state.usage {
        Loaded::Loading => section(
            theme,
            "usage",
            "Usage",
            Some("What this device has used, and what is left. Keys stay on this machine."),
            vec![caption(
                theme,
                "loading",
                "Reading what this device has used…",
            )],
        ),
        Loaded::Failed(error) => section(
            theme,
            "usage",
            "Usage",
            Some("What this device has used, and what is left. Keys stay on this machine."),
            vec![
                text(error.message.as_str())
                    .key("error")
                    .w_full()
                    .wrap()
                    .font(theme.kit.ty.caption())
                    .color(theme.desk.error),
            ],
        ),
        Loaded::Ready(snapshot) => {
            let rows = if snapshot.services.is_empty() {
                vec![caption(theme, "empty", "No usage to show yet.")]
            } else {
                snapshot
                    .services
                    .iter()
                    .map(|service| service_row(theme, service))
                    .collect()
            };
            let mut all = vec![];
            if snapshot.accounts_loading {
                all.push(caption(theme, "accounts", "Reading your account…"));
            }
            all.extend(rows);
            section(
                theme,
                "usage",
                "Usage",
                Some("What this device has used, and what is left. Keys stay on this machine."),
                all,
            )
        }
    }
}

/// What Practice says before the next take when a meter is nearly out.
pub fn practice_notice(state: &State, theme: &Theme) -> Option<El> {
    let warning = state.usage_warnings().first()?;
    let (ink, wash) = if warning.level == "error" {
        (theme.desk.error, theme.desk.error_soft)
    } else {
        (theme.desk.warn, theme.desk.warn_soft)
    };
    Some(
        sheet(theme, "usage-warning")
            .py(space::SHEET_PADDING)
            .gap(6.0)
            .fill(wash)
            .child(
                text(warning.message.as_str())
                    .key("warning")
                    .w_full()
                    .wrap()
                    .font(theme.kit.ty.caption())
                    .color(ink),
            ),
    )
}

fn service_row(theme: &Theme, service: &ServiceUsage) -> El {
    let mut parts = col()
        .key("service")
        .gap(6.0)
        .child(
            text(format!("{} · {}", service.capability, service.provider))
                .key("title")
                .w_full()
                .wrap()
                .font(theme.kit.ty.ui_medium)
                .color(theme.desk.ink),
        )
        .child(caption(theme, "subject", &service.subject));

    if service.loading {
        parts = parts.child(caption(theme, "loading", "Reading your account…"));
    }
    if let Some(error) = &service.error {
        parts = parts.child(
            text(error.as_str())
                .key("error")
                .w_full()
                .wrap()
                .font(theme.kit.ty.caption())
                .color(theme.desk.error),
        );
    }
    if let Some(balance) = &service.balance {
        parts = parts.child(caption(theme, "balance", balance));
    }

    if service.models.is_empty() {
        for meter in &service.meters {
            parts = parts.child(meter_row(theme, meter));
        }
    } else {
        for model in &service.models {
            parts = parts.child(
                text(model.label.as_str())
                    .key("model")
                    .w_full()
                    .wrap()
                    .font(theme.kit.ty.small_medium)
                    .color(theme.desk.ink),
            );
            for meter in &model.view.meters {
                parts = parts.child(meter_row(theme, meter));
            }
            if let Some(estimate) = &model.view.estimate {
                parts = parts.child(caption(theme, "estimate", estimate));
            }
        }
    }

    if let Some(estimate) = &service.estimate {
        parts = parts.child(caption(theme, "estimate", estimate));
    }
    for note in &service.notes {
        parts = parts.child(caption(theme, "note", note));
    }
    for warning in &service.warnings {
        let ink = if warning.level == "error" {
            theme.desk.error
        } else {
            theme.desk.warn
        };
        parts = parts.child(
            text(warning.message.as_str())
                .key("warning")
                .w_full()
                .wrap()
                .font(theme.kit.ty.caption())
                .color(ink),
        );
    }

    parts
}

fn meter_row(theme: &Theme, meter: &UsageMeter) -> El {
    let remaining = (meter.limit - meter.used).max(0.0);
    let share = if meter.limit > 0.0 {
        (remaining / meter.limit).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let level = if share < 0.1 {
        theme.desk.error
    } else if share < 0.25 {
        theme.desk.warn
    } else {
        theme.desk.brand
    };
    let (used, of_limit) = format_portion(meter.used, meter.limit, meter.unit);
    let timing = match meter.resets_at {
        Some(at) if meter.used > 0.0 => format!("Refills {}", format_reset(at, now_ms())),
        _ => meter.span.clone(),
    };
    let figures = format!(
        "{} {} used · {} left",
        used,
        of_limit,
        format_quantity(remaining, meter.unit)
    );

    col()
        .key("meter")
        .gap(4.0)
        .child(
            row()
                .key("line")
                .w_full()
                .gap(8.0)
                .center_y()
                .child(
                    text(meter.label.as_str())
                        .key("label")
                        .grow(1.0)
                        .min_w(0.0)
                        .wrap()
                        .font(theme.kit.ty.caption())
                        .color(theme.desk.ink),
                )
                .child(
                    text(figures)
                        .key("figures")
                        .font(theme.kit.ty.caption())
                        .color(theme.desk.muted),
                ),
        )
        .child(
            el().key("gauge")
                .w(GAUGE_WIDTH)
                .h(4.0)
                .radius(radius::TAG)
                .fill(theme.desk.well)
                .child(
                    el().key("fill")
                        .w(GAUGE_WIDTH * share as f32)
                        .h_full()
                        .radius(radius::TAG)
                        .fill(level),
                ),
        )
        .child(caption(theme, "timing", &timing))
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or_default()
}
