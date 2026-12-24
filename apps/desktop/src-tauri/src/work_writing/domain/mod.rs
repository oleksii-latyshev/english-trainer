mod feedback;
mod kind;
mod parts;
mod situations;
mod spoken;

pub use feedback::{check_prompt, parse_feedback, validate_draft, WorkFeedback, SCHEMA};
pub use kind::WorkKind;
pub use situations::{situation_for, WorkProfile, WorkSituation};
pub use spoken::{check_spoken_part, SpokenPartCheck};
