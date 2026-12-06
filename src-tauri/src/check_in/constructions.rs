use serde::Serialize;
use ts_rs::TS;

pub struct Construction {
    pub id: &'static str,
    pub text: &'static str,
    pub phrase: &'static str,
    pub forms: &'static [&'static str],
    pub meaning: &'static str,
    pub when: &'static str,
    pub example: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ConstructionCard {
    pub id: String,
    pub text: String,
    pub meaning: String,
    pub when: String,
    pub example: String,
}

impl From<&Construction> for ConstructionCard {
    fn from(construction: &Construction) -> Self {
        Self {
            id: construction.id.into(),
            text: construction.text.into(),
            meaning: construction.meaning.into(),
            when: construction.when.into(),
            example: construction.example.into(),
        }
    }
}

pub const CONSTRUCTIONS: &[Construction] = &[
    Construction {
        id: "it_turns_out",
        text: "It turns out (that) …",
        phrase: "it turns out",
        forms: &["it turns out", "it turned out", "turns out", "turned out"],
        meaning: "You found out something you didn't expect.",
        when: "You share news or a surprising result.",
        example: "It turns out the bug was in the cache, not the API.",
    },
    Construction {
        id: "the_thing_is",
        text: "The thing is, …",
        phrase: "the thing is",
        forms: &["the thing is", "the thing was"],
        meaning: "Here is the real problem or the important point.",
        when: "You explain why something is harder than it looks.",
        example: "The thing is, nobody owns that service any more.",
    },
    Construction {
        id: "id_rather",
        text: "I'd rather … than …",
        phrase: "I'd rather",
        forms: &[
            "i'd rather",
            "i would rather",
            "we'd rather",
            "we would rather",
        ],
        meaning: "You prefer one option to another.",
        when: "You choose between two options politely.",
        example: "I'd rather fix it properly than patch it twice.",
    },
    Construction {
        id: "no_wonder",
        text: "No wonder …",
        phrase: "no wonder",
        forms: &["no wonder"],
        meaning: "That explains it; it isn't surprising.",
        when: "You finally understand the reason for something.",
        example: "No wonder the build was slow — the cache was off.",
    },
    Construction {
        id: "about_to",
        text: "I'm about to …",
        phrase: "be about to",
        forms: &["about to"],
        meaning: "You will do it very soon.",
        when: "You say what you are going to do in a moment.",
        example: "I'm about to push the fix, give me five minutes.",
    },
    Construction {
        id: "used_to",
        text: "I used to …",
        phrase: "used to",
        forms: &["used to", "use to"],
        meaning: "Something was true or regular in the past, but not now.",
        when: "You compare the past with now.",
        example: "We used to deploy on Fridays, but not any more.",
    },
    Construction {
        id: "as_far_as_i_know",
        text: "As far as I know, …",
        phrase: "as far as I know",
        forms: &["as far as i know", "as far as i can tell"],
        meaning: "This is true, but you may not have the full picture.",
        when: "You share information you are not completely sure about.",
        example: "As far as I know, the release is still on Thursday.",
    },
    Construction {
        id: "it_depends_on",
        text: "It depends on …",
        phrase: "it depends on",
        forms: &["it depends on", "depends on", "it depended on"],
        meaning: "The answer changes with something else.",
        when: "You can't answer yes or no without a condition.",
        example: "It depends on how many users we expect.",
    },
    Construction {
        id: "i_was_wondering_if",
        text: "I was wondering if …",
        phrase: "I was wondering if",
        forms: &[
            "i was wondering if",
            "i was wondering whether",
            "i'm wondering if",
        ],
        meaning: "A soft, polite way to ask for something.",
        when: "You ask a colleague for a favour or a change.",
        example: "I was wondering if you could review my PR today.",
    },
    Construction {
        id: "the_more_the_more",
        text: "The more …, the more …",
        phrase: "the more … the more",
        forms: &["the more", "the less", "the longer", "the sooner"],
        meaning: "Two things grow or shrink together.",
        when: "You describe a cause and its growing effect.",
        example: "The more tests we add, the safer the refactor gets.",
    },
    Construction {
        id: "its_worth",
        text: "It's worth …ing",
        phrase: "it's worth",
        forms: &[
            "it's worth",
            "it is worth",
            "it was worth",
            "is worth",
            "was worth",
        ],
        meaning: "Doing it is useful enough to spend the effort.",
        when: "You recommend something.",
        example: "It's worth reading the docs before you start.",
    },
    Construction {
        id: "i_ended_up",
        text: "I ended up …ing",
        phrase: "end up",
        forms: &["ended up", "end up", "ends up", "ending up"],
        meaning: "This is what finally happened, often not as planned.",
        when: "You tell how a story or a day finished.",
        example: "I ended up rewriting the whole module.",
    },
    Construction {
        id: "not_only_but_also",
        text: "Not only …, but also …",
        phrase: "not only … but also",
        forms: &["not only"],
        meaning: "Both things are true, and the second one adds weight.",
        when: "You list two strong points.",
        example: "It's not only faster, but also easier to read.",
    },
    Construction {
        id: "i_cant_help",
        text: "I can't help …ing",
        phrase: "can't help",
        forms: &[
            "can't help",
            "cannot help",
            "couldn't help",
            "could not help",
        ],
        meaning: "You can't stop yourself from doing or feeling it.",
        when: "You admit a habit or a feeling.",
        example: "I can't help checking Slack during meetings.",
    },
    Construction {
        id: "as_long_as",
        text: "As long as …",
        phrase: "as long as",
        forms: &["as long as", "so long as"],
        meaning: "Only on the condition that …",
        when: "You agree with a condition.",
        example: "Ship it, as long as the tests are green.",
    },
    Construction {
        id: "in_case",
        text: "… just in case",
        phrase: "in case",
        forms: &["in case"],
        meaning: "To be ready if something happens.",
        when: "You explain a precaution.",
        example: "I made a backup, just in case.",
    },
    Construction {
        id: "would_you_mind",
        text: "Would you mind …ing?",
        phrase: "would you mind",
        forms: &["would you mind", "do you mind", "would you mind if"],
        meaning: "A polite way to ask someone to do something.",
        when: "You make a request without sounding pushy.",
        example: "Would you mind sharing your screen?",
    },
    Construction {
        id: "im_used_to",
        text: "I'm used to …ing",
        phrase: "be used to",
        forms: &[
            "i'm used to",
            "i am used to",
            "i got used to",
            "i'm getting used to",
            "get used to",
        ],
        meaning: "Something feels normal to you now.",
        when: "You talk about habits and adapting.",
        example: "I'm used to working with people in other time zones.",
    },
    Construction {
        id: "on_the_other_hand",
        text: "On the other hand, …",
        phrase: "on the other hand",
        forms: &["on the other hand"],
        meaning: "Here is the opposite side of the argument.",
        when: "You compare pros and cons.",
        example: "On the other hand, a rewrite would take months.",
    },
    Construction {
        id: "whats_more",
        text: "What's more, …",
        phrase: "what's more",
        forms: &["what's more", "what is more"],
        meaning: "And here is one more, even stronger point.",
        when: "You add an argument.",
        example: "It's cheaper. What's more, it's open source.",
    },
    Construction {
        id: "the_point_is",
        text: "The point is, …",
        phrase: "the point is",
        forms: &["the point is", "my point is", "the point was"],
        meaning: "This is the main idea you want people to remember.",
        when: "You sum up after a long explanation.",
        example: "The point is, we need fewer meetings.",
    },
    Construction {
        id: "i_wish_i_had",
        text: "I wish I had …",
        phrase: "I wish I had",
        forms: &["i wish i had", "i wish i'd", "i wish we had", "i wish we'd"],
        meaning: "You regret something in the past.",
        when: "You talk about a mistake or a missed chance.",
        example: "I wish I had written the tests first.",
    },
    Construction {
        id: "its_time",
        text: "It's (high) time we …",
        phrase: "it's time",
        forms: &[
            "it's time",
            "it is time",
            "it's high time",
            "it's about time",
        ],
        meaning: "Something should happen now, maybe it's already late.",
        when: "You push for a change.",
        example: "It's time we moved off the old server.",
    },
    Construction {
        id: "had_better",
        text: "We'd better …",
        phrase: "had better",
        forms: &["'d better", "had better", "better not"],
        meaning: "A strong piece of advice, or there will be trouble.",
        when: "You warn about a risk.",
        example: "We'd better tell the client before Friday.",
    },
];

pub fn construction_for_day(local_day: i64) -> &'static Construction {
    let index = usize::try_from(local_day.rem_euclid(CONSTRUCTIONS.len() as i64)).unwrap_or(0);
    &CONSTRUCTIONS[index]
}

pub fn find_construction(id: &str) -> Option<&'static Construction> {
    CONSTRUCTIONS
        .iter()
        .find(|construction| construction.id == id)
}

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['\u{2019}', '\u{2018}', '`'], "'")
        .split(|character: char| !(character.is_alphanumeric() || character == '\''))
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

fn contains_words(haystack: &[String], needle: &[String]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn form_words(form: &str) -> Vec<String> {
    if let Some(rest) = form.strip_prefix('\'') {
        return words(rest)
            .into_iter()
            .enumerate()
            .map(|(index, word)| if index == 0 { format!("'{word}") } else { word })
            .collect();
    }
    words(form)
}

pub fn uses_construction(construction: &Construction, sentence: &str) -> bool {
    let said = words(sentence);
    let contracted: Vec<String> = said
        .iter()
        .flat_map(|word| match word.split_once('\'') {
            Some((head, tail)) if !head.is_empty() && !tail.is_empty() => {
                vec![head.to_string(), format!("'{tail}")]
            }
            _ => vec![word.clone()],
        })
        .collect();
    construction.forms.iter().any(|form| {
        let wanted = form_words(form);
        contains_words(&said, &wanted) || contains_words(&contracted, &wanted)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn construction(id: &str) -> &'static Construction {
        find_construction(id).unwrap()
    }

    #[test]
    fn every_construction_is_complete_and_its_example_uses_it() {
        let mut ids = std::collections::HashSet::new();
        for construction in CONSTRUCTIONS {
            assert!(ids.insert(construction.id), "duplicate {}", construction.id);
            for text in [
                construction.text,
                construction.phrase,
                construction.meaning,
                construction.when,
                construction.example,
            ] {
                assert!(!text.trim().is_empty(), "{}", construction.id);
                assert!(text.chars().count() <= 120, "{}", construction.id);
            }
            assert!(!construction.forms.is_empty(), "{}", construction.id);
            assert!(
                uses_construction(construction, construction.example),
                "{} example",
                construction.id
            );
        }
    }

    #[test]
    fn the_day_picks_a_construction_and_wraps_around() {
        let count = CONSTRUCTIONS.len() as i64;
        assert_eq!(construction_for_day(0).id, CONSTRUCTIONS[0].id);
        assert_eq!(construction_for_day(count + 1).id, CONSTRUCTIONS[1].id);
        assert_eq!(
            construction_for_day(-1).id,
            CONSTRUCTIONS[CONSTRUCTIONS.len() - 1].id
        );
    }

    #[test]
    fn a_sentence_counts_when_it_uses_any_accepted_form() {
        let turns_out = construction("it_turns_out");
        assert!(uses_construction(
            turns_out,
            "Turned out the meeting moved to Friday."
        ));
        assert!(uses_construction(
            turns_out,
            "So, it turns out that my manager was on holiday!"
        ));
        assert!(!uses_construction(
            turns_out,
            "The meeting moved to Friday."
        ));
        assert!(!uses_construction(turns_out, "Please turn it out."));
    }

    #[test]
    fn curly_apostrophes_and_contractions_are_understood() {
        let rather = construction("id_rather");
        assert!(uses_construction(
            rather,
            "I\u{2019}d rather stay home today."
        ));
        assert!(uses_construction(rather, "I would rather stay home today."));
        let better = construction("had_better");
        assert!(uses_construction(better, "We'd better leave now."));
        assert!(uses_construction(better, "You had better check it."));
        assert!(!uses_construction(better, "This one is better."));
    }

    #[test]
    fn words_must_be_whole_and_in_order() {
        let wonder = construction("no_wonder");
        assert!(!uses_construction(wonder, "No, I wonder why."));
        assert!(!uses_construction(wonder, "Wonder no more."));
        assert!(uses_construction(wonder, "No wonder it failed."));
    }

    #[test]
    fn cards_carry_the_text_meaning_when_and_example() {
        let card = ConstructionCard::from(construction("no_wonder"));
        assert_eq!(card.id, "no_wonder");
        assert_eq!(card.text, "No wonder …");
        assert!(card.example.starts_with("No wonder"));
    }
}
