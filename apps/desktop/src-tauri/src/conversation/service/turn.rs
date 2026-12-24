use super::{active_session_mut, SessionStore, State};
use crate::conversation::domain::context_builder::{build_context, ContextInput};
use crate::conversation::domain::interview::InterviewStep;
use crate::conversation::domain::rehearsal::{
    scripted_reply, validate_answer_source, ScriptedReply,
};
use crate::conversation::domain::rules::validate_transcript;
use crate::conversation::domain::{ActiveSession, InputSource, StoredTurn};
use crate::conversation::error::ConversationError;
use crate::conversation::ports::ReplyEngine;
use crate::persistence::TargetKey;
use crate::providers::{
    cancelled_reply, tick_said_phrases, unused_phrase_named, ConversationContext, ConversationTurn,
    InterviewDirective,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

struct PreparedTurn {
    context: ConversationContext,
    cancellation: Arc<AtomicBool>,
    scripted: Option<ScriptedReply>,
    steered: Option<TargetKey>,
}

const STEERING_INTERVAL: usize = 3;

fn interview_step(
    session: &ActiveSession,
    answer: &str,
) -> Result<Option<(InterviewStep, Option<InterviewDirective>)>, ConversationError> {
    let (Some(plan), Some(position)) = (&session.interview, session.interview_position()) else {
        return Ok(None);
    };
    if position.is_finished {
        return Err(ConversationError::InvalidPhaseTransition);
    }
    let step = plan.decide(position, answer);
    Ok(Some((step, plan.directive(position, step))))
}

fn is_steering_turn(answers_so_far: usize) -> bool {
    answers_so_far.is_multiple_of(STEERING_INTERVAL)
}

impl SessionStore {
    pub fn send_turn_with_engine(
        &self,
        session_id: u64,
        transcript: String,
        input_source: InputSource,
        answer_duration_ms: Option<u64>,
        continues_turn: Option<usize>,
        engine: &mut dyn ReplyEngine,
    ) -> Result<ConversationTurn, ConversationError> {
        validate_transcript(&transcript)?;
        let prepared = self.begin_turn(session_id, &transcript, input_source, continues_turn)?;
        let result = match &prepared.scripted {
            Some(scripted) => Ok(scripted.turn()),
            None => engine.generate(&prepared.context, prepared.cancellation.clone()),
        };
        self.complete_turn(
            session_id,
            prepared,
            result,
            input_source,
            answer_duration_ms,
        )
    }

    fn begin_turn(
        &self,
        session_id: u64,
        transcript: &str,
        input_source: InputSource,
        continues_turn: Option<usize>,
    ) -> Result<PreparedTurn, ConversationError> {
        let mut state = self.lock();
        let session = state
            .active
            .as_ref()
            .filter(|session| session.id == session_id)
            .ok_or(ConversationError::InvalidSession)?;
        if session.in_flight {
            return Err(ConversationError::Busy);
        }
        validate_answer_source(session, input_source)?;
        if let Some(sequence) = continues_turn {
            release_cut_off_turn(&mut state, session_id, sequence, transcript)?;
        }
        let session = state
            .active
            .as_ref()
            .ok_or(ConversationError::InvalidSession)?;
        let mut scripted = scripted_reply(session)?;
        let interview = interview_step(session, transcript)?;
        if let (Some((InterviewStep::Close, _)), Some(plan)) = (&interview, &session.interview) {
            scripted = Some(ScriptedReply::interview_closing(plan.closing_line()));
        }
        let directive = interview.and_then(|(_, directive)| directive);
        let steering = if !session.is_mistake_practice
            && session.interview.is_none()
            && session.talk_phrases.is_empty()
            && is_steering_turn(session.turns.len())
        {
            state.database.next_learning_target(
                session_id,
                &session.steered_targets,
                session.steers_to_rule || session.turns.len() >= STEERING_INTERVAL,
            )?
        } else {
            None
        };
        let profile = state.database.get_personal_profile()?.without_name();
        let session = active_session_mut(&mut state, session_id)?;
        session.in_flight = true;
        let correction_allowed = session.allows_correction();
        tick_said_phrases(&mut session.talk_phrases, transcript);
        let talk_phrases = if session.talk_phrases.iter().any(|phrase| !phrase.used) {
            session.talk_phrases.clone()
        } else {
            Vec::new()
        };
        let steered = steering.as_ref().map(|target| target.key);
        let learning_targets = steering.into_iter().map(|target| target.prompt).collect();
        session.reply_cancelled = Arc::new(AtomicBool::new(false));
        let cancellation = session.reply_cancelled.clone();
        let context = build_context(ContextInput {
            opening_question: &session.opening_question,
            prior_turns: &session.turns,
            latest_transcript: transcript,
            learning_targets,
            profile: Some(profile),
            topic: Some(session.topic_label.clone()),
        });
        let context = ConversationContext {
            interview: directive,
            talk_phrases,
            correction_allowed,
            ..context
        };
        Ok(PreparedTurn {
            context,
            cancellation,
            scripted,
            steered,
        })
    }

    fn complete_turn(
        &self,
        session_id: u64,
        prepared: PreparedTurn,
        result: Result<ConversationTurn, crate::providers::ProviderError>,
        input_source: InputSource,
        answer_duration_ms: Option<u64>,
    ) -> Result<ConversationTurn, ConversationError> {
        let mut state = self.lock();
        if prepared.cancellation.load(Ordering::Acquire) {
            return Err(cancelled_reply().into());
        }
        let mut turn = match result {
            Ok(turn) => turn,
            Err(error) => {
                if let Ok(session) = active_session_mut(&mut state, session_id) {
                    session.in_flight = false;
                }
                return Err(error.into());
            }
        };
        let session = active_session_mut(&mut state, session_id)?;
        session.in_flight = false;
        session.steered_targets.extend(prepared.steered);
        let sequence = session.turns.len() + 1;
        let stored = StoredTurn {
            learner: prepared.context.latest_transcript,
            assistant_reply: turn.spoken_reply.clone(),
            assistant_question: turn.question.clone().unwrap_or_default(),
            answered_by: turn.answered_by.clone(),
        };
        state.database.save_turn_with_steering(
            session_id,
            sequence,
            &stored,
            input_source.as_str(),
            (
                turn.reply_time_ms(),
                answer_duration_ms.filter(|_| input_source != InputSource::Text),
            ),
            prepared.steered,
        )?;
        turn.corrected_words = turn
            .corrected_words
            .take()
            .filter(|_| prepared.context.correction_allowed);
        let session = active_session_mut(&mut state, session_id)?;
        session.turns.push(stored);
        if turn.corrected_words.is_some() {
            session.corrected_turn = Some(sequence);
        }
        turn.interview = session.interview_progress();
        turn.phrase_hint = turn
            .phrase_hint
            .take()
            .and_then(|named| unused_phrase_named(&session.talk_phrases, &named));
        turn.phrases = Some(session.talk_phrases.clone()).filter(|phrases| !phrases.is_empty());
        Ok(turn)
    }

    #[cfg(test)]
    pub fn send_turn<F>(
        &self,
        session_id: u64,
        transcript: String,
        generate: F,
    ) -> Result<ConversationTurn, ConversationError>
    where
        F: FnOnce(
            &ConversationContext,
        ) -> Result<ConversationTurn, crate::providers::ProviderError>,
    {
        self.send_turn_with_source(session_id, transcript, InputSource::Voice, None, generate)
    }

    #[cfg(test)]
    pub fn send_turn_with_source<F>(
        &self,
        session_id: u64,
        transcript: String,
        input_source: InputSource,
        answer_duration_ms: Option<u64>,
        generate: F,
    ) -> Result<ConversationTurn, ConversationError>
    where
        F: FnOnce(
            &ConversationContext,
        ) -> Result<ConversationTurn, crate::providers::ProviderError>,
    {
        self.send_turn_cancellable(
            session_id,
            transcript,
            input_source,
            answer_duration_ms,
            |context, _| generate(context),
        )
    }

    #[cfg(test)]
    pub fn send_turn_cancellable<F>(
        &self,
        session_id: u64,
        transcript: String,
        input_source: InputSource,
        answer_duration_ms: Option<u64>,
        generate: F,
    ) -> Result<ConversationTurn, ConversationError>
    where
        F: FnOnce(
            &ConversationContext,
            Arc<AtomicBool>,
        ) -> Result<ConversationTurn, crate::providers::ProviderError>,
    {
        let mut engine = OnceEngine(Some(generate));
        self.send_turn_with_engine(
            session_id,
            transcript,
            input_source,
            answer_duration_ms,
            None,
            &mut engine,
        )
    }

    #[cfg(test)]
    pub fn send_continued_turn<F>(
        &self,
        session_id: u64,
        transcript: String,
        continues_turn: usize,
        generate: F,
    ) -> Result<ConversationTurn, ConversationError>
    where
        F: FnOnce(
            &ConversationContext,
        ) -> Result<ConversationTurn, crate::providers::ProviderError>,
    {
        let mut engine = OnceEngine(Some(|context: &ConversationContext, _| generate(context)));
        self.send_turn_with_engine(
            session_id,
            transcript,
            InputSource::Voice,
            None,
            Some(continues_turn),
            &mut engine,
        )
    }
}

fn release_cut_off_turn(
    state: &mut State,
    session_id: u64,
    sequence: usize,
    joined: &str,
) -> Result<(), ConversationError> {
    let saved = active_session_mut(state, session_id)?.turns.len();
    if sequence == saved + 1 {
        return Ok(());
    }
    if sequence == 0 || sequence != saved {
        return Err(ConversationError::InvalidTranscript);
    }
    let cut_off = active_session_mut(state, session_id)?
        .turns
        .last()
        .map(|turn| turn.learner.clone())
        .ok_or(ConversationError::InvalidTranscript)?;
    let continues_it = joined.trim().starts_with(cut_off.trim());
    if !continues_it || !state.database.is_voice_turn(session_id, sequence)? {
        return Err(ConversationError::InvalidTranscript);
    }
    state.database.delete_turn(session_id, sequence)?;
    active_session_mut(state, session_id)?.turns.pop();
    Ok(())
}

#[cfg(test)]
struct OnceEngine<F>(Option<F>);

#[cfg(test)]
impl<F> ReplyEngine for OnceEngine<F>
where
    F: FnOnce(
        &ConversationContext,
        Arc<AtomicBool>,
    ) -> Result<ConversationTurn, crate::providers::ProviderError>,
{
    fn generate(
        &mut self,
        context: &ConversationContext,
        cancelled: Arc<AtomicBool>,
    ) -> Result<ConversationTurn, crate::providers::ProviderError> {
        match self.0.take() {
            Some(generate) => generate(context, cancelled),
            None => Err(crate::providers::ProviderError::new(
                crate::providers::ProviderErrorCode::Unavailable,
                "The reply engine was already used.",
            )),
        }
    }
}

#[cfg(test)]
mod continuation_tests {
    use super::*;
    use crate::conversation::service::code_of;
    use crate::core::IpcErrorCode;

    fn reply(text: &str) -> ConversationTurn {
        ConversationTurn {
            interview: None,
            spoken_reply: text.into(),
            question: Some("What next?".into()),
            session_phase: "conversation".into(),
            is_complete: false,
            provider_latency_ms: None,
            first_token_ms: None,
            answered_by: None,
            phrase_hint: None,
            phrases: None,
            corrected_words: None,
        }
    }

    #[test]
    fn a_continuation_replaces_the_committed_turn_instead_of_adding_one() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        store
            .send_turn(id, "I went to".into(), |_| Ok(reply("Where?")))
            .unwrap();
        let mut seen = Vec::new();
        store
            .send_continued_turn(id, "I went to the park.".into(), 1, |context| {
                seen.push(context.latest_transcript.clone());
                Ok(reply("Nice."))
            })
            .unwrap();
        let dialogue = store.dialogue(id).unwrap();
        assert_eq!(dialogue.turns.len(), 1);
        assert_eq!(dialogue.turns[0].learner, "I went to the park.");
        assert_eq!(dialogue.turns[0].assistant_reply, "Nice.");
        assert_eq!(seen, ["I went to the park."]);
        assert_eq!(
            store.lock().database.turn_input_sources(id).unwrap().len(),
            1
        );
    }

    #[test]
    fn a_continuation_of_a_cancelled_reply_is_a_plain_new_turn() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        store
            .send_continued_turn(id, "I went to the park.".into(), 1, |_| Ok(reply("Nice.")))
            .unwrap();
        assert_eq!(store.dialogue(id).unwrap().turns.len(), 1);
    }

    #[test]
    fn a_continuation_cannot_replace_an_earlier_turn() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        store
            .send_turn(id, "First answer.".into(), |_| Ok(reply("One.")))
            .unwrap();
        store
            .send_turn(id, "Second answer.".into(), |_| Ok(reply("Two.")))
            .unwrap();
        let error = store
            .send_continued_turn(id, "First answer. And more.".into(), 1, |_| {
                Ok(reply("Three."))
            })
            .unwrap_err();
        assert_eq!(code_of(error), IpcErrorCode::InvalidRequest);
        assert_eq!(store.dialogue(id).unwrap().turns.len(), 2);
    }

    #[test]
    fn a_continuation_must_start_with_the_answer_it_continues() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        store
            .send_turn(id, "I went to".into(), |_| Ok(reply("Where?")))
            .unwrap();
        let error = store
            .send_continued_turn(id, "Something else.".into(), 1, |_| Ok(reply("Nice.")))
            .unwrap_err();
        assert_eq!(code_of(error), IpcErrorCode::InvalidRequest);
        assert_eq!(store.dialogue(id).unwrap().turns.len(), 1);
    }

    #[test]
    fn coaching_sees_one_answer_after_a_continuation() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        store
            .send_turn(id, "I went to".into(), |_| Ok(reply("Where?")))
            .unwrap();
        store
            .send_continued_turn(id, "I went to the park.".into(), 1, |_| Ok(reply("Nice.")))
            .unwrap();
        let waiting = store.coaching_queue(id).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].transcript, "I went to the park.");
    }
}

#[cfg(test)]
mod steering_tests {
    use super::is_steering_turn;

    #[test]
    fn eva_steers_on_the_first_reply_and_then_every_third() {
        let steering: Vec<usize> = (0..10)
            .filter(|answers| is_steering_turn(*answers))
            .collect();

        assert_eq!(steering, [0, 3, 6, 9]);
    }
}

#[cfg(test)]
mod correction_tests {
    use super::*;
    use crate::conversation::domain::{PracticeMode, StartPracticeOptions};

    fn reply(corrected_words: Option<&str>) -> ConversationTurn {
        ConversationTurn {
            interview: None,
            spoken_reply: "I went there too.".into(),
            question: Some("Say it once more?".into()),
            session_phase: "conversation".into(),
            is_complete: false,
            provider_latency_ms: None,
            first_token_ms: None,
            answered_by: None,
            phrase_hint: None,
            phrases: None,
            corrected_words: corrected_words.map(Into::into),
        }
    }

    fn send(
        store: &SessionStore,
        id: u64,
        corrected_words: Option<&str>,
    ) -> (bool, Option<String>) {
        let mut allowed = false;
        let turn = store
            .send_turn(id, "I have went there.".into(), |context| {
                allowed = context.correction_allowed;
                Ok(reply(corrected_words))
            })
            .unwrap();
        (allowed, turn.corrected_words)
    }

    #[test]
    fn a_voice_talk_never_corrects_twice_in_a_row() {
        let store = SessionStore::default();
        let id = store.start().unwrap().session_id;
        assert_eq!(
            send(&store, id, Some("I went")),
            (true, Some("I went".into()))
        );
        assert_eq!(send(&store, id, Some("I went")), (false, None));
        assert_eq!(send(&store, id, None), (true, None));
        assert_eq!(send(&store, id, None), (true, None));
    }

    #[test]
    fn typed_practice_and_interviews_never_allow_a_correction() {
        for options in [
            StartPracticeOptions {
                practice_mode: Some(PracticeMode::TextChat),
                ..Default::default()
            },
            StartPracticeOptions {
                topic_id: Some(
                    crate::conversation::domain::topics::TOPIC_JOB_INTERVIEW_BEHAVIOURAL.into(),
                ),
                mock_interview: true,
                ..Default::default()
            },
        ] {
            let store = SessionStore::default();
            let id = store
                .start_practice_session(Some(options))
                .unwrap()
                .session_id;
            let mut allowed = true;
            let turn = store
                .send_turn_with_source(
                    id,
                    "I have went there.".into(),
                    InputSource::Text,
                    None,
                    |context| {
                        allowed = context.correction_allowed;
                        Ok(reply(Some("I went")))
                    },
                )
                .unwrap();
            assert!(!allowed);
            assert_eq!(turn.corrected_words, None);
        }
    }
}
