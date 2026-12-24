use super::domain::check_prompt::{CheckRequest, Verdict};
use super::domain::fix_yesterday::{FixAttempt, FixCandidate, FixEntry, SaidAloud, SettledFix};
use super::domain::ladder::{Progress, ScheduleUpdate};
use super::domain::lesson::{
    Lesson, LessonBatchRequest, LessonRequest, RawLessonBatch, RuleCardContent,
};
use super::domain::lock_in::{LadderMove, LockInCandidate, LockInItem, LockInRecord};
use super::domain::practice::{
    AttemptOutcome, AttemptRecord, Candidate, CheckedBy, InputKind, RunItem, RunKind, RunRecord,
};
use super::domain::rules::RuleKey;
use super::domain::view::{MistakeDetail, MistakeGroups, RuleCardView};
use super::error::{CheckError, LessonProviderError, MistakesError};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LessonOutcome {
    pub lessons: Vec<(u64, Lesson)>,
    pub cards: Vec<RuleCardContent>,
    pub failed: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavedOutcome {
    pub lessons_ready: usize,
    pub relapses: usize,
}

pub trait LessonStore: Send + Sync {
    fn pending(&self, limit: usize) -> Result<Vec<LessonRequest>, MistakesError>;
    fn missing_card_keys(&self) -> Result<Vec<RuleKey>, MistakesError>;
    fn native_language(&self) -> Result<String, MistakesError>;
    fn save(&self, outcome: &LessonOutcome, now_ms: i64) -> Result<SavedOutcome, MistakesError>;
}

pub trait MistakeStore: Send + Sync {
    fn groups(&self, now_ms: i64) -> Result<MistakeGroups, MistakesError>;
    fn mistake(&self, id: u64, now_ms: i64) -> Result<Option<MistakeDetail>, MistakesError>;
    fn rule_card(&self, rule: RuleKey) -> Result<RuleCardView, MistakesError>;
    fn archive(&self, id: u64) -> Result<bool, MistakesError>;
    fn reset_failed_lesson(&self, id: u64) -> Result<bool, MistakesError>;
}

pub trait LessonProvider: Send + Sync {
    fn prepare(&self, request: &LessonBatchRequest) -> Result<RawLessonBatch, LessonProviderError>;
}

pub trait MistakesNotifier: Send + Sync {
    fn updated(&self, lessons_ready: usize);
}

pub trait LessonKick: Send + Sync {
    fn kick(&self);
}

pub trait Clock: Send + Sync {
    fn now_ms(&self) -> i64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunTarget {
    Due,
    One(u64),
    Rule(RuleKey),
}

impl RunTarget {
    pub fn kind(self) -> RunKind {
        match self {
            Self::Due => RunKind::Due,
            Self::One(_) => RunKind::One,
            Self::Rule(_) => RunKind::Rule,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAttempt {
    pub mistake_id: u64,
    pub run_id: u64,
    pub step: u8,
    pub input: InputKind,
    pub answer: String,
    pub outcome: AttemptOutcome,
    pub checked_by: CheckedBy,
    pub note: String,
    pub created_at: i64,
}

pub type RunPlanner<'a> = &'a dyn Fn(Vec<Candidate>) -> Vec<RunItem>;

pub trait PracticeStore: Send + Sync {
    fn start_run(
        &self,
        target: RunTarget,
        now_ms: i64,
        plan: RunPlanner<'_>,
    ) -> Result<Option<RunRecord>, MistakesError>;
    fn run(&self, run_id: u64) -> Result<Option<RunRecord>, MistakesError>;
    fn progress(&self, mistake_id: u64) -> Result<Option<Progress>, MistakesError>;
    fn record(
        &self,
        attempt: &NewAttempt,
        update: Option<(u64, ScheduleUpdate)>,
    ) -> Result<u64, MistakesError>;
    fn attempt(&self, attempt_id: u64) -> Result<Option<AttemptRecord>, MistakesError>;
    fn begin_check(&self, attempt_id: u64) -> Result<bool, MistakesError>;
    fn resolve(
        &self,
        attempt_id: u64,
        outcome: AttemptOutcome,
        note: &str,
        update: Option<(u64, ScheduleUpdate)>,
    ) -> Result<bool, MistakesError>;
    fn finish_run(&self, run_id: u64, now_ms: i64) -> Result<bool, MistakesError>;
    fn utc_offset_ms(&self, at_ms: i64) -> Result<i64, MistakesError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockInCandidates {
    pub candidates: Vec<LockInCandidate>,
    pub relapsed: Vec<RuleKey>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewLockInAttempt {
    pub lock_in_id: u64,
    pub round: u8,
    pub mistake_id: u64,
    pub try_number: u8,
    pub input: Option<InputKind>,
    pub answer: String,
    pub passed: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredSelfFix {
    pub mistake_id: u64,
    pub input: Option<InputKind>,
    pub answer: String,
    pub passed: bool,
    pub new_step: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewSelfFix {
    pub session_id: u64,
    pub sequence: i64,
    pub mistake_id: u64,
    pub input: Option<InputKind>,
    pub answer: String,
    pub passed: bool,
    pub new_step: Option<u8>,
    pub created_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockInFinish {
    pub finished_at: i64,
    pub moves: Vec<LadderMove>,
}

pub trait LockInStore: Send + Sync {
    fn candidates(&self, session_id: u64) -> Result<LockInCandidates, MistakesError>;
    fn lock_in_of(&self, session_id: u64) -> Result<Option<LockInRecord>, MistakesError>;
    fn lock_in(&self, lock_in_id: u64) -> Result<Option<LockInRecord>, MistakesError>;
    fn create_lock_in(
        &self,
        session_id: u64,
        items: &[LockInItem],
        now_ms: i64,
    ) -> Result<LockInRecord, MistakesError>;
    fn record_attempt(
        &self,
        attempt: &NewLockInAttempt,
        finish: Option<&LockInFinish>,
    ) -> Result<(), MistakesError>;
    fn ladder_progress(&self, mistake_id: u64) -> Result<Option<Progress>, MistakesError>;
    fn local_offset_ms(&self, at_ms: i64) -> Result<i64, MistakesError>;
    fn self_fix(
        &self,
        session_id: u64,
        sequence: i64,
    ) -> Result<Option<StoredSelfFix>, MistakesError>;
    fn save_self_fix(
        &self,
        fix: &NewSelfFix,
        update: Option<ScheduleUpdate>,
    ) -> Result<bool, MistakesError>;
}

pub trait FixYesterdayStore: Send + Sync {
    fn today(&self) -> Result<String, MistakesError>;
    fn fix_candidates(&self, day: &str, now_ms: i64) -> Result<Vec<FixCandidate>, MistakesError>;
    fn fix_entries(&self, day: &str) -> Result<Vec<FixEntry>, MistakesError>;
    fn create_fix_entries(
        &self,
        day: &str,
        items: &[LockInItem],
        now_ms: i64,
    ) -> Result<Vec<FixEntry>, MistakesError>;
    fn save_fix(
        &self,
        day: &str,
        entry: &FixEntry,
        fix: &FixAttempt,
        update: Option<ScheduleUpdate>,
        now_ms: i64,
    ) -> Result<bool, MistakesError>;
    fn settle_fix(
        &self,
        day: &str,
        entry: &FixEntry,
        settled: &SettledFix,
        update: Option<ScheduleUpdate>,
    ) -> Result<bool, MistakesError>;
    fn save_said(
        &self,
        day: &str,
        position: u32,
        said: &SaidAloud,
        now_ms: i64,
    ) -> Result<bool, MistakesError>;
    fn ladder_progress(&self, mistake_id: u64) -> Result<Option<Progress>, MistakesError>;
    fn local_offset_ms(&self, at_ms: i64) -> Result<i64, MistakesError>;
    fn tomorrow(&self) -> Result<String, MistakesError>;
    fn record_miss(&self, mistake_id: u64, update: &ScheduleUpdate) -> Result<(), MistakesError>;
}

pub trait AnswerChecker: Send + Sync {
    fn check(&self, request: &CheckRequest) -> Result<Verdict, CheckError>;
}
