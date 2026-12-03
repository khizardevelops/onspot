// SPDX-License-Identifier: AGPL-3.0-or-later

//! The translation as a sticky note stuck on the card (`.card-translation` in
//! AttemptCard.svelte): pastel paper, a strip of washi tape, a folded corner
//! and a slight tilt, so it is clearly not the take's own text. Its header is
//! a tool bar; each variant's name is a dark ink tab; the translation is
//! typewriter text; "Each word" sets each word over its meaning, joined by a
//! red stitch.

use onspot_domain::TranslationSet;
use rune::{
    Color, El, Shape, Span, TextCase, TextStyle, canvas_with, col, el, icon, rich, row, text,
};

use super::CardView;
use super::memory::TranslationView;
use crate::app::State;
use crate::desk::controls::{Key, KeyVariant};
use crate::desk::palette::{Appearance, c, mix, rgba};
use crate::desk::relief::{drop, inset};
use crate::desk::{fonts, lucide};

/// The version of the translation set the cards read (`TRANSLATION_SET_VERSION`).
const TRANSLATION_SET_VERSION: i64 = 3;

/// A set without a language was written in English (`DEFAULT_INSTRUCTION_LANGUAGE_ID`).
const DEFAULT_INSTRUCTION_LANGUAGE: &str = "en";

/// `mt-4` above the note.
const NOTE_TOP: f32 = 16.0;

/// `padding: 0.6rem 1rem 1rem 0.75rem`, `border-radius: 2px`, `rotate(-0.4deg)`
/// (upright on phones).
const NOTE_PADDING: [f32; 4] = [9.6, 16.0, 16.0, 12.0];
const NOTE_RADIUS: f32 = 2.0;
const NOTE_TILT_DEGREES: f32 = -0.4;

/// The paper's shade: `linear-gradient(175deg, paper 58%, shade)`.
const PAPER_GRADIENT_DEGREES: f32 = 175.0;
const PAPER_FLAT_UNTIL: f32 = 0.58;

/// The washi tape (`::before`): 64 by 18, 9 above the note and 18 in, leaning -2°.
const TAPE_SIZE: [f32; 2] = [64.0, 18.0];
const TAPE_AT: [f32; 2] = [18.0, -9.0];
const TAPE_LEAN_DEGREES: f32 = -2.0;
const TAPE_DASH: [f32; 2] = [3.0, 3.0];

/// The folded corner (`::after`): 22 square, the fold's shadow from halfway to 72%.
const FOLD_SIZE: f32 = 22.0;
const FOLD_RADIUS: f32 = 3.0;
const FOLD_EDGE: f32 = 0.5;
const FOLD_SHADOW_END: f32 = 0.72;
const FOLD_SHADOW_SHARE: f32 = 0.6;

/// The tool bar (`.translation-heading`): `gap: 0.375rem` (0.2rem on phones),
/// `min-height: 1.75rem`, `padding-bottom: 0.4rem`, over a 2px dashed rule.
const HEADING_GAP: f32 = 6.0;
const HEADING_GAP_PHONE: f32 = 3.2;
const HEADING_MIN_HEIGHT: f32 = 28.0;
const HEADING_BOTTOM: f32 = 6.4;
const HEADING_RULE: f32 = 2.0;
const HEADING_RULE_DASH: [f32; 2] = [6.0, 6.0];
const HEADING_RULE_SHARE: f32 = 0.9;

/// The close key (`.card-icon-button.note-close`): 32 square, its cross 15;
/// the mark beside it (`.translation-mark`): 28 square, its icon 14.
const CLOSE_KEY_SIZE: f32 = 32.0;
const CLOSE_ICON_SIZE: f32 = 15.0;
const MARK_SIZE: f32 = 28.0;
const MARK_ICON_SIZE: f32 = 14.0;

/// The note's eyebrow: `.eyebrow`, `0.1em` apart on phones.
const EYEBROW_TRACKING_PHONE: f32 = 0.1;

/// The rows (`.translation-rows`): `margin: 0.25rem 0 0 0.5rem` (no indent on
/// phones), each `padding: 0.45rem 0` over a 1px rule, its head `gap: 0.5rem`.
const ROWS_TOP: f32 = 4.0;
const ROWS_INDENT: f32 = 8.0;
const ROW_PADDING_Y: f32 = 7.2;
const ROW_RULE: f32 = 1.0;
const ROW_HEAD_GAP: f32 = 8.0;

/// `.translation-body { margin-top: 0.3rem }`.
const BODY_TOP: f32 = 4.8;

/// `.translation-text`: Courier Prime at 1.05rem, `line-height: 1.35`.
const TRANSLATION_SIZE: f32 = 16.8;
const TYPEWRITER_LINE_HEIGHT: f32 = 1.35;

/// The ink tab (`.translation-label`): `padding: 0.125rem 0.45rem` (0.25rem
/// across on phones), radius 3, 10px bold capitals `0.1em` apart (0.08em on
/// phones) on a 1.4 line, tilted -1°, with a hard 1px shadow.
const TAG_PADDING: [f32; 2] = [2.0, 7.2];
const TAG_PADDING_X_PHONE: f32 = 4.0;
const TAG_RADIUS: f32 = 3.0;
const TAG_SIZE: f32 = 10.0;
const TAG_TRACKING: f32 = 0.1;
const TAG_TRACKING_PHONE: f32 = 0.08;
const TAG_TILT_DEGREES: f32 = -1.0;

/// The handwritten links (`.card-translation .pencil-link`): Caveat at 0.95rem
/// (0.8rem in the phone's tool bar), bold.
const HANDWRITTEN_SIZE: f32 = 15.2;
const HANDWRITTEN_SIZE_PHONE: f32 = 12.8;

/// The variant pager: keys 24 square with chevrons 14, `gap: 0.15rem`, the
/// count in the mono face at 11px.
const PAGER_KEY_SIZE: f32 = 24.0;
const PAGER_ICON_SIZE: f32 = 14.0;
const PAGER_GAP: f32 = 2.4;
const PAGER_COUNT_SIZE: f32 = 11.0;

/// `.pencil-note`: `mt-1` (its own 13px text is all link here).
const PENCIL_NOTE_TOP: f32 = 4.0;

/// "Each word" (`.vocab-list`): 14px, columns `0.75rem 1.25rem` apart
/// (`0.6rem 1rem` on phones), `margin-top: 0.5rem`, `padding: 0.25rem 0.25rem 0`
/// (no side padding on phones), inside the collapsible's 10px of air and
/// clear 1px border.
const VOCAB_SIZE: f32 = 14.0;
const VOCAB_GAP: [f32; 2] = [12.0, 20.0];
const VOCAB_GAP_PHONE: [f32; 2] = [9.6, 16.0];
const VOCAB_TOP: f32 = 8.0;
const VOCAB_PADDING: [f32; 2] = [4.0, 4.0];
const VOCAB_AIR: f32 = 10.0 + 1.0;

/// One pair's column (`.vocab-entry`): `gap: 0.2rem`; the source word 1.08em
/// bold, its meaning 0.9em bold italic, the stitch 1.5 by 1.15rem.
const VOCAB_ENTRY_GAP: f32 = 3.2;
const VOCAB_SOURCE_EM: f32 = 1.08;
const VOCAB_TARGET_EM: f32 = 0.9;
const STITCH_SIZE: [f32; 2] = [1.5, 18.4];
const STITCH_SHARE: f32 = 0.78;
const STITCH_FADE: [f32; 2] = [0.18, 0.82];

/// The note's own inks (`--note-*`), the same in both session modes.
#[derive(Clone, Copy, Debug)]
struct NoteInk {
    paper: Color,
    paper_shade: Color,
    ink: Color,
    muted: Color,
    label: Color,
    tag: Color,
    tag_ink: Color,
    rule: Color,
    stitch: Color,
    link: Color,
    tape: Color,
    tape_line: Color,
    shadow: Color,
}

impl NoteInk {
    fn new(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self {
                paper: c("#fef3c7"),
                paper_shade: c("#f7e7ad"),
                ink: c("#1c1917"),
                muted: c("#6b6459"),
                label: c("#8a6a1f"),
                tag: c("#1c1917"),
                tag_ink: c("#fef3c7"),
                rule: rgba(80, 65, 35, 0.22),
                stitch: c("#b91c1c"),
                link: c("#1d4ed8"),
                tape: rgba(255, 252, 240, 0.58),
                tape_line: rgba(80, 60, 30, 0.14),
                shadow: rgba(110, 85, 20, 0.3),
            },
            Appearance::Dark => Self {
                paper: c("#3a3322"),
                paper_shade: c("#312b1c"),
                ink: c("#f4ead2"),
                muted: c("#cbbd9c"),
                label: c("#d9b865"),
                tag: c("#e8dfc6"),
                tag_ink: c("#2a2414"),
                rule: rgba(217, 184, 101, 0.22),
                stitch: c("#e08a7a"),
                link: c("#9bc2ff"),
                tape: rgba(226, 208, 164, 0.34),
                tape_line: rgba(255, 240, 210, 0.24),
                shadow: rgba(0, 0, 0, 0.55),
            },
        }
    }
}

/// The translations the note can show: only a set written for the current
/// language of instruction by the current prompt (`translationsCurrent`).
#[derive(Clone, Debug, Default)]
pub struct Translations {
    /// The idiomatic translation first, then its variants.
    pub idiomatic_pages: Vec<String>,
    pub literal: String,
    pub word_for_word: String,
    /// "Each word", without lone punctuation (which only takes rows).
    pub vocabulary: Vec<(String, String)>,
}

impl Translations {
    pub fn of(set: Option<&TranslationSet>, instruction_language: &str) -> Self {
        let Some(set) = set.filter(|set| is_current(set, instruction_language)) else {
            return Self::default();
        };
        let idiomatic_pages = std::iter::once(&set.idiomatic)
            .chain(&set.idiomatic_variants)
            .filter(|page| !page.is_empty())
            .cloned()
            .collect();
        let vocabulary = set
            .word_breakdown
            .iter()
            .filter(|item| item.source.chars().any(char::is_alphanumeric))
            .map(|item| (item.source.clone(), item.target.clone()))
            .collect();
        Self {
            idiomatic_pages,
            literal: set.literal.clone(),
            word_for_word: set.word_for_word.clone(),
            vocabulary,
        }
    }
}

/// Whether a stored set is the current one (`translationsCurrent` in practice.ts).
fn is_current(set: &TranslationSet, instruction_language: &str) -> bool {
    let language = set
        .instruction_language
        .as_deref()
        .unwrap_or(DEFAULT_INSTRUCTION_LANGUAGE);
    set.version == Some(TRANSLATION_SET_VERSION) && language == instruction_language
}

/// Which variant a row shows, for its tag and its control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Idiomatic,
    Literal,
    WordForWord,
}

impl Variant {
    fn label(self) -> &'static str {
        match self {
            Self::Idiomatic => "Idiomatic",
            Self::Literal => "Literal",
            Self::WordForWord => "Word-for-word",
        }
    }
}

/// One translation on the note.
struct Shown<'a> {
    variant: Variant,
    text: &'a str,
}

/// The translations a view shows, in the note's order, without empty ones.
fn shown<'a>(view: TranslationView, translations: &'a Translations, page: usize) -> Vec<Shown<'a>> {
    let idiomatic = translations
        .idiomatic_pages
        .get(page)
        .or(translations.idiomatic_pages.first())
        .map_or("", String::as_str);
    let variants: &[Variant] = match view {
        TranslationView::Off => &[],
        TranslationView::Idiomatic => &[Variant::Idiomatic],
        TranslationView::Literal => &[Variant::Literal],
        TranslationView::WordForWord => &[Variant::WordForWord],
        TranslationView::All => &[Variant::Idiomatic, Variant::Literal, Variant::WordForWord],
    };
    variants
        .iter()
        .map(|&variant| Shown {
            variant,
            text: match variant {
                Variant::Idiomatic => idiomatic,
                Variant::Literal => &translations.literal,
                Variant::WordForWord => &translations.word_for_word,
            },
        })
        .filter(|shown| !shown.text.is_empty())
        .collect()
}

/// The note, while a translation is up.
pub fn view(card: &CardView, translations: &Translations) -> Option<El> {
    let view = card.translation_view();
    if view == TranslationView::Off {
        return None;
    }
    let ink = NoteInk::new(card.theme.appearance);
    let page = card.ui.idiomatic_page;
    let shown = shown(view, translations, page);

    let mut heading = heading(card, ink);
    let body = match shown.as_slice() {
        [] => translate_prompt(card, ink),
        [only] => {
            heading = heading
                .child(tag(card, ink, only.variant))
                .child(end_of_line(variant_control(
                    card,
                    ink,
                    only.variant,
                    translations,
                )));
            rows(card, ink, &shown, translations, false)
        }
        _ => rows(card, ink, &shown, translations, true),
    };

    Some(
        paper(card, ink)
            .child(heading)
            .child(heading_rule(ink))
            .child(body),
    )
}

/// The note's paper: tinted, shaded towards its foot, lifted off the card,
/// taped on at the top, its bottom corner folded. Upright on phones.
fn paper(card: &CardView, ink: NoteInk) -> El {
    let [top, right, bottom, left] = NOTE_PADDING;
    let mut note = col()
        .key("card-translation")
        .role("region")
        .label("Translation")
        .w_full()
        .min_w(0.0)
        .mt(NOTE_TOP)
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .radius(NOTE_RADIUS)
        .fill(ink.paper)
        .linear_gradient(
            PAPER_GRADIENT_DEGREES.to_radians(),
            [
                (0.0, ink.paper),
                (PAPER_FLAT_UNTIL, ink.paper),
                (1.0, ink.paper_shade),
            ],
        )
        .box_shadow(drop(0.0, 1.0, 2.0, 0.0, rgba(0, 0, 0, 0.08)))
        .box_shadow(drop(0.0, 12.0, 24.0, -10.0, ink.shadow))
        .box_shadow(inset(-4.0, -4.0, 12.0, 0.0, rgba(0, 0, 0, 0.03)))
        .child(tape(ink))
        .child(folded_corner(ink));
    if !card.phone {
        note = note.origin(0.5, 0.5).rotate(NOTE_TILT_DEGREES.to_radians());
    }
    note
}

/// A strip of washi tape holding the note to the take.
fn tape(ink: NoteInk) -> El {
    let [width, height] = TAPE_SIZE;
    let [left, top] = TAPE_AT;
    let [dash, gap] = TAPE_DASH;
    el().key("tape")
        .pin(Some(left), Some(top), None, None)
        .w(width)
        .h(height)
        .fill(ink.tape)
        .border(1.0, ink.tape_line)
        .border_dash(dash, gap)
        .box_shadow(drop(0.0, 1.0, 3.0, 0.0, rgba(0, 0, 0, 0.1)))
        .rotate(TAPE_LEAN_DEGREES.to_radians())
}

/// The folded bottom-right corner: the fold in the paper's shade, and its
/// shadow fading on the card.
fn folded_corner(ink: NoteInk) -> El {
    let fold_shadow = mix(ink.shadow, Color::TRANSPARENT, 1.0 - FOLD_SHADOW_SHARE);
    el().key("folded-corner")
        .pin(None, None, Some(0.0), Some(0.0))
        .w(FOLD_SIZE)
        .h(FOLD_SIZE)
        .corners([FOLD_RADIUS, 0.0, 0.0, 0.0])
        .linear_gradient(
            135f32.to_radians(),
            [
                (0.0, ink.paper_shade),
                (FOLD_EDGE, ink.paper_shade),
                (FOLD_EDGE, fold_shadow),
                (FOLD_SHADOW_END, Color::TRANSPARENT),
                (1.0, Color::TRANSPARENT),
            ],
        )
        .box_shadow(drop(-2.0, -2.0, 4.0, 0.0, rgba(0, 0, 0, 0.05)))
}

/// The tool bar: close, the translation mark (not on phones) and "Translation".
fn heading(card: &CardView, ink: NoteInk) -> El {
    let attempt_id = card.attempt_id().to_owned();
    let close = Key::new(KeyVariant::Text)
        .icon(&lucide::X)
        .icon_size(CLOSE_ICON_SIZE)
        .size(CLOSE_KEY_SIZE, CLOSE_KEY_SIZE)
        .radius(CLOSE_KEY_SIZE / 2.0)
        .ink(ink.label)
        .touch_target()
        .accessible_name("Hide translation")
        .help("Hide translation")
        .build::<State>(card.theme, move |state| {
            state.session.cards.card_mut(&attempt_id).translation_view = Some(TranslationView::Off);
        })
        .key("close");
    let mark = (!card.phone).then(|| {
        row()
            .key("mark")
            .w(MARK_SIZE)
            .h(MARK_SIZE)
            .center()
            .child(icon(&lucide::LANGUAGES, MARK_ICON_SIZE).color(ink.label))
    });
    let eyebrow = if card.phone {
        fonts::EYEBROW.tracking(fonts::em(fonts::EYEBROW.size, EYEBROW_TRACKING_PHONE))
    } else {
        fonts::EYEBROW
    };
    let label = text("Translation")
        .key("eyebrow")
        .font(eyebrow)
        .text_case(TextCase::Uppercase)
        .color(ink.muted)
        .nowrap();

    row()
        .key("heading")
        .w_full()
        .flex_wrap()
        .center_y()
        .gap(if card.phone {
            HEADING_GAP_PHONE
        } else {
            HEADING_GAP
        })
        .min_h(HEADING_MIN_HEIGHT)
        .pb(HEADING_BOTTOM)
        .child(close)
        .children(mark)
        .child(label)
}

/// The tool bar's dashed rule (`border-bottom: 2px dashed`).
fn heading_rule(ink: NoteInk) -> El {
    let line = mix(ink.rule, Color::TRANSPARENT, 1.0 - HEADING_RULE_SHARE);
    let [dash, gap] = HEADING_RULE_DASH;
    canvas_with(move |[width, height], _scale| {
        let mut dashes = Shape::new();
        let mut x = 0.0;
        while x < width {
            let end = (x + dash).min(width);
            dashes = dashes.fill(vec![[x, 0.0], [end, 0.0], [end, height], [x, height]], line);
            x += dash + gap;
        }
        dashes
    })
    .key("heading-rule")
    .w_full()
    .h(HEADING_RULE)
}

/// Shown but not (or no longer) translated, e.g. after the language of
/// instruction changed: the learner decides.
fn translate_prompt(card: &CardView, ink: NoteInk) -> El {
    // Asking for translations is a core request the Rune driver does not make yet.
    let label = format!("Translate into {}", card.instruction_name);
    let link = handwritten(ink, &label, HANDWRITTEN_SIZE)
        .key("translate")
        .role("button")
        .label(label.clone());
    row().key("pencil-note").mt(PENCIL_NOTE_TOP).child(link)
}

/// Each translation under its tag line, ruled off from the next.
fn rows(
    card: &CardView,
    ink: NoteInk,
    shown: &[Shown],
    translations: &Translations,
    tagged: bool,
) -> El {
    let last = shown.len().saturating_sub(1);
    let rows = shown.iter().enumerate().map(|(position, translation)| {
        let head = tagged.then(|| {
            row()
                .key("row-head")
                .w_full()
                .flex_wrap()
                .center_y()
                .gap(ROW_HEAD_GAP)
                .child(tag(card, ink, translation.variant))
                .child(end_of_line(variant_control(
                    card,
                    ink,
                    translation.variant,
                    translations,
                )))
        });
        let breakdown = (translation.variant == Variant::WordForWord)
            .then(|| vocabulary(card, ink, &translations.vocabulary))
            .flatten();

        let mut entry = col()
            .key(format!("row-{position}"))
            .w_full()
            .min_w(0.0)
            .py(ROW_PADDING_Y)
            .children(head)
            .child(translation_text(card, ink, translation))
            .children(breakdown);
        if position != last {
            entry = entry
                .border_sides([0.0, 0.0, ROW_RULE, 0.0], ink.rule)
                .border_layout();
        }
        entry
    });

    col()
        .key("translation-rows")
        .w_full()
        .min_w(0.0)
        .mt(ROWS_TOP)
        .ml(if card.phone { 0.0 } else { ROWS_INDENT })
        .children(rows)
}

/// The translation in typewriter text; a later idiomatic variant reads "or …".
fn translation_text(card: &CardView, ink: NoteInk, translation: &Shown) -> El {
    let style = TextStyle::new(TRANSLATION_SIZE, 400.0)
        .family(fonts::TYPEWRITER)
        .lh(TRANSLATION_SIZE * TYPEWRITER_LINE_HEIGHT);
    let mut content = String::new();
    let mut spans = Vec::new();
    let alternative = translation.variant == Variant::Idiomatic && card.ui.idiomatic_page > 0;
    if alternative {
        content.push_str("or");
        spans.push(Span::new(0, content.len()).italic().color(ink.muted));
        content.push(' ');
    }
    content.push_str(translation.text);

    col()
        .key("translation-body")
        .w_full()
        .min_w(0.0)
        .mt(BODY_TOP)
        .child(
            rich(content, spans)
                .key("translation-text")
                .font(style)
                .color(ink.ink)
                .wrap()
                .w_full(),
        )
}

/// A variant's name as the note's dark ink tab.
fn tag(card: &CardView, ink: NoteInk, variant: Variant) -> El {
    let [pad_y, pad_x] = TAG_PADDING;
    let tracking = if card.phone {
        TAG_TRACKING_PHONE
    } else {
        TAG_TRACKING
    };
    let style = TextStyle::new(TAG_SIZE, 700.0)
        .lh(TAG_SIZE * 1.4)
        .tracking(fonts::em(TAG_SIZE, tracking));
    el().key(format!("tag-{}", variant.label()))
        .py(pad_y)
        .px(if card.phone {
            TAG_PADDING_X_PHONE
        } else {
            pad_x
        })
        .radius(TAG_RADIUS)
        .fill(ink.tag)
        .box_shadow(drop(1.0, 1.0, 0.0, 0.0, rgba(0, 0, 0, 0.2)))
        .rotate(TAG_TILT_DEGREES.to_radians())
        .child(
            text(variant.label())
                .font(style)
                .text_case(TextCase::Uppercase)
                .color(ink.tag_ink)
                .nowrap(),
        )
}

/// Pushes a control to the end of its line (`margin-inline-start: auto`).
fn end_of_line(control: Option<El>) -> El {
    row()
        .key("toggle")
        .grow(1.0)
        .justify_end()
        .center_y()
        .children(control)
}

/// A variant's own control: the idiomatic pager, or "Each word".
fn variant_control(
    card: &CardView,
    ink: NoteInk,
    variant: Variant,
    translations: &Translations,
) -> Option<El> {
    match variant {
        Variant::Idiomatic if translations.idiomatic_pages.len() > 1 => {
            Some(pager(card, ink, translations.idiomatic_pages.len()))
        }
        Variant::WordForWord => Some(word_breakdown_toggle(card, ink)),
        _ => None,
    }
}

/// "‹ 1 / 2 ›": the idiomatic variants, one page at a time.
fn pager(card: &CardView, ink: NoteInk, count: usize) -> El {
    let page = card.ui.idiomatic_page.min(count - 1);
    let step = |key: &str, glyph, name: &str, step: isize| {
        let attempt_id = card.attempt_id().to_owned();
        Key::new(KeyVariant::Text)
            .icon(glyph)
            .icon_size(PAGER_ICON_SIZE)
            .size(PAGER_KEY_SIZE, PAGER_KEY_SIZE)
            .radius(PAGER_KEY_SIZE / 2.0)
            .ink(ink.link)
            .touch_target()
            .accessible_name(name)
            .help(name)
            .build::<State>(card.theme, move |state| {
                let card = state.session.cards.card_mut(&attempt_id);
                card.idiomatic_page =
                    (card.idiomatic_page as isize + step).rem_euclid(count as isize) as usize;
            })
            .key(key)
    };
    let count_text = text(format!("{} / {count}", page + 1))
        .key("count")
        .font(
            TextStyle::new(PAGER_COUNT_SIZE, 400.0)
                .family(rune::Family::Mono)
                .features("'tnum' 1"),
        )
        .color(ink.muted)
        .nowrap();

    row()
        .key("variant-controls")
        .role("group")
        .label("Translation variants")
        .center_y()
        .gap(PAGER_GAP)
        .child(step(
            "previous",
            &lucide::CHEVRON_LEFT,
            "Previous translation variant",
            -1,
        ))
        .child(count_text)
        .child(step(
            "next",
            &lucide::CHEVRON_RIGHT,
            "Next translation variant",
            1,
        ))
}

/// "Each word" / "Hide each word", handwritten in blue.
fn word_breakdown_toggle(card: &CardView, ink: NoteInk) -> El {
    let open = card.shows_word_breakdown();
    let label = if open { "Hide each word" } else { "Each word" };
    let size = if card.phone && card.translation_view() != TranslationView::All {
        HANDWRITTEN_SIZE_PHONE
    } else {
        HANDWRITTEN_SIZE
    };
    let attempt_id = card.attempt_id().to_owned();
    handwritten(ink, label, size)
        .key("each-word")
        .role("button")
        .label(label)
        .on_press(move |state: &mut State| {
            state
                .session
                .cards
                .card_mut(&attempt_id)
                .shows_word_breakdown = Some(!open);
        })
}

/// A link handwritten on the note in the link's ink. Svelte underlines it in
/// a wavy line; Rune underlines are straight.
fn handwritten(ink: NoteInk, label: &str, size: f32) -> El {
    let style = TextStyle::new(size, 700.0)
        .family(fonts::HANDWRITING)
        .lh(size * 1.2);
    let underline = Span::new(0, label.len()).underline(ink.link);
    rich(label, vec![underline])
        .font(style)
        .color(ink.link)
        .nowrap()
}

/// "Each word": each pair its own column, the word over its meaning, joined
/// by a stitch, left to right like the sentence they came from.
fn vocabulary(card: &CardView, ink: NoteInk, pairs: &[(String, String)]) -> Option<El> {
    if !card.shows_word_breakdown() || pairs.is_empty() {
        return None;
    }
    let [gap_y, gap_x] = if card.phone {
        VOCAB_GAP_PHONE
    } else {
        VOCAB_GAP
    };
    let [pad_top, pad_x] = VOCAB_PADDING;
    let entries = pairs
        .iter()
        .enumerate()
        .map(|(position, (source, target))| vocab_entry(ink, position, source, target));

    Some(
        row()
            .key("vocab-list")
            .w_full()
            .flex_wrap()
            .justify_center()
            .gaps(gap_y, gap_x)
            .mt(VOCAB_TOP + VOCAB_AIR)
            .mb(VOCAB_AIR)
            .pt(pad_top)
            .px(if card.phone { 0.0 } else { pad_x })
            .children(entries),
    )
}

/// One pair: the source word, the stitch, its meaning.
fn vocab_entry(ink: NoteInk, position: usize, source: &str, target: &str) -> El {
    let source_size = VOCAB_SIZE * VOCAB_SOURCE_EM;
    let target_size = VOCAB_SIZE * VOCAB_TARGET_EM;
    let source_style = TextStyle::new(source_size, 700.0)
        .family(fonts::TYPEWRITER)
        .lh(source_size * TYPEWRITER_LINE_HEIGHT);
    let target_style = TextStyle::new(target_size, 700.0)
        .lh(target_size * TYPEWRITER_LINE_HEIGHT)
        .italic();

    col()
        .key(format!("vocab-{position}"))
        .min_w(0.0)
        .items_center()
        .gap(VOCAB_ENTRY_GAP)
        .child(text(source).key("source").font(source_style).color(ink.ink))
        .child(stitch(ink))
        .child(
            text(target)
                .key("target")
                .font(target_style)
                .color(ink.muted),
        )
}

/// The thread joining a word to its meaning: one thin line fading at both ends.
fn stitch(ink: NoteInk) -> El {
    let thread = mix(ink.stitch, Color::TRANSPARENT, 1.0 - STITCH_SHARE);
    let [fade_in, fade_out] = STITCH_FADE;
    let [width, height] = STITCH_SIZE;
    el().key("stitch").w(width).h(height).linear_gradient(
        std::f32::consts::PI,
        [
            (0.0, Color::TRANSPARENT),
            (fade_in, thread),
            (fade_out, thread),
            (1.0, Color::TRANSPARENT),
        ],
    )
}
