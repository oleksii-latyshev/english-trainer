use super::counting::{example_in, uses_in_answers, words_in_answers, ConversationText};
use super::target::{calm_streak, is_calm_use, TargetRecord, CALM_NEEDED, RECENT};
use super::verdict::Verdict;
use super::view::{CrutchCard, CrutchExample};

pub fn build_card(
    target: &TargetRecord,
    verdict: &Verdict,
    conversations: &[ConversationText],
) -> Option<CrutchCard> {
    let current = conversations.last()?;
    let uses: Vec<u32> = conversations
        .iter()
        .map(|conversation| uses_in_answers(&conversation.answers, &target.phrase))
        .collect();
    let in_session = uses.last().copied().unwrap_or(0);
    let replacement = verdict.replacements.first()?;
    let example = example_in(&current.answers, &target.phrase).map(|example| CrutchExample {
        replacement: replacement.clone(),
        before: example.before,
        said_phrase: example.said_phrase,
        after: example.after,
    });
    let counts_after_start: Vec<(u32, usize)> = conversations
        .iter()
        .zip(&uses)
        .filter(|(conversation, _)| conversation.session_id > target.from_session_id)
        .map(|(conversation, uses)| (*uses, words_in_answers(&conversation.answers)))
        .collect();
    let is_done = target.done_session_id == Some(current.session_id);
    Some(CrutchCard {
        phrase: target.phrase.clone(),
        why: verdict.why.clone(),
        calque: verdict.calque.clone(),
        replacements: verdict.replacements.clone(),
        in_session,
        trend: uses[uses.len().saturating_sub(RECENT)..].to_vec(),
        example,
        calm_conversations: if is_done {
            CALM_NEEDED
        } else {
            calm_streak(&counts_after_start, is_calm_use)
        },
        calm_needed: CALM_NEEDED,
        is_done,
        since: target.since.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(from: u64, done: Option<u64>) -> TargetRecord {
        TargetRecord {
            id: 1,
            phrase: "a little bit".into(),
            mistake_id: Some(4),
            from_session_id: from,
            since: "2026-12-01".into(),
            done_session_id: done,
            done_at: done.map(|_| 1),
        }
    }

    fn verdict() -> Verdict {
        Verdict {
            phrase: "a little bit".into(),
            is_crutch: true,
            why: "It sounds unsure.".into(),
            situation: "describing a feeling".into(),
            replacements: vec!["slightly".into(), "somewhat".into()],
            calque: None,
        }
    }

    fn talk(id: u64, uses: usize, words: usize) -> ConversationText {
        let mut answers = vec!["I am a little bit tired today.".to_string(); uses];
        let used: usize = answers.iter().map(|answer| answer.split(' ').count()).sum();
        answers.push(vec!["filler"; words.saturating_sub(used)].join(" "));
        ConversationText {
            session_id: id,
            answers,
        }
    }

    #[test]
    fn the_card_shows_today_the_last_five_conversations_and_the_own_sentence() {
        let conversations: Vec<ConversationText> = [(1, 6), (2, 5), (3, 4), (4, 3), (5, 2), (6, 3)]
            .iter()
            .map(|&(id, uses)| talk(id, uses, 60))
            .collect();

        let card = build_card(&target(1, None), &verdict(), &conversations).unwrap();

        assert_eq!(card.phrase, "a little bit");
        assert_eq!(card.in_session, 3);
        assert_eq!(card.trend, [5, 4, 3, 2, 3]);
        assert_eq!(card.replacements, ["slightly", "somewhat"]);
        assert_eq!(card.why, "It sounds unsure.");
        assert_eq!(card.since, "2026-12-01");
        let example = card.example.unwrap();
        assert_eq!(example.before, "I am ");
        assert_eq!(example.said_phrase, "a little bit");
        assert_eq!(example.replacement, "slightly");
        assert_eq!(example.after, " tired today");
        assert_eq!(card.calm_conversations, 0);
        assert_eq!(card.calm_needed, 3);
        assert!(!card.is_done);
    }

    #[test]
    fn a_conversation_without_the_phrase_has_zero_uses_and_no_example() {
        let conversations = [talk(1, 3, 60), talk(2, 0, 60)];

        let card = build_card(&target(1, None), &verdict(), &conversations).unwrap();

        assert_eq!(card.in_session, 0);
        assert_eq!(card.trend, [3, 0]);
        assert!(card.example.is_none());
        assert_eq!(card.calm_conversations, 1);
    }

    #[test]
    fn the_calm_streak_counts_only_conversations_after_the_target_was_chosen() {
        let conversations = [
            talk(1, 0, 60),
            talk(2, 0, 60),
            talk(3, 1, 60),
            talk(4, 0, 60),
        ];

        let card = build_card(&target(2, None), &verdict(), &conversations).unwrap();

        assert_eq!(card.calm_conversations, 2);
    }

    #[test]
    fn the_conversation_that_completed_the_target_is_done_with_a_full_streak() {
        let conversations = [
            talk(1, 4, 60),
            talk(2, 0, 60),
            talk(3, 1, 60),
            talk(4, 0, 60),
        ];

        let card = build_card(&target(1, Some(4)), &verdict(), &conversations).unwrap();

        assert!(card.is_done);
        assert_eq!(card.calm_conversations, 3);
    }

    #[test]
    fn a_short_conversation_does_not_break_the_streak() {
        let conversations = [talk(1, 4, 60), talk(2, 0, 60), talk(3, 5, 20)];

        let card = build_card(&target(1, None), &verdict(), &conversations).unwrap();

        assert_eq!(card.calm_conversations, 1);
    }

    #[test]
    fn a_trend_shorter_than_five_lists_every_conversation() {
        let card = build_card(&target(1, None), &verdict(), &[talk(1, 2, 60)]).unwrap();

        assert_eq!(card.trend, [2]);
    }

    #[test]
    fn no_conversations_give_no_card() {
        assert!(build_card(&target(1, None), &verdict(), &[]).is_none());
    }
}
