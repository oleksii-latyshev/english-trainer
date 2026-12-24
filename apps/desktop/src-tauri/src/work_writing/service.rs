use super::{
    domain::{
        check_prompt, check_spoken_part, parse_feedback, situation_for, validate_draft,
        SpokenPartCheck, WorkFeedback, WorkKind, WorkSituation, SCHEMA,
    },
    error::WorkWritingError,
    ports::{FeedbackModel, WorkStore},
};
use std::sync::Arc;

#[derive(Clone)]
pub struct WorkWritingService {
    store: Arc<dyn WorkStore>,
    model: Arc<dyn FeedbackModel>,
}

impl WorkWritingService {
    pub fn new(store: impl WorkStore + 'static, model: impl FeedbackModel + 'static) -> Self {
        Self {
            store: Arc::new(store),
            model: Arc::new(model),
        }
    }

    pub fn situation(&self, kind: WorkKind, offset: u32) -> WorkSituation {
        situation_for(kind, offset, &self.store.profile())
    }

    pub fn check_message(
        &self,
        situation: &WorkSituation,
        draft: &str,
    ) -> Result<WorkFeedback, WorkWritingError> {
        let draft = validate_draft(draft)?;
        let payload = self
            .model
            .review(&check_prompt(situation, &draft), SCHEMA)?;
        let reviewed = parse_feedback(payload, &draft).ok_or(WorkWritingError::CheckFailed)?;
        Ok(WorkFeedback::assemble(&draft, reviewed))
    }

    pub fn check_spoken_part(&self, part: &str, transcript: &str) -> SpokenPartCheck {
        check_spoken_part(part, transcript)
    }
}

#[cfg(test)]
mod tests {
    use super::super::domain::WorkProfile;
    use super::*;
    use serde_json::{json, Value};
    use std::sync::Mutex;

    struct FakeStore;

    impl WorkStore for FakeStore {
        fn profile(&self) -> WorkProfile {
            WorkProfile {
                role: "Developer".into(),
                stack: "Go".into(),
            }
        }
    }

    struct FakeModel {
        reply: Result<Value, WorkWritingError>,
        prompts: Arc<Mutex<Vec<String>>>,
    }

    impl FeedbackModel for FakeModel {
        fn review(&self, prompt: &str, _schema: &str) -> Result<Value, WorkWritingError> {
            self.prompts.lock().unwrap().push(prompt.to_string());
            self.reply.clone()
        }
    }

    fn reply() -> Value {
        let dimension = json!({"ok": true, "note": "Fine."});
        json!({
            "improved": "I will fix the test tomorrow.",
            "dimensions": {
                "correctness": dimension, "tone": dimension,
                "concision": dimension, "phrasing": dimension
            },
            "fixes": []
        })
    }

    fn service(
        reply: Result<Value, WorkWritingError>,
    ) -> (WorkWritingService, Arc<Mutex<Vec<String>>>) {
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let model = FakeModel {
            reply,
            prompts: prompts.clone(),
        };
        (WorkWritingService::new(FakeStore, model), prompts)
    }

    #[test]
    fn a_short_draft_never_reaches_the_model() {
        let (service, prompts) = service(Ok(reply()));
        let situation = service.situation(WorkKind::SlackReply, 0);
        let result = service.check_message(&situation, "ok sure");
        assert_eq!(result, Err(WorkWritingError::DraftTooShort));
        assert!(prompts.lock().unwrap().is_empty());
    }

    #[test]
    fn a_valid_draft_returns_feedback_with_diff_and_parts() {
        let (service, prompts) = service(Ok(reply()));
        let situation = service.situation(WorkKind::SlackReply, 0);
        let feedback = service
            .check_message(&situation, "I will fix test tomorrow.")
            .unwrap();
        assert_eq!(feedback.parts, ["I will fix the test tomorrow."]);
        assert!(!feedback.diff.is_empty());
        assert_eq!(prompts.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_model_failure_or_a_bad_reply_is_a_failed_check() {
        let situation = service(Ok(reply())).0.situation(WorkKind::Standup, 0);
        let (failing, _) = service(Err(WorkWritingError::CheckFailed));
        assert_eq!(
            failing.check_message(&situation, "I will fix test tomorrow."),
            Err(WorkWritingError::CheckFailed)
        );
        let (garbled, _) = service(Ok(json!({"improved": "x"})));
        assert_eq!(
            garbled.check_message(&situation, "I will fix test tomorrow."),
            Err(WorkWritingError::CheckFailed)
        );
    }

    #[test]
    fn the_situation_uses_the_stored_profile() {
        let (service, _) = service(Ok(reply()));
        assert!(service
            .situation(WorkKind::SlackReply, 1)
            .message
            .contains("Go migration"));
    }
}
