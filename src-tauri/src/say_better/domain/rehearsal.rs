use super::selection::Candidate;
use super::view::RehearsalCard;

pub const REHEARSAL_SIZE: usize = 3;
pub const RECENT_DAYS: i64 = 14;
pub const FIRST_PASS: u8 = 1;
pub const LAST_PASS: u8 = 3;

pub fn is_known_pass(pass: u8) -> bool {
    (FIRST_PASS..=LAST_PASS).contains(&pass)
}

pub fn pick_for_session(candidates: Vec<Candidate>) -> Vec<Candidate> {
    let mut checkable: Vec<Candidate> = candidates
        .into_iter()
        .filter(Candidate::is_checkable)
        .collect();
    checkable.sort_by_key(|candidate| {
        (
            std::cmp::Reverse(candidate.findings()),
            candidate.session_id,
            candidate.sequence,
        )
    });
    checkable.truncate(REHEARSAL_SIZE);
    checkable
}

pub fn pick_recent(candidates: Vec<Candidate>, today: i64) -> Vec<Candidate> {
    let mut checkable: Vec<Candidate> = candidates
        .into_iter()
        .filter(Candidate::is_checkable)
        .collect();
    checkable.sort_by_key(|candidate| {
        (
            !candidate.is_due(today),
            std::cmp::Reverse(candidate.findings()),
            std::cmp::Reverse(candidate.session_id),
            candidate.sequence,
        )
    });
    checkable.truncate(REHEARSAL_SIZE);
    checkable
}

pub fn card_of(candidate: Candidate) -> RehearsalCard {
    RehearsalCard {
        session_id: candidate.session_id,
        sequence: u32::try_from(candidate.sequence).unwrap_or(u32::MAX),
        phrases: candidate.phrases_to_check(),
        better: candidate.feedback.b2_rewrite.trim().to_string(),
        question: candidate.question,
        said: candidate.said,
    }
}
