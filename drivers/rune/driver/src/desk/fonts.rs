// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Svelte app's faces (app.css's `@fontsource` imports), bundled as the
//! same files converted to TTF by `drivers/rune/desk-assets.sh`, and the type
//! styles its stylesheets set.

use rune::{Family, TextStyle};

/// Every face app.css imports. Registered in place of Rune's own Inter, so
/// Rune draws the glyphs the Svelte app draws.
pub static FACES: &[&[u8]] = &[
    include_bytes!("../../assets/fonts/inter-400.ttf"),
    include_bytes!("../../assets/fonts/inter-500.ttf"),
    include_bytes!("../../assets/fonts/inter-600.ttf"),
    include_bytes!("../../assets/fonts/source-serif-4-400.ttf"),
    include_bytes!("../../assets/fonts/source-serif-4-500.ttf"),
    include_bytes!("../../assets/fonts/source-serif-4-600.ttf"),
    include_bytes!("../../assets/fonts/jetbrains-mono-400.ttf"),
    include_bytes!("../../assets/fonts/jetbrains-mono-500.ttf"),
    include_bytes!("../../assets/fonts/caveat-400.ttf"),
    include_bytes!("../../assets/fonts/caveat-700.ttf"),
    include_bytes!("../../assets/fonts/courier-prime-400.ttf"),
    include_bytes!("../../assets/fonts/courier-prime-700.ttf"),
    include_bytes!("../../assets/fonts/noto-naskh-arabic-400.ttf"),
    include_bytes!("../../assets/fonts/noto-naskh-arabic-700.ttf"),
];

/// The sans and mono slots (`--font-sans`, `--font-mono`): the Latin face,
/// then the bundled Arabic-script face, which has no Latin letters.
pub const FAMILIES: (&str, &str) = (
    "Inter, Noto Naskh Arabic",
    "JetBrains Mono, Noto Naskh Arabic",
);

/// `--font-serif`: what was said and the corrections.
pub const SERIF: Family = Family::Named("Source Serif 4");
/// The paper timeline's handwriting and the sticky note's pencil links.
pub const HANDWRITING: Family = Family::Named("Caveat");
/// The sticky note's translation, typed.
pub const TYPEWRITER: Family = Family::Named("Courier Prime");

/// CSS `letter-spacing` in `em`, as Rune's points.
pub const fn em(size: f32, em: f32) -> f32 {
    size * em
}

/// The page's text: 14px Inter, 1.5 line height (`body` in app.css).
pub const BODY: TextStyle = TextStyle::new(14.0, 400.0).lh(21.0);

/// `.eyebrow`: the attempt card's printed field labels (YOU SAID). Set its
/// words in capitals; Rune has no `text-transform`.
pub const EYEBROW: TextStyle = TextStyle::new(11.0, 600.0)
    .lh(16.5)
    .tracking(em(11.0, 0.12));

/// `.meta`: figures, times and counts, in tabular mono.
pub const META: TextStyle = TextStyle::new(12.0, 400.0)
    .family(Family::Mono)
    .lh(16.0)
    .features("'tnum' 1");

/// Tailwind's `text-xs` (12px, 16px line).
pub const TEXT_XS: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
/// Tailwind's `text-sm` (14px, 20px line).
pub const TEXT_SM: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);

/// A style in the serif face.
pub const fn serif(size: f32, weight: f32, line_height: f32) -> TextStyle {
    TextStyle::new(size, weight).family(SERIF).lh(line_height)
}
