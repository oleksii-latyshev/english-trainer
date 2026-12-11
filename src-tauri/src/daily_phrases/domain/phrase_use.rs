use super::progress::PhraseEntry;
use crate::mistakes::domain::words::contains_wording;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhraseUse {
    pub phrase: String,
    pub meaning: String,
    pub sentence: Option<String>,
}

pub fn sentence_using(forms: &[String], texts: &[String]) -> Option<String> {
    texts
        .iter()
        .flat_map(|text| sentences(text))
        .find(|sentence| forms.iter().any(|form| contains_wording(sentence, form)))
        .map(str::to_string)
}

pub fn uses_of(entries: &[PhraseEntry], texts: &[String]) -> Vec<PhraseUse> {
    entries
        .iter()
        .map(|entry| PhraseUse {
            phrase: entry.material.phrase.clone(),
            meaning: entry.material.meaning.clone(),
            sentence: sentence_using(&entry.material.forms, texts),
        })
        .collect()
}

fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?', '\n'])
        .map(str::trim)
        .filter(|sentence| !sentence.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_phrases::domain::bank::bank_material;

    fn forms(list: &[&str]) -> Vec<String> {
        list.iter().map(|form| (*form).to_string()).collect()
    }

    fn texts(list: &[&str]) -> Vec<String> {
        forms(list)
    }

    #[test]
    fn the_sentence_that_used_a_form_is_returned_alone() {
        let found = sentence_using(
            &forms(&["keep track of", "kept track of"]),
            &texts(&["I was busy. So I kept track of every task in a list! Then I slept."]),
        );
        assert_eq!(
            found.as_deref(),
            Some("So I kept track of every task in a list!")
        );
    }

    #[test]
    fn the_first_answer_that_used_it_wins() {
        let found = sentence_using(
            &forms(&["sort out"]),
            &texts(&["Nothing here", "We sort out bugs", "I sort out more"]),
        );
        assert_eq!(found.as_deref(), Some("We sort out bugs"));
    }

    #[test]
    fn case_and_punctuation_do_not_hide_a_use() {
        let found = sentence_using(&forms(&["come up with"]), &texts(&["Come up, with ideas"]));
        assert_eq!(found.as_deref(), Some("Come up, with ideas"));
    }

    #[test]
    fn a_part_of_a_phrase_or_a_word_inside_another_is_not_a_use() {
        assert_eq!(
            sentence_using(
                &forms(&["sort out"]),
                &texts(&["I sorted it out", "resort outside"])
            ),
            None
        );
    }

    #[test]
    fn nothing_said_means_nothing_used() {
        assert_eq!(sentence_using(&forms(&["sort out"]), &[]), None);
    }

    #[test]
    fn every_phrase_of_the_day_says_whether_and_where_it_was_used() {
        let entries = [
            PhraseEntry::new(0, bank_material(0).unwrap(), None),
            PhraseEntry::new(1, bank_material(1).unwrap(), None),
        ];
        let uses = uses_of(&entries, &texts(&["I keep track of my tasks."]));
        assert_eq!(uses.len(), 2);
        assert_eq!(uses[0].phrase, "keep track of");
        assert_eq!(
            uses[0].sentence.as_deref(),
            Some("I keep track of my tasks.")
        );
        assert_eq!(uses[1].phrase, "sort out");
        assert_eq!(uses[1].sentence, None);
    }
}
