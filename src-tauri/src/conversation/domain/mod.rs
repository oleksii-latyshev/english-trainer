mod coaching;
pub(crate) mod context_builder;
mod debrief;
pub(crate) mod interview;
pub(crate) mod rehearsal;
mod retry_check;
pub(crate) mod role_play;
pub(crate) mod rules;
mod scaffold;
mod session;
pub(crate) mod topics;
mod wrapup;

pub use coaching::{CoachingFailure, TurnCoaching};
pub use debrief::{pick_debrief_words, DebriefWin, DebriefWord};
pub use retry_check::compare_attempts;
pub use scaffold::question_scaffold;
pub use session::{
    ActiveSession, FinishedPracticeSession, InputSource, PracticeDialogue, PracticeSession,
    StoredTurn,
};
pub use topics::{PracticeMode, PracticePhase, StartPracticeOptions};
pub use wrapup::{FinishedSessionItem, FinishedSessionPage, RecurringMistake};
