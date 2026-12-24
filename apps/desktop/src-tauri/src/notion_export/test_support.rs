use super::domain::{EntryStatus, MistakeExport, TalkExport};

pub fn a_mistake(normalized_key: &str) -> MistakeExport {
    MistakeExport {
        normalized_key: normalized_key.into(),
        said: "He go.".into(),
        better: "He goes.".into(),
        why: "Third person takes -s.".into(),
        question: "What does he do?".into(),
        answer: "He go.".into(),
        rule_title: None,
        category: "Grammar".into(),
        status: EntryStatus::New,
        step: 1,
        times_seen: 1,
        last_seen: Some("2026-12-24".into()),
        next_review: Some("2026-12-25".into()),
        session_id: Some(1),
    }
}

pub fn a_talk(session_id: u64) -> TalkExport {
    TalkExport {
        session_id,
        topic: "Daily life".into(),
        date: "2026-12-24".into(),
        mode: "Voice",
        minutes: 3.5,
        words_per_minute: Some(90),
        answers: 4,
        corrections: vec![("He go".into(), "He goes".into())],
    }
}
