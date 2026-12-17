use super::phrase::DrillPhrase;
use crate::learning::normalize_phrase;
use crate::mistakes::domain::answer::same_sentence;
use crate::mistakes::domain::words::{contains_wording, same_words, tokens};
use serde::{Deserialize, Serialize};

pub const MAX_TEXT_CHARS: usize = 200;
const MIN_EXAMPLES: usize = 2;
const MAX_EXAMPLES: usize = 3;
const MAX_FORM_WORDS: usize = 6;
const MAX_FORMS: usize = 6;
const MAX_COLLOCATIONS: usize = 4;
const MAX_COLLOCATION_WORDS: usize = 6;
const MIN_BUILD_WORDS: usize = 4;
const MAX_BUILD_WORDS: usize = 12;
const MAX_ACCEPTED: usize = 4;
const MAX_DISTRACTORS: usize = 2;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RawGap {
    pub before: String,
    pub answer: String,
    pub after: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RawBuild {
    pub sentence: String,
    pub accepted: Vec<String>,
    pub distractors: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RawDrill {
    pub phrase: String,
    pub meaning: String,
    pub when: String,
    pub not_when: String,
    pub examples: Vec<String>,
    pub forms: Vec<String>,
    pub gap: RawGap,
    pub question: String,
    pub pattern: String,
    pub collocations: Vec<String>,
    pub better: String,
    pub build: RawBuild,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct RawBatch {
    pub drills: Vec<RawDrill>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GapSentence {
    pub before: String,
    pub answer: String,
    pub after: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrillBuild {
    pub sentence: String,
    pub accepted: Vec<String>,
    pub distractors: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DrillContent {
    pub meaning: String,
    pub when: String,
    pub not_when: String,
    pub examples: Vec<String>,
    pub forms: Vec<String>,
    pub gap: GapSentence,
    pub question: String,
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub collocations: Vec<String>,
    #[serde(default)]
    pub better: Option<String>,
    #[serde(default)]
    pub build: Option<DrillBuild>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Validated {
    pub ready: Vec<(DrillPhrase, DrillContent)>,
    pub rejected: Vec<DrillPhrase>,
}

fn text(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty() && trimmed.chars().count() <= MAX_TEXT_CHARS).then(|| trimmed.to_string())
}

fn edge(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (trimmed.chars().count() <= MAX_TEXT_CHARS).then(|| trimmed.to_string())
}

fn forms_of(phrase: &str, raw: &[String]) -> Option<Vec<String>> {
    let mut forms = vec![phrase.trim().to_string()];
    for form in raw {
        let words = tokens(form).len();
        if words == 0 || words > MAX_FORM_WORDS {
            return None;
        }
        if !forms.iter().any(|known| tokens(known) == tokens(form)) {
            forms.push(form.trim().to_string());
        }
    }
    let base_words = tokens(phrase).len();
    if base_words == 0 || base_words > MAX_FORM_WORDS {
        return None;
    }
    forms.truncate(MAX_FORMS);
    Some(forms)
}

fn examples_of(raw: &[String], forms: &[String]) -> Option<Vec<String>> {
    if !(MIN_EXAMPLES..=MAX_EXAMPLES).contains(&raw.len()) {
        return None;
    }
    let examples: Vec<String> = raw
        .iter()
        .map(|example| text(example))
        .collect::<Option<_>>()?;
    let repeated = examples.iter().enumerate().any(|(index, example)| {
        examples[..index]
            .iter()
            .any(|earlier| tokens(earlier) == tokens(example))
    });
    let uses_phrase = examples
        .iter()
        .all(|example| forms.iter().any(|form| contains_wording(example, form)));
    (!repeated && uses_phrase).then_some(examples)
}

fn gap_of(raw: &RawGap, forms: &[String], examples: &[String]) -> Option<GapSentence> {
    let gap = GapSentence {
        before: edge(&raw.before)?,
        answer: text(&raw.answer)?,
        after: edge(&raw.after)?,
    };
    if gap.before.is_empty() && gap.after.is_empty() {
        return None;
    }
    if !forms.iter().any(|form| same_sentence(&gap.answer, form)) {
        return None;
    }
    let filled = format!("{} {} {}", gap.before, gap.answer, gap.after);
    if examples
        .iter()
        .any(|example| same_sentence(&filled, example))
    {
        return None;
    }
    Some(gap)
}

fn question_of(raw: &str, forms: &[String]) -> Option<String> {
    let question = text(raw)?;
    let hides_phrase =
        !question.ends_with('?') || forms.iter().any(|form| contains_wording(&question, form));
    (!hides_phrase).then_some(question)
}

fn pattern_of(raw: &str) -> Option<String> {
    text(raw)
}

fn collocations_of(raw: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for collocation in raw {
        let words = tokens(collocation).len();
        let fresh = !kept
            .iter()
            .any(|known| tokens(known) == tokens(collocation));
        if (1..=MAX_COLLOCATION_WORDS).contains(&words) && fresh {
            if let Some(clean) = text(collocation) {
                kept.push(clean);
            }
        }
    }
    kept.truncate(MAX_COLLOCATIONS);
    kept
}

fn better_of(raw: &str, forms: &[String]) -> Option<String> {
    let better = text(raw)?;
    forms
        .iter()
        .any(|form| contains_wording(&better, form))
        .then_some(better)
}

fn uses_a_form(text: &str, forms: &[String]) -> bool {
    forms.iter().any(|form| contains_wording(text, form))
}

fn sorted_tokens(text: &str) -> Vec<String> {
    let mut words = tokens(text);
    words.sort();
    words
}

fn tile_of(raw: &str) -> Option<String> {
    let tile = raw.trim();
    (tokens(tile).len() == 1 && !tile.contains(char::is_whitespace)).then(|| tile.to_string())
}

pub fn build_of(raw: &RawBuild, forms: &[String], taken: &[String]) -> Option<DrillBuild> {
    let sentence = text(&raw.sentence)?;
    let tiles = sorted_tokens(&sentence);
    let fits = (MIN_BUILD_WORDS..=MAX_BUILD_WORDS).contains(&tiles.len())
        && uses_a_form(&sentence, forms)
        && !taken.iter().any(|known| same_sentence(known, &sentence));
    if !fits {
        return None;
    }
    let mut accepted = vec![sentence.clone()];
    for version in &raw.accepted {
        let version = text(version)?;
        if sorted_tokens(&version) != tiles || !uses_a_form(&version, forms) {
            return None;
        }
        if !accepted.iter().any(|known| same_words(known, &version)) {
            accepted.push(version);
        }
    }
    accepted.truncate(MAX_ACCEPTED);
    let mut distractors: Vec<String> = Vec::new();
    for raw_tile in &raw.distractors {
        let tile = tile_of(raw_tile)?;
        if tokens(&tile).iter().any(|word| tiles.contains(word))
            || distractors.iter().any(|known| same_words(known, &tile))
        {
            return None;
        }
        distractors.push(tile);
    }
    (1..=MAX_DISTRACTORS)
        .contains(&distractors.len())
        .then_some(DrillBuild {
            sentence,
            accepted,
            distractors,
        })
}

pub fn validate(phrase: &str, raw: &RawDrill) -> Option<DrillContent> {
    let forms = forms_of(phrase, &raw.forms)?;
    let examples = examples_of(&raw.examples, &forms)?;
    let taken: Vec<String> = examples.iter().cloned().chain(text(&raw.better)).collect();
    Some(DrillContent {
        meaning: text(&raw.meaning)?,
        when: text(&raw.when)?,
        not_when: text(&raw.not_when)?,
        gap: gap_of(&raw.gap, &forms, &examples)?,
        question: question_of(&raw.question, &forms)?,
        pattern: pattern_of(&raw.pattern),
        collocations: collocations_of(&raw.collocations),
        build: build_of(&raw.build, &forms, &taken),
        better: better_of(&raw.better, &forms),
        examples,
        forms,
    })
}

pub fn validate_batch(phrases: &[DrillPhrase], raw: &RawBatch) -> Validated {
    let mut validated = Validated::default();
    for phrase in phrases {
        let content = raw
            .drills
            .iter()
            .find(|drill| normalize_phrase(&drill.phrase) == phrase.key)
            .and_then(|drill| validate(&phrase.phrase, drill));
        match content {
            Some(content) => validated.ready.push((phrase.clone(), content)),
            None => validated.rejected.push(phrase.clone()),
        }
    }
    validated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::phrase_drill::test_support::{drill_phrase as phrase, good_drill as good};

    fn strings(values: &[&str]) -> Vec<String> {
        values.iter().map(ToString::to_string).collect()
    }

    #[test]
    fn a_good_reply_is_accepted_with_the_base_phrase_first() {
        let content = validate("stand out", &good()).expect("valid");
        assert_eq!(content.forms[0], "stand out");
        assert_eq!(content.examples.len(), 3);
        assert_eq!(content.gap.answer, "stand out");
    }

    #[test]
    fn the_base_phrase_is_added_to_the_forms_when_missing() {
        let mut raw = good();
        raw.forms = strings(&["stood out"]);
        let content = validate("stand out", &raw).expect("valid");
        assert_eq!(content.forms, ["stand out", "stood out"]);
    }

    #[test]
    fn a_base_phrase_already_in_the_forms_is_not_repeated() {
        let mut raw = good();
        raw.forms = strings(&["Stand out.", "stood out"]);
        let content = validate("stand out", &raw).expect("valid");
        assert_eq!(content.forms, ["stand out", "stood out"]);
    }

    fn rejects(change: impl FnOnce(&mut RawDrill)) {
        let mut raw = good();
        change(&mut raw);
        assert_eq!(validate("stand out", &raw), None);
    }

    #[test]
    fn empty_or_overlong_text_is_rejected() {
        rejects(|raw| raw.meaning = "  ".into());
        rejects(|raw| raw.when = String::new());
        rejects(|raw| raw.not_when = "x".repeat(201));
        rejects(|raw| raw.examples[0] = format!("stood out {}", "x".repeat(200)));
        rejects(|raw| raw.question = String::new());
        rejects(|raw| raw.gap.answer = String::new());
    }

    #[test]
    fn examples_must_be_two_or_three_distinct_and_use_a_form() {
        rejects(|raw| raw.examples.truncate(1));
        rejects(|raw| raw.examples.push("It stands out again.".into()));
        rejects(|raw| raw.examples[1] = "her design really STOOD OUT at the meeting".into());
        rejects(|raw| raw.examples[2] = "Bright colours work well on a dark page.".into());
    }

    #[test]
    fn forms_must_be_short_and_not_empty() {
        rejects(|raw| raw.forms.push("  ".into()));
        rejects(|raw| raw.forms.push("one two three four five six seven".into()));
    }

    #[test]
    fn the_gap_answer_must_be_a_form_with_a_sentence_around_it() {
        rejects(|raw| raw.gap.answer = "get noticed".into());
        rejects(|raw| {
            raw.gap.before = String::new();
            raw.gap.after = String::new();
        });
    }

    #[test]
    fn the_gap_answer_matches_a_form_ignoring_case_and_punctuation() {
        let mut raw = good();
        raw.gap.answer = "Stood out.".into();
        assert!(validate("stand out", &raw).is_some());
    }

    #[test]
    fn a_gap_sentence_that_repeats_an_example_is_rejected() {
        rejects(|raw| {
            raw.gap.before = "Small teams need people who".into();
            raw.gap.after = ".".into();
        });
    }

    #[test]
    fn the_question_must_end_with_a_question_mark_and_hide_the_phrase() {
        rejects(|raw| raw.question = "Tell me how to get noticed.".into());
        rejects(|raw| raw.question = "How do you stand out at work?".into());
        rejects(|raw| raw.question = "Who stood out in your team?".into());
    }

    #[test]
    fn a_reply_without_the_new_fields_still_validates_with_them_empty() {
        let content = validate("stand out", &good()).expect("valid");
        assert_eq!(content.pattern, None);
        assert!(content.collocations.is_empty());
        assert_eq!(content.better, None);
    }

    #[test]
    fn content_stored_before_the_new_fields_still_parses() {
        let old = r#"{"meaning":"m","when":"w","not_when":"n","examples":["a stand out","b stand out"],"forms":["stand out"],"gap":{"before":"x","answer":"stand out","after":"y"},"question":"q?"}"#;
        let content: DrillContent = serde_json::from_str(old).expect("parses");
        assert_eq!(content.pattern, None);
        assert!(content.collocations.is_empty());
        assert_eq!(content.better, None);
    }

    #[test]
    fn good_new_fields_are_kept() {
        let mut raw = good();
        raw.pattern = "stand out + from + noun".into();
        raw.collocations = strings(&["really stand out", "stand out from the crowd"]);
        raw.better = "My report will stand out.".into();
        let content = validate("stand out", &raw).expect("valid");
        assert_eq!(content.pattern.as_deref(), Some("stand out + from + noun"));
        assert_eq!(content.collocations.len(), 2);
        assert_eq!(content.better.as_deref(), Some("My report will stand out."));
    }

    #[test]
    fn a_bad_new_field_is_dropped_without_losing_the_drill() {
        let mut raw = good();
        raw.pattern = "x".repeat(201);
        raw.collocations = strings(&[
            "one two three four five six seven",
            "  ",
            "stand out now",
            "Stand out now.",
            "a b",
            "c d",
            "e f",
            "g h",
        ]);
        raw.better = "My report is great.".into();
        let content = validate("stand out", &raw).expect("valid");
        assert_eq!(content.pattern, None);
        assert_eq!(content.collocations, ["stand out now", "a b", "c d", "e f"]);
        assert_eq!(content.better, None);
    }

    fn with_build(sentence: &str, accepted: &[&str], distractors: &[&str]) -> RawDrill {
        let mut raw = good();
        raw.build = RawBuild {
            sentence: sentence.into(),
            accepted: strings(accepted),
            distractors: strings(distractors),
        };
        raw
    }

    fn build_from(raw: &RawDrill) -> Option<DrillBuild> {
        validate("stand out", raw)
            .expect("the drill stays valid")
            .build
    }

    #[test]
    fn a_good_build_block_is_kept_with_the_sentence_as_the_first_accepted_order() {
        let build = build_from(&with_build(
            "On Monday my demo really stood out.",
            &[
                "My demo really stood out on Monday.",
                "on monday my demo really stood out",
            ],
            &["up", " away "],
        ))
        .expect("build kept");
        assert_eq!(build.sentence, "On Monday my demo really stood out.");
        assert_eq!(
            build.accepted,
            [
                "On Monday my demo really stood out.",
                "My demo really stood out on Monday."
            ]
        );
        assert_eq!(build.distractors, ["up", "away"]);
    }

    #[test]
    fn a_build_block_parses_from_the_reply_json() {
        let raw: RawDrill = serde_json::from_str(
            r#"{"phrase":"stand out","build":{"sentence":"My demo stood out.","accepted":[],"distractors":["up"]}}"#,
        )
        .expect("parses");
        assert_eq!(raw.build.sentence, "My demo stood out.");
        assert_eq!(raw.build.distractors, ["up"]);
    }

    #[test]
    fn an_invalid_build_block_is_dropped_without_losing_the_drill() {
        let sentence = "My short demo made our team stand out.";
        let invalid = [
            with_build("", &[], &["up"]),
            with_build("Our team did well.", &[], &["up"]),
            with_build("Bright colours stand out on a dark page.", &[], &["up"]),
            with_build("We stand out.", &[], &["up"]),
            with_build(
                "My short demo made our whole small team stand out at work today.",
                &[],
                &["up"],
            ),
            with_build(
                sentence,
                &["My short demo made our team stand out now."],
                &["up"],
            ),
            with_build(
                sentence,
                &["My short demo made stand our team out."],
                &["up"],
            ),
            with_build(sentence, &[], &[]),
            with_build(sentence, &[], &["up", "at", "on"]),
            with_build(sentence, &[], &["team"]),
            with_build(sentence, &[], &["stand up"]),
            with_build(sentence, &[], &["up", "Up."]),
        ];
        for raw in invalid {
            assert_eq!(build_from(&raw), None, "{:?}", raw.build);
        }
    }

    #[test]
    fn a_build_sentence_that_repeats_the_rewritten_sentence_is_dropped() {
        let mut raw = with_build("My report will stand out.", &[], &["up"]);
        raw.better = "My report will stand out.".into();
        assert_eq!(build_from(&raw), None);
    }

    #[test]
    fn a_reply_without_a_build_block_keeps_the_drill_without_one() {
        let mut raw = good();
        raw.build = RawBuild::default();
        assert_eq!(build_from(&raw), None);
    }

    #[test]
    fn content_stored_before_the_build_block_still_parses() {
        let old = r#"{"meaning":"m","when":"w","not_when":"n","examples":["a stand out","b stand out"],"forms":["stand out"],"gap":{"before":"x","answer":"stand out","after":"y"},"question":"q?","pattern":null,"collocations":[],"better":null}"#;
        let content: DrillContent = serde_json::from_str(old).expect("parses");
        assert_eq!(content.build, None);
    }

    #[test]
    fn unknown_phrases_are_ignored_and_a_missing_phrase_is_rejected() {
        let mut other = good();
        other.phrase = "something else".into();
        let batch = RawBatch {
            drills: vec![other, good()],
        };
        let validated = validate_batch(&[phrase("Stand out"), phrase("get by")], &batch);
        assert_eq!(validated.ready.len(), 1);
        assert_eq!(validated.ready[0].0.key, "stand out");
        assert_eq!(validated.rejected.len(), 1);
        assert_eq!(validated.rejected[0].key, "get by");
    }

    #[test]
    fn an_invalid_drill_rejects_only_its_phrase() {
        let mut broken = good();
        broken.question = "How do you stand out?".into();
        let mut fine = good();
        fine.phrase = "get noticed".into();
        fine.forms = strings(&["gets noticed", "got noticed"]);
        fine.examples = strings(&["Good work gets noticed.", "He got noticed fast."]);
        fine.gap.answer = "get noticed".into();
        fine.question = "Why do some people move up fast?".into();
        let batch = RawBatch {
            drills: vec![broken, fine],
        };
        let validated = validate_batch(&[phrase("stand out"), phrase("get noticed")], &batch);
        assert_eq!(validated.ready.len(), 1);
        assert_eq!(validated.ready[0].0.key, "get noticed");
        assert_eq!(validated.rejected.len(), 1);
    }
}
