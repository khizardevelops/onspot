// SPDX-License-Identifier: AGPL-3.0-or-later

//! The Svelte app's sample session (`lib/components/textSize/sampleSession.ts`),
//! French, as the core describes it: a short take and a long one, in Casual
//! mode, the long take on top. The scenes draw the Practice screen over it, so
//! both drivers can be compared on the same words.

use onspot_app::PracticeSnapshot;
use serde_json::{Value, json};

/// One sample mistake: its heading, what was said, the fix, the fix in
/// English, and why.
struct Mistake {
    label: &'static str,
    original: &'static str,
    replacement: &'static str,
    replacement_translation: &'static str,
    explanation: &'static str,
}

struct Take {
    duration_sec: f64,
    transcript: &'static str,
    mistakes: &'static [Mistake],
    explanation: &'static str,
    follow_up: (&'static str, &'static str),
    idiomatic: &'static str,
    idiomatic_variant: &'static str,
    literal: &'static str,
    word_for_word: &'static str,
    words: &'static [(&'static str, &'static str)],
}

const SHORT_TAKE: Take = Take {
    duration_sec: 6.0,
    transcript: "Samedi dernier, j'ai allé au marché avec ma sœur et on a acheté des fraises.",
    mistakes: &[Mistake {
        label: "Auxiliary with « aller »",
        original: "j'ai allé",
        replacement: "je suis allé",
        replacement_translation: "I went",
        explanation: "« Aller » is a verb of movement: it takes « être » in the passé composé.",
    }],
    explanation: "Nice and clear! You said <wrong>j'ai allé</wrong>, but <key>aller</key> takes <key>être</key>: <right>je suis allé</right>.",
    follow_up: (
        "Qu'est-ce que vous avez préparé avec ces fraises ?",
        "What did you make with those strawberries?",
    ),
    idiomatic: "Last Saturday I went to the market with my sister, and we bought some strawberries.",
    idiomatic_variant: "My sister and I went to the market last Saturday and picked up some strawberries.",
    literal: "Saturday last, I went to the market with my sister and one bought some strawberries.",
    word_for_word: "Saturday last, I am gone to-the market with my sister and one has bought of-the strawberries.",
    words: &[
        ("samedi", "Saturday"),
        ("dernier", "last"),
        ("je suis allé", "I went"),
        ("au marché", "to the market"),
        ("avec", "with"),
        ("ma sœur", "my sister"),
        ("on a acheté", "we bought"),
        ("des fraises", "some strawberries"),
    ],
};

const LONG_TAKE: Take = Take {
    duration_sec: 94.0,
    transcript: "L'été dernier, je suis parti à Lyon avec deux amis de l'université pour une semaine. Le premier jour, on a visité le Vieux Lyon et on a mangé dans un bouchon très traditionnel, où j'ai goûté des quenelles pour la première fois. C'était délicieux, mais un peu lourd pour le déjeuner. Le lendemain, nous avons monté à la colline de Fourvière à pied, parce que mon ami voulait faire du sport, et la vue sur la ville était magnifique. Après, on est descendus vers la Saône et on s'est promenés le long des quais jusqu'au soir. Le mercredi, il a plu toute la journée, donc on est allés au musée des Confluences, qui est très moderne et plein de choses intéressantes sur l'histoire des humains. Je me souviens que j'ai passé une heure devant les squelettes de dinosaures. Le jeudi, on a loué des vélos pour traverser le parc de la Tête d'Or, et on a vu des girafes dans le petit zoo gratuit. Le soir, nous avons dîné chez une amie de ma mère, qui habite à la Croix-Rousse depuis vingt ans. Elle nous a raconté beaucoup des histoires sur les canuts et les traboules. C'était un voyage vraiment inoubliable, et je veux y retourner l'année prochaine.",
    mistakes: &[
        Mistake {
            label: "« Monter » as movement",
            original: "nous avons monté à la colline",
            replacement: "nous sommes montés sur la colline",
            replacement_translation: "we went up the hill",
            explanation: "Going up somewhere is movement, so « monter » takes « être » and agrees: « nous sommes montés ».",
        },
        Mistake {
            label: "Quantity: « beaucoup de »",
            original: "beaucoup des histoires",
            replacement: "beaucoup d'histoires",
            replacement_translation: "lots of stories",
            explanation: "After « beaucoup », use « de » alone, never « des ».",
        },
    ],
    explanation: "What a lively week in Lyon! Two things to fix. When <key>monter</key> means going up somewhere, use <key>être</key>: <right>nous sommes montés</right>, not <wrong>nous avons monté</wrong>. After <key>beaucoup</key> it is just <key>de</key>: <right>beaucoup d'histoires</right>. Your linking words (<key>le lendemain</key>, <key>après</key>, <key>donc</key>) made the story easy to follow.",
    follow_up: (
        "Qu'est-ce qui vous a le plus surpris dans la cuisine lyonnaise ?",
        "What surprised you most about the food in Lyon?",
    ),
    idiomatic: "Last summer I went to Lyon for a week with two friends from university. On the first day we explored Old Lyon and ate in a very traditional bouchon, where I tried quenelles for the first time. They were delicious, if a little heavy for lunch.",
    idiomatic_variant: "Last summer two university friends and I spent a week in Lyon.",
    literal: "The summer last, I left for Lyon with two friends of the university for one week. The first day, we visited Old Lyon and we ate in a very traditional bouchon, where I tasted quenelles for the first time.",
    word_for_word: "The summer last, I am left to Lyon with two friends of the-university for one week. The first day, one has visited the Old Lyon.",
    words: &[
        ("l'été", "the summer"),
        ("dernier", "last"),
        ("je suis parti", "I left"),
        ("avec", "with"),
        ("deux amis", "two friends"),
        ("une semaine", "a week"),
        ("le premier jour", "the first day"),
        ("on a visité", "we visited"),
        ("un bouchon", "a Lyon bistro"),
        ("j'ai goûté", "I tasted"),
        ("délicieux", "delicious"),
        ("un peu lourd", "a little heavy"),
    ],
};

const SESSION_ID: &str = "text-size-sample-session";
const CREATED_AT: &str = "1970-01-01T00:00:00.000Z";

/// The take's text with its mistakes put right.
fn corrected_text(take: &Take) -> String {
    take.mistakes
        .iter()
        .fold(take.transcript.to_owned(), |text, mistake| {
            text.replacen(mistake.original, mistake.replacement, 1)
        })
}

/// A take as the core's practice snapshot carries it.
fn attempt(length: &str, take: &Take) -> Value {
    let id = format!("text-size-sample-{length}");
    let corrections: Vec<Value> = take
        .mistakes
        .iter()
        .enumerate()
        .map(|(position, mistake)| {
            // Character offsets, as the TypeScript sample counts them (UTF-16 there; the
            // sample's text before each mistake is Latin-1, where they agree).
            let start = take
                .transcript
                .find(mistake.original)
                .map(|byte| take.transcript[..byte].encode_utf16().count());
            json!({
                "id": format!("{id}-correction-{position}"),
                "attemptId": id,
                "category": "grammar",
                "severity": "error",
                "label": mistake.label,
                "title": mistake.label,
                "original": mistake.original,
                "replacement": mistake.replacement,
                "replacementTranslation": mistake.replacement_translation,
                "start": start,
                "end": start.map(|start| start + mistake.original.encode_utf16().count()),
                "explanation": mistake.explanation,
                "speakText": null,
                "examStatus": null,
                "formalAlternatives": [],
                "sortOrder": position,
                "createdAt": CREATED_AT
            })
        })
        .collect();
    let words: Vec<Value> = take
        .words
        .iter()
        .map(|(source, target)| json!({ "source": source, "target": target }))
        .collect();
    json!({
        "attempt": {
            "id": id,
            "sessionId": SESSION_ID,
            "promptId": "text-size-sample-prompt",
            "promptText": PROMPT_TEXT,
            "transcript": take.transcript,
            "correctedText": corrected_text(take),
            "translation": take.idiomatic,
            "translations": {
                "version": 3,
                // The learner's language of instruction, by id (the scene's settings are the defaults).
                "instructionLanguage": "en",
                "idiomatic": take.idiomatic,
                "idiomaticVariants": [take.idiomatic_variant],
                "literal": take.literal,
                "wordForWord": take.word_for_word,
                "wordBreakdown": words
            },
            "ttsVoice": null,
            "explanation": take.explanation,
            "followUp": { "question": take.follow_up.0, "translation": take.follow_up.1 },
            "wordGlosses": null,
            "durationSec": take.duration_sec,
            "wordCount": take.transcript.split_whitespace().count(),
            "audioKey": null,
            "createdAt": CREATED_AT,
            "updatedAt": CREATED_AT
        },
        "corrections": corrections
    })
}

const PROMPT_TEXT: &str =
    "Tell me about a trip you enjoyed: where you went and what you did there.";

/// The sample session, idle, with the long take on top.
pub fn snapshot() -> PracticeSnapshot {
    let attempts = vec![attempt("short", &SHORT_TAKE), attempt("long", &LONG_TAKE)];
    let snapshot = json!({
        "phase": "idle",
        "prompt": {
            "id": "text-size-sample-prompt",
            "title": "A trip (sample)",
            "text": PROMPT_TEXT,
            "englishFallback": false
        },
        "mode": "casual", "elapsedSeconds": 0.0, "level": 0.0, "progress": null, "statusText": "",
        "error": null, "sessionId": SESSION_ID,
        "attempts": attempts,
        "activeAttemptId": "text-size-sample-long",
        "explanationAudioAvailable": true
    });
    serde_json::from_value(snapshot).expect("the sample session is a practice snapshot")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sample_puts_its_mistakes_right_and_marks_where_they_were() {
        let session = snapshot();
        assert_eq!(session.attempts.len(), 2);
        let long = &session.attempts[1];
        assert!(
            long.attempt
                .corrected_text
                .as_deref()
                .is_some_and(|text| text.contains("nous sommes montés sur la colline"))
        );
        assert!(long.corrections[0].correction.start.is_some());
    }
}
