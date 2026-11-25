// SPDX-License-Identifier: AGPL-3.0-or-later

//! Typography the rest of the app can rely on in a model's reply.
//!
//! Models write French and German compounds with typographic hyphens:
//! U+2011 (non-breaking hyphen, "Qu’est‑ce", "était‑il") and sometimes U+2010.
//! The learner's transcript uses the ASCII hyphen, the word regexes in
//! `onspot-dsp` only treat ASCII as a hyphen, and the app's fonts draw U+2011
//! as a low dash on Android ("Qu’est_ce"). Every reply is therefore folded to
//! the ASCII hyphen before anything parses it.

/// Hyphens a model may write that mean the same as the ASCII `-`.
const TYPOGRAPHIC_HYPHENS: [char; 2] = [
    '\u{2010}', // HYPHEN
    '\u{2011}', // NON-BREAKING HYPHEN
];

/// Returns the model's raw `reply` with `-` in place of every U+2010 and
/// U+2011; dashes (U+2013, U+2014) and everything else are kept.
pub fn with_plain_hyphens(reply: &str) -> String {
    reply.replace(TYPOGRAPHIC_HYPHENS, "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_non_breaking_and_typographic_hyphens() {
        assert_eq!(
            with_plain_hyphens("Qu’est\u{2011}ce\u{2010}là, était\u{2011}il ?"),
            "Qu’est-ce-là, était-il ?"
        );
    }

    #[test]
    fn keeps_dashes_and_ascii_text() {
        let reply = "Bon — en fait – c'est peut-être ça.";
        assert_eq!(with_plain_hyphens(reply), reply);
    }
}
