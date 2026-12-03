// SPDX-License-Identifier: AGPL-3.0-or-later

//! A take's text as words, spaces and punctuation (`lib/utils/words.ts`),
//! with their byte offsets, so a correction's range can be mapped onto the
//! words it covers and two texts can be compared word by word.
//!
//! Spaced languages (French) follow the Svelte rule: letter and number runs
//! joined by apostrophes, hyphens and zero-width non-joiners form a word.
//! Japanese and Chinese have no spaces; Svelte segments them with the
//! browser's ICU dictionary (`Intl.Segmenter`), which Rune lacks, so they
//! are cut where the script changes instead (see [`unspaced_tokens`]).

/// One piece of a text: a word, a run of spaces, or one other character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextToken {
    /// Byte offset of its first character.
    pub start: usize,
    /// Byte offset just past its last character.
    pub end: usize,
    /// True for a word; false for spaces and punctuation.
    pub is_word: bool,
}

impl TextToken {
    /// Its text, out of the text it was cut from.
    pub fn text<'a>(&self, text: &'a str) -> &'a str {
        &text[self.start..self.end]
    }
}

/// Characters that join two letter runs into one word: `j'ai`, `peut-être`,
/// a curly apostrophe, and the zero-width non-joiner Persian writes inside words.
const WORD_JOINERS: [char; 4] = ['\'', '’', '-', '\u{200c}'];

/// Japanese particles: a hiragana run that is one of these stays its own
/// word; any other hiragana run is an inflection and joins the word before it
/// (`PARTICLES` in words.ts).
const PARTICLES: [&str; 42] = [
    "は",
    "が",
    "を",
    "に",
    "で",
    "と",
    "の",
    "へ",
    "も",
    "や",
    "か",
    "ね",
    "よ",
    "な",
    "わ",
    "ぞ",
    "さ",
    "から",
    "まで",
    "より",
    "って",
    "ので",
    "のに",
    "けど",
    "けれど",
    "けれども",
    "し",
    "ば",
    "たり",
    "だけ",
    "など",
    "ほど",
    "くらい",
    "ぐらい",
    "でも",
    "では",
    "には",
    "とは",
    "へは",
    "とか",
    "なら",
    "ばかり",
];

/// The text's words, spaces and punctuation, in order.
pub fn tokenize_words(text: &str) -> Vec<TextToken> {
    if is_unspaced_text(text) {
        return unspaced_tokens(text);
    }
    spaced_tokens(text)
}

/// True for a letter or a number (`[\p{L}\p{N}]`).
fn is_word_char(character: char) -> bool {
    character.is_alphanumeric()
}

/// `([\p{L}\p{N}]+(?:['’\-‌][\p{L}\p{N}]+)*)|(\s+)|([^\s])`.
fn spaced_tokens(text: &str) -> Vec<TextToken> {
    let characters: Vec<(usize, char)> = text.char_indices().collect();
    let byte_at = |position: usize| {
        characters
            .get(position)
            .map_or(text.len(), |&(byte, _)| byte)
    };
    let mut tokens = Vec::new();
    let mut position = 0;

    while position < characters.len() {
        let start = position;
        let (_, first) = characters[position];

        let is_word = is_word_char(first);
        if is_word {
            position = end_of_word(&characters, position);
        } else if first.is_whitespace() {
            while position < characters.len() && characters[position].1.is_whitespace() {
                position += 1;
            }
        } else {
            position += 1;
        }

        tokens.push(TextToken {
            start: byte_at(start),
            end: byte_at(position),
            is_word,
        });
    }
    tokens
}

/// Where the word starting at `position` ends: its letter run, and each
/// joiner followed by another letter run.
fn end_of_word(characters: &[(usize, char)], mut position: usize) -> usize {
    let letter_at = |at: usize| characters.get(at).is_some_and(|&(_, c)| is_word_char(c));
    let joiner_at = |at: usize| {
        characters
            .get(at)
            .is_some_and(|&(_, c)| WORD_JOINERS.contains(&c))
    };

    loop {
        while letter_at(position) {
            position += 1;
        }
        let joins_another_run = joiner_at(position) && letter_at(position + 1);
        if !joins_another_run {
            return position;
        }
        position += 1;
    }
}

/// The scripts an unspaced text is cut at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Script {
    Han,
    Hiragana,
    Katakana,
    /// Latin letters or digits inside Japanese text.
    Other,
    Space,
    Punctuation,
}

fn script_of(character: char) -> Script {
    match character {
        '\u{3040}'..='\u{309f}' => Script::Hiragana,
        '\u{30a0}'..='\u{30ff}' | '\u{31f0}'..='\u{31ff}' | '\u{ff66}'..='\u{ff9f}' => {
            Script::Katakana
        }
        '\u{3005}'
        | '\u{3400}'..='\u{4dbf}'
        | '\u{4e00}'..='\u{9fff}'
        | '\u{f900}'..='\u{faff}' => Script::Han,
        '\u{20000}'..='\u{2ffff}' => Script::Han,
        c if c.is_whitespace() => Script::Space,
        c if is_word_char(c) => Script::Other,
        _ => Script::Punctuation,
    }
}

/// True when the text is written without spaces between words: Japanese
/// (kana, kanji) or Chinese (`isJapaneseText`).
pub fn is_unspaced_text(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            script_of(character),
            Script::Han | Script::Hiragana | Script::Katakana
        )
    })
}

/// Japanese and Chinese words, approximated without a dictionary: a run of
/// one script is a word, and a hiragana run that is not a particle is an
/// inflection that joins the word before it (`食べました`, `美味しかった`).
fn unspaced_tokens(text: &str) -> Vec<TextToken> {
    let mut tokens: Vec<TextToken> = Vec::new();
    let mut run: Option<(usize, Script)> = None;

    let close_run = |tokens: &mut Vec<TextToken>, start: usize, end: usize, script: Script| {
        let piece = &text[start..end];
        let is_word = !matches!(script, Script::Space | Script::Punctuation);
        let is_inflection = script == Script::Hiragana && !PARTICLES.contains(&piece);
        if let Some(previous) = tokens.last_mut()
            && previous.is_word
            && is_inflection
        {
            previous.end = end;
            return;
        }
        tokens.push(TextToken {
            start,
            end,
            is_word,
        });
    };

    for (byte, character) in text.char_indices() {
        let script = script_of(character);
        // The long-vowel mark (ー) belongs to the kana before it.
        let continues = run.is_some_and(|(_, current)| {
            current == script
                || (character == 'ー' && matches!(current, Script::Hiragana | Script::Katakana))
        });
        let splits_punctuation = script == Script::Punctuation;
        if continues && !splits_punctuation {
            continue;
        }
        if let Some((start, current)) = run {
            close_run(&mut tokens, start, byte, current);
        }
        run = Some((byte, script));
    }
    if let Some((start, current)) = run {
        close_run(&mut tokens, start, text.len(), current);
    }
    tokens
}

/// The word tokens of a text, numbered as the transcript and the corrections
/// number them.
pub fn word_tokens(text: &str) -> Vec<TextToken> {
    tokenize_words(text)
        .into_iter()
        .filter(|token| token.is_word)
        .collect()
}

/// A word as it is compared with another: lower-cased, with one apostrophe
/// style, so a capital or a curly apostrophe (j'ai / J’ai) is not a change.
pub fn comparable_word(word: &str) -> String {
    word.to_lowercase().replace('’', "'")
}

/// The words of a text in their comparable form.
fn comparable_words(text: &str) -> Vec<String> {
    word_tokens(text)
        .iter()
        .map(|token| comparable_word(token.text(text)))
        .collect()
}

/// True when two texts say the same words, ignoring case, punctuation,
/// spacing and apostrophe style (`sameWords`): the recogniser and the LLM
/// punctuate differently, so a correct take often comes back with only a full
/// stop or a curly apostrophe changed.
pub fn same_words(first: &str, second: &str) -> bool {
    comparable_words(first) == comparable_words(second)
}

/// The text's length in Latin-glyph units for layout estimates
/// (`layoutLength`): UTF-16 units, as JavaScript counts them, with a CJK or
/// full-width character counting twice.
pub fn layout_length(text: &str) -> usize {
    let wide = text
        .chars()
        .filter(|&character| {
            let is_cjk = matches!(
                script_of(character),
                Script::Han | Script::Hiragana | Script::Katakana
            );
            let is_full_width =
                matches!(character, '\u{3000}'..='\u{30ff}' | '\u{ff00}'..='\u{ffef}');
            is_cjk || is_full_width
        })
        .count();
    text.encode_utf16().count() + wide
}

/// True when the text has Arabic-script (Persian, Arabic, Urdu) or Hebrew
/// letters, which read right to left (`directionForText`).
pub fn is_right_to_left(text: &str) -> bool {
    text.chars().any(|character| {
        matches!(
            character,
            '\u{0590}'..='\u{08ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{feff}'
        )
    })
}

/// The byte offset of UTF-16 offset `utf16` in `text`, as the core's
/// correction offsets count (JavaScript's string indexes); `None` past the end.
pub fn byte_offset_of_utf16(text: &str, utf16: usize) -> Option<usize> {
    let mut units = 0;
    for (byte, character) in text.char_indices() {
        if units >= utf16 {
            return Some(byte);
        }
        units += character.len_utf16();
    }
    (units >= utf16).then_some(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<&str> {
        word_tokens(text)
            .iter()
            .map(|token| token.text(text))
            .collect()
    }

    #[test]
    fn apostrophes_and_hyphens_join_a_word_and_punctuation_stands_alone() {
        assert_eq!(
            words("J'ai vu « peut-être » l’été."),
            ["J'ai", "vu", "peut-être", "l’été"]
        );
        let tokens = tokenize_words("Bon, oui");
        let texts: Vec<&str> = tokens.iter().map(|t| t.text("Bon, oui")).collect();
        assert_eq!(texts, ["Bon", ",", " ", "oui"]);
    }

    #[test]
    fn japanese_inflections_join_their_word_and_particles_stand_alone() {
        assert_eq!(words("私は食べました。"), ["私", "は", "食べました"]);
    }

    #[test]
    fn same_words_ignores_case_punctuation_and_apostrophe_style() {
        assert!(same_words("J’ai mangé", "j'ai mangé."));
        assert!(!same_words("j'ai allé", "je suis allé"));
    }

    #[test]
    fn utf16_offsets_map_to_bytes() {
        let text = "été à";
        assert_eq!(byte_offset_of_utf16(text, 4), Some("été ".len()));
        assert_eq!(byte_offset_of_utf16(text, 5), Some(text.len()));
        assert_eq!(byte_offset_of_utf16(text, 6), None);
    }
}
