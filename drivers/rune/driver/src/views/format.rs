// SPDX-License-Identifier: AGPL-3.0-or-later

//! How dates, durations and stored values read on screen.

/// Month abbreviations, January first.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// "30 Nov 2026" from an RFC 3339 timestamp; the stored text when it is not one.
pub fn date(timestamp: &str) -> String {
    let parts = timestamp.get(..10).map(|day| {
        let mut fields = day.split('-');
        (fields.next(), fields.next(), fields.next())
    });
    let Some((Some(year), Some(month), Some(day))) = parts else {
        return timestamp.to_owned();
    };
    let month_name = month
        .parse::<usize>()
        .ok()
        .and_then(|month| MONTHS.get(month.checked_sub(1)?));
    match (day.parse::<u32>(), month_name) {
        (Ok(day), Some(month_name)) => format!("{day} {month_name} {year}"),
        _ => timestamp.to_owned(),
    }
}

/// "45 s", "3 min", "1 h 5 min".
pub fn duration(seconds: f64) -> String {
    let whole = seconds.round().max(0.0) as u64;
    if whole < 60 {
        return format!("{whole} s");
    }
    let minutes = (whole + 30) / 60;
    if minutes < 60 {
        return format!("{minutes} min");
    }
    let (hours, rest) = (minutes / 60, minutes % 60);
    if rest == 0 {
        format!("{hours} h")
    } else {
        format!("{hours} h {rest} min")
    }
}

/// A size the way the app words it (the Svelte `formatBytes`): "326 MB",
/// "1.5 MB", "12 KB".
pub fn bytes(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;

    let megabytes = bytes as f64 / MB;
    if megabytes >= 100.0 {
        format!("{megabytes:.0} MB")
    } else if megabytes >= 1.0 {
        format!("{megabytes:.1} MB")
    } else {
        format!("{} KB", bytes.div_ceil(1000))
    }
}

/// "0:07", "1:00": a recording clock.
pub fn clock(seconds: f64) -> String {
    let whole = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// A practice mode's name.
pub fn mode(mode: &str) -> &str {
    match mode {
        "exam" => "Exam",
        "casual" => "Casual",
        "freeflow" => "Free Flow",
        other => other,
    }
}

/// `words` cut to `limit` characters at a word boundary, with an ellipsis.
pub fn clip(words: &str, limit: usize) -> String {
    if words.chars().count() <= limit {
        return words.to_owned();
    }
    let cut: String = words.chars().take(limit).collect();
    let at_word = cut
        .rfind(char::is_whitespace)
        .map_or(cut.as_str(), |end| &cut[..end]);
    format!("{}…", at_word.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timestamp_reads_as_a_day() {
        assert_eq!(date("2026-11-30T09:00:00Z"), "30 Nov 2026");
        assert_eq!(date("2026-01-05"), "5 Jan 2026");
        assert_eq!(date("yesterday"), "yesterday");
    }

    #[test]
    fn durations_round_to_what_a_learner_needs() {
        assert_eq!(duration(44.6), "45 s");
        assert_eq!(duration(150.0), "3 min");
        assert_eq!(duration(3900.0), "1 h 5 min");
        assert_eq!(duration(7200.0), "2 h");
    }

    #[test]
    fn a_long_transcript_is_clipped_between_words() {
        assert_eq!(clip("Je suis allé au marché", 12), "Je suis…");
        assert_eq!(clip("court", 12), "court");
    }
}
