use super::material::{PhraseGap, PhraseMaterial, PhraseSource};

struct Entry {
    phrase: &'static str,
    meaning: &'static str,
    when: &'static str,
    not_when: &'static str,
    pattern: &'static str,
    collocations: &'static [&'static str],
    examples: &'static [&'static str],
    forms: &'static [&'static str],
    gap: [&'static str; 3],
    question: &'static str,
    build: &'static str,
    accepted: &'static [&'static str],
    distractors: &'static [&'static str],
}

const BANK: [Entry; 12] = [
    Entry {
        phrase: "keep track of",
        meaning: "To follow something over time so you always know where it is or how it is going.",
        when: "Use it when you check or record tasks, time, money or changes.",
        not_when: "Not for looking at something only once; say \"check\" instead.",
        pattern: "keep track of + noun",
        collocations: &["keep track of time", "keep track of progress", "keep track of changes"],
        examples: &["I use a simple list to keep track of my tasks.", "She kept track of every change in the project."],
        forms: &["keeps track of", "kept track of", "keeping track of"],
        gap: ["It is hard to ", "keep track of", " all the messages."],
        question: "How do you remember everything you need to do in a busy week?",
        build: "We keep track of every bug in one shared board.",
        accepted: &[],
        distractors: &["on"],
    },
    Entry {
        phrase: "sort out",
        meaning: "To fix a problem or put something confusing in order.",
        when: "Use it when you find a solution to a problem or organise the details.",
        not_when: "Not for a big formal decision; say \"decide\" instead.",
        pattern: "sort out + a problem / a plan / the details",
        collocations: &["sort out a problem", "sort out the details", "sort it out"],
        examples: &["We need to sort out the problem before Monday.", "He sorted out the schedule in ten minutes."],
        forms: &["sorts out", "sorted out", "sorting out"],
        gap: ["Can you help me ", "sort out", " this error?"],
        question: "What do you do first when something goes wrong at work?",
        build: "I need to sort out my access before the release.",
        accepted: &[],
        distractors: &["up"],
    },
    Entry {
        phrase: "get back to",
        meaning: "To answer someone later, after you have found the information or had time.",
        when: "Use it when you cannot answer now but you promise a reply.",
        not_when: "Not for going back to a place; say \"return to\" instead.",
        pattern: "get back to + person",
        collocations: &["get back to you soon", "get back to the client", "get back to me"],
        examples: &["I will get back to you by Friday.", "She got back to the client the next morning."],
        forms: &["gets back to", "got back to", "getting back to"],
        gap: ["Sorry for the delay, I will ", "get back to", " you tomorrow."],
        question: "What do you say when you cannot answer a question right now?",
        build: "Let me check the numbers and get back to you.",
        accepted: &[],
        distractors: &["at"],
    },
    Entry {
        phrase: "come up with",
        meaning: "To think of an idea, a plan or an answer.",
        when: "Use it when someone creates a new idea or solution.",
        not_when: "Not for finding something that already exists; say \"find\" instead.",
        pattern: "come up with + idea / plan / solution",
        collocations: &["come up with an idea", "come up with a plan", "come up with a solution"],
        examples: &["Our team came up with a plan in one hour.", "Can you come up with a better name?"],
        forms: &["comes up with", "came up with", "coming up with"],
        gap: ["I could not ", "come up with", " a good answer."],
        question: "What do you do when you need a new idea for a project?",
        build: "Our designer came up with a simple idea for the menu.",
        accepted: &[],
        distractors: &["to"],
    },
    Entry {
        phrase: "deal with",
        meaning: "To take action to solve a problem or to handle a task or a person.",
        when: "Use it when you handle something difficult or something that needs your time.",
        not_when: "Not for a business agreement; say \"do business with\" instead.",
        pattern: "deal with + problem / person / task",
        collocations: &["deal with a problem", "deal with customers", "deal with stress"],
        examples: &["She deals with customer questions every day.", "I dealt with the bug before the meeting."],
        forms: &["deals with", "dealt with", "dealing with"],
        gap: ["We have to ", "deal with", " this problem today."],
        question: "Which part of your job takes most of your time?",
        build: "I usually deal with angry customers on Mondays.",
        accepted: &["On Mondays I usually deal with angry customers."],
        distractors: &["about"],
    },
    Entry {
        phrase: "follow up on",
        meaning: "To do one more step after a first one, to check the result or get an answer.",
        when: "Use it after a meeting, an email or a request, when you want to continue.",
        not_when: "Not for walking behind someone; say \"follow\" instead.",
        pattern: "follow up on + noun",
        collocations: &["follow up on an email", "follow up on a request", "follow up on the meeting"],
        examples: &["I will follow up on the client's request tomorrow.", "She followed up on the email after two days."],
        forms: &["follows up on", "followed up on", "following up on"],
        gap: ["Can you ", "follow up on", " the open tasks?"],
        question: "What do you do after you send an important email and nobody answers?",
        build: "Please follow up on the invoice after lunch.",
        accepted: &["After lunch please follow up on the invoice."],
        distractors: &["for"],
    },
    Entry {
        phrase: "look into",
        meaning: "To check or study something carefully to find out more.",
        when: "Use it when you promise to investigate a problem or a question.",
        not_when: "Not for looking inside a box; say \"look in\" instead.",
        pattern: "look into + problem / issue / question",
        collocations: &["look into a problem", "look into the issue", "look into it"],
        examples: &["I will look into the error this afternoon.", "They looked into three different tools."],
        forms: &["looks into", "looked into", "looking into"],
        gap: ["Our manager asked me to ", "look into", " the delay."],
        question: "What do you say when a colleague tells you about a new problem?",
        build: "Our support team will look into your question today.",
        accepted: &[],
        distractors: &["on"],
    },
    Entry {
        phrase: "run into",
        meaning: "To meet a problem or a person by chance.",
        when: "Use it when you find something unexpected, often a problem, or meet someone by accident.",
        not_when: "Not for running inside a building; say \"run in\" instead.",
        pattern: "run into + problem / person",
        collocations: &["run into a problem", "run into trouble", "run into an old friend"],
        examples: &["We ran into a problem with the database.", "I often run into the same bug."],
        forms: &["runs into", "ran into", "running into"],
        gap: ["Sorry I am late, I ", "ran into", " heavy traffic."],
        question: "What happened the last time you were late for something?",
        build: "We ran into a small problem with the new build.",
        accepted: &[],
        distractors: &["at"],
    },
    Entry {
        phrase: "when it comes to",
        meaning: "Used to name the topic you are talking about.",
        when: "Use it when you want to say something about one specific area.",
        not_when: "Not for time; say \"when\" or \"at the time of\" instead.",
        pattern: "when it comes to + noun / -ing",
        collocations: &["when it comes to money", "when it comes to work", "when it comes to decisions"],
        examples: &["When it comes to testing, she is very careful.", "I am not strong when it comes to numbers."],
        forms: &["when it came to"],
        gap: ["I am not very good ", "when it comes to", " planning."],
        question: "What are you really good at in your job?",
        build: "When it comes to code reviews, our team is quick.",
        accepted: &["Our team is quick when it comes to code reviews."],
        distractors: &["goes"],
    },
    Entry {
        phrase: "make sure",
        meaning: "To check or act so that something is certain.",
        when: "Use it when you check a detail or ask someone to do something carefully.",
        not_when: "Not when you are only guessing; say \"I think\" instead.",
        pattern: "make sure + (that) + sentence",
        collocations: &["make sure that it works", "make sure to save", "make sure you are ready"],
        examples: &["Please make sure the file is saved.", "He made sure everyone had the link."],
        forms: &["makes sure", "made sure", "making sure"],
        gap: ["I always ", "make sure", " I read the message twice."],
        question: "What do you check before you send an important message?",
        build: "Can you make sure the demo works on my laptop?",
        accepted: &[],
        distractors: &["do"],
    },
    Entry {
        phrase: "be in charge of",
        meaning: "To be the person who leads or is responsible for something.",
        when: "Use it when someone has the main responsibility for a task, a team or a place.",
        not_when: "Not for a small helping task; say \"help with\" instead.",
        pattern: "be in charge of + noun / -ing",
        collocations: &["in charge of a team", "in charge of the budget", "in charge of testing"],
        examples: &["Maria is in charge of the new website.", "Who was in charge of the last release?"],
        forms: &["is in charge of", "are in charge of", "was in charge of"],
        gap: ["I would like to ", "be in charge of", " the next project."],
        question: "Who makes the final decision in your team?",
        build: "Anna will be in charge of the new release plan.",
        accepted: &[],
        distractors: &["for"],
    },
    Entry {
        phrase: "as far as I know",
        meaning: "Used when you give information you believe is true but you are not fully sure.",
        when: "Use it when you share what you know but you may not have the latest facts.",
        not_when: "Not when you are completely sure; say the fact directly.",
        pattern: "as far as I know + sentence",
        collocations: &["as far as I know, yes", "as far as I know, it works"],
        examples: &["As far as I know, the meeting starts at ten.", "The server is fine, as far as I know."],
        forms: &[],
        gap: ["The report is ready, ", "as far as I know", "."],
        question: "What do you say when you share news but you are not completely sure?",
        build: "As far as I know, the new office opens in May.",
        accepted: &["The new office opens in May, as far as I know."],
        distractors: &["much"],
    },
];

fn owned(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

pub fn bank_material(index: usize) -> Option<PhraseMaterial> {
    let entry = BANK.get(index)?;
    let [before, answer, after] = entry.gap;
    let mut forms = vec![entry.phrase.to_string()];
    let mut accepted = vec![entry.build.to_string()];
    accepted.extend(owned(entry.accepted));
    forms.extend(owned(entry.forms));
    Some(
        PhraseMaterial {
            phrase: entry.phrase.to_string(),
            source: PhraseSource::Topic,
            source_note: None,
            said: None,
            better: None,
            meaning: entry.meaning.to_string(),
            when: Some(entry.when.to_string()),
            not_when: Some(entry.not_when.to_string()),
            pattern: Some(entry.pattern.to_string()),
            collocations: owned(entry.collocations),
            examples: owned(entry.examples),
            forms,
            build_sentence: entry.build.to_string(),
            build_words: Vec::new(),
            build_accepted: accepted,
            build_distractors: owned(entry.distractors),
            gap: PhraseGap {
                before: before.to_string(),
                answer: answer.to_string(),
                after: after.to_string(),
            },
            hint: String::new(),
            question: entry.question.to_string(),
            session_id: None,
        }
        .finish(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::normalize_phrase;
    use crate::mistakes::domain::answer::same_sentence;
    use crate::phrase_drill::{build_of, RawBuild};
    use std::collections::HashSet;

    fn all() -> Vec<PhraseMaterial> {
        (0..).map_while(bank_material).collect()
    }

    #[test]
    fn the_bank_has_a_dozen_distinct_phrases() {
        let materials = all();
        assert_eq!(materials.len(), 12);
        let keys: HashSet<String> = materials
            .iter()
            .map(|material| normalize_phrase(&material.phrase))
            .collect();
        assert_eq!(keys.len(), 12);
    }

    #[test]
    fn every_entry_has_the_full_material() {
        for material in all() {
            let name = &material.phrase;
            assert_eq!(&material.forms[0], name);
            assert_eq!(material.examples.len(), 2, "{name}");
            assert!(!material.collocations.is_empty(), "{name}");
            assert!(
                material.pattern.is_some() && material.when.is_some(),
                "{name}"
            );
            assert!(material.not_when.is_some(), "{name}");
            for example in &material.examples {
                assert!(material.uses_a_form(example), "{name}: {example}");
            }
            assert!(
                material
                    .forms
                    .iter()
                    .any(|form| same_sentence(form, &material.gap.answer)),
                "{name}"
            );
            let filled = format!(
                "{}{}{}",
                material.gap.before, material.gap.answer, material.gap.after
            );
            assert!(
                material
                    .examples
                    .iter()
                    .all(|example| !same_sentence(example, &filled)),
                "{name}"
            );
            assert!(material.question.ends_with('?'), "{name}");
            assert!(!material.uses_a_form(&material.question), "{name}");
        }
    }

    #[test]
    fn every_entry_has_a_valid_build_block_that_is_shuffled() {
        for material in all() {
            let name = &material.phrase;
            let raw = RawBuild {
                sentence: material.build_sentence.clone(),
                accepted: material.build_accepted.clone(),
                distractors: material.build_distractors.clone(),
            };
            let checked = build_of(&raw, &material.forms, &material.examples);
            assert_eq!(
                checked.as_ref().map(|build| &build.accepted),
                Some(&material.build_accepted),
                "{name}"
            );
            assert_eq!(
                material.build_accepted[0], material.build_sentence,
                "{name}"
            );
            let words = super::super::material::display_words(&material.build_sentence);
            assert_eq!(
                material.build_words.len(),
                words.len() + material.build_distractors.len(),
                "{name}"
            );
            assert_ne!(material.build_words, words, "{name}");
            assert!(!material.hint.is_empty(), "{name}");
        }
    }
}
