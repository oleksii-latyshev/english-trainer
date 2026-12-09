use super::counting::{uses_in_answers, words_in_answers, ConversationText};
use super::target::{calm_streak, TargetRecord, CALM_NEEDED, RECENT};
use super::view::ConnectorCard;

pub const CONNECTOR_AIM: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connector {
    pub word: &'static str,
    pub why: &'static str,
    pub example: &'static str,
}

pub const CONNECTORS: [Connector; 8] = [
    Connector {
        word: "however",
        why: "It sets one idea against another, so your answer shows both sides instead of a list of facts.",
        example: "I like working from home. However, I miss talking to my team.",
    },
    Connector {
        word: "instead",
        why: "It says what you chose or did in place of the obvious thing.",
        example: "I did not take the bus. I walked instead.",
    },
    Connector {
        word: "which",
        why: "It adds a comment to the end of a sentence, so you do not have to start a new one.",
        example: "We shipped on Friday, which surprised everyone.",
    },
    Connector {
        word: "although",
        why: "It lets you admit a small problem and still make your main point.",
        example: "Although it was hard, I enjoyed the project.",
    },
    Connector {
        word: "unless",
        why: "It names the one condition that would change your plan.",
        example: "I will finish today unless something urgent comes up.",
    },
    Connector {
        word: "whereas",
        why: "It puts two things side by side to show how they differ.",
        example: "My brother loves the city, whereas I prefer the countryside.",
    },
    Connector {
        word: "on the other hand",
        why: "It introduces the opposite view after you have given one side.",
        example: "The office is close. On the other hand, the rent is high.",
    },
    Connector {
        word: "as a result",
        why: "It shows that one thing led to the next, so your story has a cause and an effect.",
        example: "I slept badly. As a result, I was late for work.",
    },
];

pub fn pick_connector(
    already_targeted: &[String],
    recent: &[ConversationText],
) -> Option<&'static Connector> {
    let mut best: Option<(u32, &'static Connector)> = None;
    for connector in &CONNECTORS {
        if already_targeted.iter().any(|word| word == connector.word) {
            continue;
        }
        let uses: u32 = recent
            .iter()
            .map(|conversation| uses_in_answers(&conversation.answers, connector.word))
            .sum();
        if best.is_none_or(|(fewest, _)| uses < fewest) {
            best = Some((uses, connector));
        }
    }
    best.map(|(_, connector)| connector)
}

pub fn is_connector_hit(uses: u32) -> bool {
    uses >= CONNECTOR_AIM
}

pub fn build_connector_card(
    target: &TargetRecord,
    connector: &Connector,
    conversations: &[ConversationText],
) -> Option<ConnectorCard> {
    let current = conversations.last()?;
    let uses: Vec<u32> = conversations
        .iter()
        .map(|conversation| uses_in_answers(&conversation.answers, &target.phrase))
        .collect();
    let counts_after_start: Vec<(u32, usize)> = conversations
        .iter()
        .zip(&uses)
        .filter(|(conversation, _)| conversation.session_id > target.from_session_id)
        .map(|(conversation, uses)| (*uses, words_in_answers(&conversation.answers)))
        .collect();
    let is_done = target.done_session_id == Some(current.session_id);
    Some(ConnectorCard {
        word: connector.word.to_string(),
        why: connector.why.to_string(),
        example: connector.example.to_string(),
        in_session: uses.last().copied().unwrap_or(0),
        aim: CONNECTOR_AIM,
        trend: uses[uses.len().saturating_sub(RECENT)..].to_vec(),
        streak: if is_done {
            CALM_NEEDED
        } else {
            calm_streak(&counts_after_start, is_connector_hit)
        },
        needed: CALM_NEEDED,
        is_done,
        since: target.since.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(id: u64, answers: &[&str]) -> ConversationText {
        ConversationText {
            session_id: id,
            answers: answers.iter().map(|answer| (*answer).to_string()).collect(),
        }
    }

    fn talk(id: u64, word: &str, uses: usize, words: usize) -> ConversationText {
        let mut answers = vec![format!("It was fine, {word} I left."); uses];
        let used: usize = answers.iter().map(|answer| answer.split(' ').count()).sum();
        answers.push(vec!["filler"; words.saturating_sub(used)].join(" "));
        ConversationText {
            session_id: id,
            answers,
        }
    }

    fn target(word: &str, from: u64, done: Option<u64>) -> TargetRecord {
        TargetRecord {
            id: 1,
            phrase: word.into(),
            mistake_id: None,
            from_session_id: from,
            since: "2026-12-01".into(),
            done_session_id: done,
            done_at: done.map(|_| 1),
        }
    }

    #[test]
    fn the_first_connector_is_picked_when_nothing_was_said() {
        assert_eq!(pick_connector(&[], &[]).unwrap().word, "however");
    }

    #[test]
    fn the_connector_used_least_wins_and_ties_follow_the_list_order() {
        let recent = [said(
            1,
            &["However, I agree. Instead I left", "although it rained"],
        )];

        assert_eq!(pick_connector(&[], &recent).unwrap().word, "which");
    }

    #[test]
    fn punctuation_and_capitals_still_count_a_use() {
        let recent = [said(
            1,
            &[
                "However, it works",
                "however it fails",
                "I stayed. Instead, I left.",
                "Although it rained, unless it stops, whereas he ran.",
                "On the other hand, as a result of that.",
            ],
        )];

        assert_eq!(pick_connector(&[], &recent).unwrap().word, "which");
        assert_eq!(uses_in_answers(&recent[0].answers, "however"), 2);
    }

    #[test]
    fn which_is_counted_as_a_whole_word_only() {
        let recent = [said(1, &["whichever one", "somewhich"])];

        assert_eq!(uses_in_answers(&recent[0].answers, "which"), 0);
    }

    #[test]
    fn connectors_that_were_targeted_before_are_skipped() {
        let already = vec!["however".to_string(), "instead".to_string()];

        assert_eq!(pick_connector(&already, &[]).unwrap().word, "which");
    }

    #[test]
    fn no_connector_is_left_when_all_were_targeted() {
        let all: Vec<String> = CONNECTORS.iter().map(|c| c.word.to_string()).collect();

        assert!(pick_connector(&all, &[]).is_none());
    }

    #[test]
    fn a_connector_used_often_loses_to_the_ones_not_used() {
        let recent = [said(1, &["however however however"])];

        assert_eq!(pick_connector(&[], &recent).unwrap().word, "instead");
    }

    #[test]
    fn the_card_shows_today_the_trend_and_the_streak_of_two_use_conversations() {
        let conversations = [
            talk(1, "however", 0, 60),
            talk(2, "however", 2, 60),
            talk(3, "however", 1, 60),
            talk(4, "however", 3, 60),
        ];

        let card =
            build_connector_card(&target("however", 1, None), &CONNECTORS[0], &conversations)
                .unwrap();

        assert_eq!(card.word, "however");
        assert_eq!(card.in_session, 3);
        assert_eq!(card.aim, 2);
        assert_eq!(card.trend, [0, 2, 1, 3]);
        assert_eq!(card.streak, 1);
        assert_eq!(card.needed, 3);
        assert!(!card.is_done);
        assert_eq!(card.since, "2026-12-01");
        assert_eq!(card.example, CONNECTORS[0].example);
    }

    #[test]
    fn the_conversation_that_completed_the_target_has_a_full_streak() {
        let conversations = [
            talk(1, "however", 0, 60),
            talk(2, "however", 2, 60),
            talk(3, "however", 2, 60),
            talk(4, "however", 2, 60),
        ];

        let card = build_connector_card(
            &target("however", 1, Some(4)),
            &CONNECTORS[0],
            &conversations,
        )
        .unwrap();

        assert!(card.is_done);
        assert_eq!(card.streak, 3);
    }

    #[test]
    fn no_conversations_give_no_connector_card() {
        assert!(build_connector_card(&target("however", 1, None), &CONNECTORS[0], &[]).is_none());
    }
}
