use super::role_play::{self, RolePlayBrief, RolePlayPack};
use super::topics::{
    TOPIC_JOB_INTERVIEW_BEHAVIOURAL, TOPIC_JOB_INTERVIEW_HR, TOPIC_JOB_INTERVIEW_TECHNICAL,
    TOPIC_ROLE_PLAY_ARCHITECTURE, TOPIC_ROLE_PLAY_ESTIMATE, TOPIC_ROLE_PLAY_INCIDENT,
    TOPIC_ROLE_PLAY_SMALL_TALK, TOPIC_ROLE_PLAY_STANDUP,
};
use crate::personal_profile::PersonalProfile;
use crate::providers::{InterviewDirective, InterviewMove};
use serde::{Deserialize, Serialize};

pub const QUESTIONS_PER_INTERVIEW: usize = 6;
pub const THIN_ANSWER_WORDS: usize = 25;

const DAY_MS: i64 = 86_400_000;
const DEFAULT_ROLE: &str = "software developer";
const DEFAULT_STACK: &str = "your main stack";
const MAX_FILLED_CHARS: usize = 60;
const INTERVIEW_CLOSING_LINE: &str =
    "Thank you, that was my last question. You did well, so let's look at how it went.";

const HR_BANK: &[&str] = &[
    "Could you introduce yourself and tell me a bit about your background?",
    "Why are you interested in this role and in our company?",
    "What are you looking for in your next job?",
    "What are your biggest strengths as a colleague?",
    "What is a weakness you are working on, and how are you working on it?",
    "What kind of team and culture helps you do your best work?",
    "Where do you see yourself in three years?",
    "Why did you leave your last job, or why are you thinking about leaving it?",
    "What working arrangement and salary range are you looking for?",
];

const BEHAVIOURAL_BANK: &[&str] = &[
    "Tell me about a time you had a technical disagreement with a teammate and how you handled it.",
    "Tell me about a time you made a mistake in production and what you did next.",
    "Describe a project where priorities changed quickly and how you adapted.",
    "Tell me about a time you had to learn a new technology under time pressure.",
    "Tell me about a time you helped a teammate who was struggling.",
    "Describe a time you disagreed with a manager or a product owner.",
    "Tell me about a time you missed a deadline or had to cut scope.",
    "Tell me about a project you are proud of as a {role} and what your own part in it was.",
    "Describe a time you gave or received difficult feedback.",
];

const TECHNICAL_BANK: &[&str] = &[
    "Can you walk me through the architecture of a system you designed or worked on recently?",
    "What do you enjoy most about working with {stack}, and what frustrates you?",
    "How do you investigate and fix a slow endpoint or a performance bottleneck in production?",
    "How do you decide between a proven technology and a newer one?",
    "How do you approach testing, and what do you choose not to test?",
    "How do you review someone else's code, and what do you look for?",
    "How would you debug a problem that only happens in production?",
    "As a {role}, how do you keep technical debt under control?",
    "What would you change in a system you built with {stack} if you started again today?",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InterviewKind {
    Hr,
    Behavioural,
    Technical,
    Standup,
    Architecture,
    Estimate,
    Incident,
    SmallTalk,
}

impl InterviewKind {
    pub fn from_topic_id(topic_id: &str) -> Option<Self> {
        match topic_id {
            TOPIC_JOB_INTERVIEW_HR => Some(Self::Hr),
            TOPIC_JOB_INTERVIEW_BEHAVIOURAL => Some(Self::Behavioural),
            TOPIC_JOB_INTERVIEW_TECHNICAL => Some(Self::Technical),
            TOPIC_ROLE_PLAY_STANDUP => Some(Self::Standup),
            TOPIC_ROLE_PLAY_ARCHITECTURE => Some(Self::Architecture),
            TOPIC_ROLE_PLAY_ESTIMATE => Some(Self::Estimate),
            TOPIC_ROLE_PLAY_INCIDENT => Some(Self::Incident),
            TOPIC_ROLE_PLAY_SMALL_TALK => Some(Self::SmallTalk),
            _ => None,
        }
    }

    pub fn role_play(self) -> Option<&'static RolePlayPack> {
        match self {
            Self::Hr | Self::Behavioural | Self::Technical => None,
            Self::Standup => Some(&role_play::STANDUP),
            Self::Architecture => Some(&role_play::ARCHITECTURE),
            Self::Estimate => Some(&role_play::ESTIMATE),
            Self::Incident => Some(&role_play::INCIDENT),
            Self::SmallTalk => Some(&role_play::SMALL_TALK),
        }
    }

    fn bank(self) -> &'static [&'static str] {
        match self {
            Self::Hr => HR_BANK,
            Self::Behavioural => BEHAVIOURAL_BANK,
            Self::Technical => TECHNICAL_BANK,
            Self::Standup
            | Self::Architecture
            | Self::Estimate
            | Self::Incident
            | Self::SmallTalk => self.role_play().map_or(&[], |pack| pack.beats),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterviewPlan {
    pub kind: InterviewKind,
    pub questions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub situation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterviewStep {
    FollowUp,
    NextQuestion,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct InterviewPosition {
    pub question_index: usize,
    pub has_followed_up: bool,
    pub is_finished: bool,
}

fn filled(template: &str, profile: &PersonalProfile) -> String {
    let pick = |value: &str, fallback: &str| {
        let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
        if value.is_empty() {
            fallback.to_string()
        } else {
            value.chars().take(MAX_FILLED_CHARS).collect()
        }
    };
    template
        .replace("{role}", &pick(&profile.role, DEFAULT_ROLE))
        .replace("{stack}", &pick(&profile.stack, DEFAULT_STACK))
}

impl InterviewPlan {
    pub fn build(kind: InterviewKind, profile: &PersonalProfile, now_ms: i64) -> Self {
        if let Some(pack) = kind.role_play() {
            return Self {
                kind,
                questions: pack
                    .beats
                    .iter()
                    .map(|beat| filled(beat, profile))
                    .collect(),
                situation: Some(filled(pack.situation, profile)),
            };
        }
        let bank = kind.bank();
        let rest = &bank[1..];
        let day = usize::try_from(now_ms.max(0) / DAY_MS).unwrap_or(0);
        let start = day % rest.len();
        let questions = std::iter::once(bank[0])
            .chain(
                (0..QUESTIONS_PER_INTERVIEW - 1).map(|offset| rest[(start + offset) % rest.len()]),
            )
            .map(|template| filled(template, profile))
            .collect();
        Self {
            kind,
            questions,
            situation: None,
        }
    }

    fn situation(&self) -> &str {
        self.situation.as_deref().unwrap_or_default()
    }

    pub fn role_play_brief(&self) -> Option<RolePlayBrief> {
        self.kind
            .role_play()
            .map(|pack| pack.brief(self.situation()))
    }

    pub fn closing_line(&self) -> &'static str {
        self.kind
            .role_play()
            .map_or(INTERVIEW_CLOSING_LINE, |pack| pack.closing)
    }

    pub fn total(&self) -> usize {
        self.questions.len()
    }

    pub fn first_question(&self) -> &str {
        self.questions.first().map_or("", String::as_str)
    }

    pub fn decide(&self, position: InterviewPosition, answer: &str) -> InterviewStep {
        let is_thin = answer.split_whitespace().count() < THIN_ANSWER_WORDS;
        if is_thin && !position.has_followed_up {
            InterviewStep::FollowUp
        } else if position.question_index + 1 < self.total() {
            InterviewStep::NextQuestion
        } else {
            InterviewStep::Close
        }
    }

    pub fn apply(&self, position: InterviewPosition, step: InterviewStep) -> InterviewPosition {
        match step {
            InterviewStep::FollowUp => InterviewPosition {
                has_followed_up: true,
                ..position
            },
            InterviewStep::NextQuestion => InterviewPosition {
                question_index: position.question_index + 1,
                has_followed_up: false,
                is_finished: false,
            },
            InterviewStep::Close => InterviewPosition {
                is_finished: true,
                ..position
            },
        }
    }

    pub fn position<'a>(&self, answers: impl IntoIterator<Item = &'a str>) -> InterviewPosition {
        answers
            .into_iter()
            .fold(InterviewPosition::default(), |position, answer| {
                if position.is_finished {
                    return position;
                }
                self.apply(position, self.decide(position, answer))
            })
    }

    pub fn directive(
        &self,
        position: InterviewPosition,
        step: InterviewStep,
    ) -> Option<InterviewDirective> {
        let (action, index) = match step {
            InterviewStep::FollowUp => (InterviewMove::FollowUp, position.question_index),
            InterviewStep::NextQuestion => {
                (InterviewMove::NextQuestion, position.question_index + 1)
            }
            InterviewStep::Close => return None,
        };
        Some(InterviewDirective {
            step: action,
            question: self.questions.get(index)?.clone(),
            question_number: index + 1,
            question_total: self.total(),
            scene: self
                .kind
                .role_play()
                .map(|pack| pack.scene(self.situation())),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: &str =
        "I led the migration of our billing service from a monolith to smaller services, \
         we planned it in phases, measured every step, and finished two weeks early without any downtime.";

    fn plan() -> InterviewPlan {
        InterviewPlan::build(InterviewKind::Behavioural, &PersonalProfile::default(), 0)
    }

    #[test]
    fn a_plan_has_six_distinct_questions_and_always_opens_with_the_fixed_one() {
        let profile = PersonalProfile::default();
        for kind in [
            InterviewKind::Hr,
            InterviewKind::Behavioural,
            InterviewKind::Technical,
        ] {
            for day in 0..20 {
                let plan = InterviewPlan::build(kind, &profile, day * DAY_MS);
                assert_eq!(plan.questions.len(), QUESTIONS_PER_INTERVIEW);
                assert_eq!(plan.first_question(), filled(kind.bank()[0], &profile));
                let mut unique = plan.questions.clone();
                unique.sort();
                unique.dedup();
                assert_eq!(unique.len(), QUESTIONS_PER_INTERVIEW);
            }
        }
    }

    #[test]
    fn the_same_day_gives_the_same_plan_and_another_day_a_different_one() {
        let profile = PersonalProfile::default();
        let first = InterviewPlan::build(InterviewKind::Hr, &profile, 3 * DAY_MS);
        assert_eq!(
            first,
            InterviewPlan::build(InterviewKind::Hr, &profile, 3 * DAY_MS + 5_000)
        );
        assert_ne!(
            first,
            InterviewPlan::build(InterviewKind::Hr, &profile, 4 * DAY_MS)
        );
    }

    #[test]
    fn role_and_stack_fill_the_technical_questions_with_safe_defaults() {
        let profile = PersonalProfile {
            role: "Backend  Engineer".into(),
            stack: "Rust, Postgres".into(),
            ..Default::default()
        };
        let all: String = (0..8)
            .flat_map(|day| {
                InterviewPlan::build(InterviewKind::Technical, &profile, day * DAY_MS).questions
            })
            .collect();
        assert!(all.contains("Rust, Postgres"));
        assert!(all.contains("Backend Engineer"));
        assert!(!all.contains('{'));
        let bare: String = (0..8)
            .flat_map(|day| {
                InterviewPlan::build(
                    InterviewKind::Technical,
                    &PersonalProfile::default(),
                    day * DAY_MS,
                )
                .questions
            })
            .collect();
        assert!(bare.contains(DEFAULT_ROLE) && bare.contains(DEFAULT_STACK));
        assert!(!bare.contains('{'));
    }

    #[test]
    fn a_thin_first_answer_gets_one_follow_up_then_the_next_question() {
        let plan = plan();
        let start = InterviewPosition::default();
        assert_eq!(
            plan.decide(start, "I fixed a bug."),
            InterviewStep::FollowUp
        );
        let followed = plan.apply(start, InterviewStep::FollowUp);
        assert_eq!(
            plan.decide(followed, "Only a little."),
            InterviewStep::NextQuestion
        );
    }

    #[test]
    fn a_full_answer_moves_straight_to_the_next_question() {
        assert_eq!(
            plan().decide(InterviewPosition::default(), LONG),
            InterviewStep::NextQuestion
        );
    }

    #[test]
    fn the_follow_up_budget_resets_for_each_question() {
        let position = plan().position(["short", "short too"]);
        assert_eq!(
            position,
            InterviewPosition {
                question_index: 1,
                has_followed_up: false,
                is_finished: false
            }
        );
    }

    #[test]
    fn the_last_answer_closes_the_interview_after_its_own_follow_up() {
        let plan = plan();
        let answers = [LONG; 5];
        let at_last = plan.position(answers);
        assert_eq!(at_last.question_index, 5);
        assert_eq!(plan.decide(at_last, "ok"), InterviewStep::FollowUp);
        assert_eq!(plan.decide(at_last, LONG), InterviewStep::Close);
        let done = plan.position(answers.into_iter().chain([LONG]));
        assert!(done.is_finished);
        assert_eq!(done.question_index, 5);
    }

    #[test]
    fn the_directive_carries_the_question_to_follow_up_or_to_ask_next() {
        let plan = plan();
        let start = InterviewPosition::default();
        let follow = plan.directive(start, InterviewStep::FollowUp).unwrap();
        assert_eq!(
            (follow.step, follow.question_number),
            (InterviewMove::FollowUp, 1)
        );
        assert_eq!(follow.question, plan.questions[0]);
        let next = plan.directive(start, InterviewStep::NextQuestion).unwrap();
        assert_eq!(
            (next.step, next.question_number, next.question_total),
            (InterviewMove::NextQuestion, 2, 6)
        );
        assert_eq!(next.question, plan.questions[1]);
        assert!(plan.directive(start, InterviewStep::Close).is_none());
    }

    #[test]
    fn a_role_play_plan_keeps_the_pack_lines_in_order_with_the_situation_filled() {
        let profile = PersonalProfile {
            stack: "Rust and React".into(),
            ..PersonalProfile::default()
        };
        for day in [0, 7] {
            let plan = InterviewPlan::build(InterviewKind::Architecture, &profile, day * DAY_MS);
            assert_eq!(plan.questions, role_play::ARCHITECTURE.beats);
            assert!(plan
                .role_play_brief()
                .unwrap()
                .situation
                .contains("Rust and React"));
        }
        let plan = InterviewPlan::build(InterviewKind::Standup, &PersonalProfile::default(), 0);
        let brief = plan.role_play_brief().unwrap();
        assert!(brief.situation.contains(DEFAULT_ROLE) && !brief.situation.contains('{'));
        assert_eq!(plan.closing_line(), role_play::STANDUP.closing);
        let scene = plan
            .directive(InterviewPosition::default(), InterviewStep::NextQuestion)
            .unwrap()
            .scene
            .unwrap();
        assert_eq!(scene.situation, brief.situation);
    }

    #[test]
    fn interviews_keep_their_closing_and_have_no_brief_or_scene() {
        let plan = plan();
        assert!(plan.role_play_brief().is_none());
        assert!(plan.closing_line().contains("last question"));
        assert!(plan
            .directive(InterviewPosition::default(), InterviewStep::NextQuestion)
            .unwrap()
            .scene
            .is_none());
    }

    #[test]
    fn every_role_play_topic_maps_to_a_kind_with_a_pack() {
        use crate::conversation::domain::topics::*;
        for topic in [
            TOPIC_ROLE_PLAY_STANDUP,
            TOPIC_ROLE_PLAY_ARCHITECTURE,
            TOPIC_ROLE_PLAY_ESTIMATE,
            TOPIC_ROLE_PLAY_INCIDENT,
            TOPIC_ROLE_PLAY_SMALL_TALK,
        ] {
            let kind = InterviewKind::from_topic_id(topic).unwrap();
            assert!(kind.role_play().is_some());
            assert!(topic_label(topic).starts_with("Role-play: "));
        }
    }

    #[test]
    fn plans_survive_a_round_trip_through_json() {
        let plan = plan();
        let json = serde_json::to_string(&plan).unwrap();
        assert_eq!(serde_json::from_str::<InterviewPlan>(&json).unwrap(), plan);
    }
}
