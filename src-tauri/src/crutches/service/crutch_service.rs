use crate::crutches::domain::card::build_card;
use crate::crutches::domain::counting::{
    example_in, find_candidates, uses_in_answers, words_in_answers, Candidate, ConversationText,
};
use crate::crutches::domain::prompt::JudgeRequest;
use crate::crutches::domain::target::{completed_at, pick_target, target_for, RECENT};
use crate::crutches::domain::verdict::{validate, Verdict};
use crate::crutches::domain::view::CrutchCard;
use crate::crutches::error::CrutchError;
use crate::crutches::ports::{CrutchJudge, CrutchStore, NewTarget};
use std::sync::Arc;

pub const MAX_JUDGED_PER_CALL: usize = 12;

#[derive(Clone)]
pub struct CrutchService {
    store: Arc<dyn CrutchStore>,
    judge: Arc<dyn CrutchJudge>,
    now_ms: fn() -> i64,
}

impl CrutchService {
    pub fn new(
        store: Arc<dyn CrutchStore>,
        judge: Arc<dyn CrutchJudge>,
        now_ms: fn() -> i64,
    ) -> Self {
        Self {
            store,
            judge,
            now_ms,
        }
    }

    pub fn refresh(&self) -> Result<Option<u64>, CrutchError> {
        let conversations = self.store.conversations(u64::MAX)?;
        let Some(latest) = conversations.last().map(|last| last.session_id) else {
            return Ok(None);
        };
        let candidates = find_candidates(&conversations);
        let verdicts = self.with_new_verdicts(&conversations, &candidates)?;
        let targets = self.store.targets()?;
        let now = (self.now_ms)();
        let mut is_changed = false;
        let mut has_active = false;
        if let Some(active) = targets.iter().find(|target| target.done_at.is_none()) {
            let after_start: Vec<(u64, u32, usize)> = conversations
                .iter()
                .filter(|conversation| conversation.session_id > active.from_session_id)
                .map(|conversation| {
                    (
                        conversation.session_id,
                        uses_in_answers(&conversation.answers, &active.phrase),
                        words_in_answers(&conversation.answers),
                    )
                })
                .collect();
            match completed_at(&after_start) {
                Some(done_session_id) => {
                    self.store
                        .complete_target(active.id, done_session_id, now)?;
                    is_changed = true;
                }
                None => has_active = true,
            }
        }
        if !has_active {
            let already: Vec<String> = targets.iter().map(|target| target.phrase.clone()).collect();
            let recent = &conversations[conversations.len().saturating_sub(RECENT)..];
            if let Some(phrase) = pick_target(&candidates, &verdicts, &already, recent) {
                if let Some(new_target) = new_target(&phrase, latest, &conversations, &verdicts) {
                    self.store.start_target(&new_target, now)?;
                    is_changed = true;
                }
            }
        }
        Ok(is_changed.then_some(latest))
    }

    pub fn card(&self, session_id: u64) -> Result<Option<CrutchCard>, CrutchError> {
        let conversations = self.store.conversations(session_id)?;
        if conversations.last().map(|last| last.session_id) != Some(session_id) {
            return Ok(None);
        }
        let targets = self.store.targets()?;
        let Some(target) = target_for(&targets, session_id) else {
            return Ok(None);
        };
        let verdicts = self.store.verdicts()?;
        let Some(verdict) = verdicts
            .iter()
            .find(|verdict| verdict.phrase == target.phrase)
        else {
            return Ok(None);
        };
        Ok(build_card(target, verdict, &conversations))
    }

    fn with_new_verdicts(
        &self,
        conversations: &[ConversationText],
        candidates: &[Candidate],
    ) -> Result<Vec<Verdict>, CrutchError> {
        let mut verdicts = self.store.verdicts()?;
        let requests: Vec<JudgeRequest> = candidates
            .iter()
            .filter(|candidate| {
                verdicts
                    .iter()
                    .all(|verdict| verdict.phrase != candidate.phrase)
            })
            .filter_map(|candidate| {
                let sentence = conversations
                    .iter()
                    .rev()
                    .find_map(|conversation| example_in(&conversation.answers, &candidate.phrase))?
                    .sentence();
                Some(JudgeRequest {
                    phrase: candidate.phrase.clone(),
                    example: sentence,
                })
            })
            .take(MAX_JUDGED_PER_CALL)
            .collect();
        if requests.is_empty() {
            return Ok(verdicts);
        }
        let asked: Vec<String> = requests
            .iter()
            .map(|request| request.phrase.clone())
            .collect();
        let native_language = self.store.native_language()?;
        match self.judge.judge(&requests, &native_language) {
            Ok(raw) => {
                let fresh = validate(&asked, raw, &native_language);
                self.store.save_verdicts(&fresh, (self.now_ms)())?;
                verdicts.extend(fresh);
            }
            Err(error) => crate::diagnostics::log(
                "crutches",
                format_args!("Could not judge crutch phrases: {error}"),
            ),
        }
        Ok(verdicts)
    }
}

fn new_target(
    phrase: &str,
    from_session_id: u64,
    conversations: &[ConversationText],
    verdicts: &[Verdict],
) -> Option<NewTarget> {
    let verdict = verdicts.iter().find(|verdict| verdict.phrase == phrase)?;
    let replacement = verdict.replacements.first()?;
    let example = conversations
        .iter()
        .rev()
        .find_map(|conversation| example_in(&conversation.answers, phrase));
    let (original_example, corrected_example) = match example {
        Some(example) => (example.sentence(), example.with(replacement)),
        None => (phrase.to_string(), replacement.clone()),
    };
    Some(NewTarget {
        phrase: phrase.to_string(),
        from_session_id,
        original_example,
        corrected_example,
        explanation: verdict.why.clone(),
    })
}
