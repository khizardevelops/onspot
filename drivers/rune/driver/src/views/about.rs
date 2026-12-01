// SPDX-License-Identifier: AGPL-3.0-or-later

//! The About screen: what onspot is, its version and its licence.

use rune::El;

use super::parts::{body, page, section, value};
use crate::core_host::APP_VERSION;
use crate::theme::Theme;

/// Where the source code lives.
const SOURCE_URL: &str = "https://github.com/khizardevelops/onspot";

pub fn view(theme: &Theme) -> El {
    let purpose = body(
        theme,
        "purpose",
        "A quiet place to practise speaking on the spot. One prompt, up to a minute of talking, and \
         teacher-style feedback on every take. No feeds, no streaks, no noise.",
    );
    let why = body(
        theme,
        "why",
        "Most apps teach you to recognise a language. You can answer the questions, then freeze when \
         someone actually talks to you. That gap closes only one way: talking, making mistakes, and \
         being corrected. onspot is built around that loop.",
    );
    let details = vec![
        fact(theme, "version", "Version", APP_VERSION),
        fact(theme, "licence", "Licence", "AGPL-3.0-or-later"),
        fact(theme, "source", "Source code", SOURCE_URL),
    ];

    page(
        theme,
        "about",
        "About onspot",
        [
            purpose,
            why,
            section(theme, "details", "This copy", None, details),
        ],
    )
}

fn fact(theme: &Theme, key: &str, label: &str, figure: &str) -> El {
    super::parts::setting_row(theme, key, label, None, value(theme, "value", figure))
}
