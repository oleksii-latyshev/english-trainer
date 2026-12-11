use super::TurnCoaching;
use crate::providers::{GoalPointPrompt, RolePlayScene};
use serde::Serialize;

pub struct GoalPoint {
    pub id: &'static str,
    pub label: &'static str,
    pub phrases: &'static [&'static str],
}

pub struct RolePlayPack {
    pub title: &'static str,
    pub eva_role: &'static str,
    pub situation: &'static str,
    pub goal: &'static str,
    pub points: &'static [GoalPoint],
    pub beats: &'static [&'static str],
    pub closing: &'static str,
}

pub const STANDUP: RolePlayPack = RolePlayPack {
    title: "Daily standup",
    eva_role: "your team lead running the daily standup",
    situation:
        "Your team's daily standup. Give your update on what you are working on as a {role}.",
    goal: "Give a clear update: what you finished, what you do next and what blocks you.",
    points: &[
        GoalPoint {
            id: "done",
            label: "Said what you finished",
            phrases: &[
                "Yesterday I wrapped up …",
                "I finished … and it's in review now.",
            ],
        },
        GoalPoint {
            id: "next",
            label: "Said what you do next",
            phrases: &["Today I'm going to focus on …", "Next up for me is …"],
        },
        GoalPoint {
            id: "blocker",
            label: "Named a blocker, or said there is none",
            phrases: &["I'm blocked on …", "No blockers on my side."],
        },
    ],
    beats: &[
        "Morning, you're up first. What's your update?",
        "Okay. How confident are you that it lands this sprint?",
        "Is there anything you need from me or from the team?",
        "Thanks. Anything else the team should know before we move on?",
    ],
    closing: "Thanks, that's all from me. Let's look at how your update went.",
};

pub const ARCHITECTURE: RolePlayPack = RolePlayPack {
    title: "Explain your architecture",
    eva_role: "a senior engineer who has just joined your team",
    situation: "A new teammate wants the big picture of a system you work on, built with {stack}.",
    goal: "Explain the system so a newcomer gets the big picture.",
    points: &[
        GoalPoint {
            id: "overview",
            label: "Gave the big picture first",
            phrases: &["At a high level, it's …", "The main pieces are …"],
        },
        GoalPoint {
            id: "flow",
            label: "Walked through how a request or data moves",
            phrases: &["When a request comes in, it first goes to …", "From there, it's picked up by …"],
        },
        GoalPoint {
            id: "tradeoff",
            label: "Explained one design choice and why",
            phrases: &["We went with … because …", "The trade-off is that …"],
        },
    ],
    beats: &[
        "Hi! I've just joined the team. Could you give me the big picture of the system you work on?",
        "Thanks. Can you walk me through what happens when a request comes in?",
        "Why was it built that way? Were there other options?",
        "What would you change about it if you had the time?",
    ],
    closing: "That really helps, thank you. Let's look at how your explanation went.",
};

pub const ESTIMATE: RolePlayPack = RolePlayPack {
    title: "Push back on an estimate",
    eva_role: "your product manager, who has promised a client the export feature by Friday",
    situation: "Your product manager wants the new export feature by Friday. You think it needs about two weeks: the API it depends on is not ready and it needs tests.",
    goal: "Push back on the deadline politely and agree on a realistic plan.",
    points: &[
        GoalPoint {
            id: "concern",
            label: "Said politely that Friday is not realistic",
            phrases: &["I'm not sure Friday is realistic.", "I'd be careful about promising Friday."],
        },
        GoalPoint {
            id: "reason",
            label: "Gave a concrete reason",
            phrases: &["The main risk is …", "It's more work than it looks because …"],
        },
        GoalPoint {
            id: "option",
            label: "Offered another option: less scope or a later date",
            phrases: &["What we could do is ship a smaller version by Friday.", "If we cut …, we could have it by …"],
        },
    ],
    beats: &[
        "Hey, quick one. The client really wants the export feature by Friday. That works, right?",
        "Hmm, but it's just one button. Why would it take that long?",
        "Okay, but I've already told them Friday. What can we do?",
        "Alright. So what exactly can I tell the client today?",
    ],
    closing: "Okay, I'll go back to the client with that. Let's look at how it went.",
};

pub const INCIDENT: RolePlayPack = RolePlayPack {
    title: "Incident call",
    eva_role: "the engineering manager who has just joined the incident call",
    situation: "Checkout has been failing for about 20% of users since this morning's deploy. You are on call. You suspect the new payment client and want to roll back.",
    goal: "Give a calm status: what is broken, the impact, what you know about the cause and the next step.",
    points: &[
        GoalPoint {
            id: "impact",
            label: "Said what is broken and who is affected",
            phrases: &["Right now, about 20% of users can't check out.", "The impact is limited to …"],
        },
        GoalPoint {
            id: "cause",
            label: "Said what you know and don't know about the cause",
            phrases: &["We think it's related to …, but we haven't confirmed it yet.", "What we know so far is …"],
        },
        GoalPoint {
            id: "next",
            label: "Said the next step and when you will update",
            phrases: &["The next step is to roll back …", "I'll post an update in fifteen minutes."],
        },
    ],
    beats: &[
        "I've just joined. What's going on?",
        "How bad is it? Who's affected?",
        "Do we know what caused it?",
        "Okay. What's the plan, and when will we hear from you next?",
    ],
    closing: "Thanks, keep me posted. Let's look at how the call went.",
};

pub const SMALL_TALK: RolePlayPack = RolePlayPack {
    title: "Small talk at a conference",
    eva_role: "Alex, a developer you meet in the coffee break at a tech conference",
    situation: "A coffee break at a tech conference. Someone you don't know starts a chat.",
    goal: "Keep a friendly chat going and swap contacts.",
    points: &[
        GoalPoint {
            id: "intro",
            label: "Introduced yourself and what you do",
            phrases: &["I work as a …, mostly on …", "I'm on the … team at …"],
        },
        GoalPoint {
            id: "question",
            label: "Asked the other person a question back",
            phrases: &[
                "What about you? What are you working on?",
                "How did you find the talk?",
            ],
        },
        GoalPoint {
            id: "contact",
            label: "Suggested staying in touch",
            phrases: &[
                "Shall we connect on LinkedIn?",
                "It'd be great to stay in touch.",
            ],
        },
    ],
    beats: &[
        "Hi! Great talk this morning, wasn't it? I'm Alex, by the way.",
        "Nice to meet you. So what brings you to the conference?",
        "Oh, interesting. What are you working on these days?",
        "I should run to the next session soon. It was really nice talking to you.",
    ],
    closing: "Enjoy the rest of the conference! Let's look at how the chat went.",
};

impl RolePlayPack {
    pub fn scene(&self, situation: &str) -> RolePlayScene {
        RolePlayScene {
            role: self.eva_role.to_string(),
            situation: situation.to_string(),
        }
    }

    pub fn brief(&self, situation: &str) -> RolePlayBrief {
        RolePlayBrief {
            title: self.title.to_string(),
            eva_role: self.eva_role.to_string(),
            situation: situation.to_string(),
            goal: self.goal.to_string(),
            points: self
                .points
                .iter()
                .map(|point| point.label.to_string())
                .collect(),
        }
    }

    pub fn goal_prompt(&self) -> Vec<GoalPointPrompt> {
        self.points
            .iter()
            .map(|point| GoalPointPrompt {
                id: point.id.to_string(),
                label: point.label.to_string(),
            })
            .collect()
    }

    pub fn check_goal(&self, coaching: &[TurnCoaching]) -> RolePlayDebrief {
        let met: Vec<&str> = coaching
            .iter()
            .filter_map(|state| match state {
                TurnCoaching::Ready { feedback } => feedback.goal.as_ref(),
                _ => None,
            })
            .flat_map(|goal| goal.met.iter().map(String::as_str))
            .collect();
        let is_met = |point: &GoalPoint| met.contains(&point.id);
        let is_checking = coaching
            .iter()
            .any(|state| matches!(state, TurnCoaching::Pending | TurnCoaching::Paused));
        let status = if self.points.iter().all(is_met) {
            GoalStatus::Reached
        } else if is_checking || coaching.is_empty() {
            GoalStatus::Checking
        } else {
            GoalStatus::NotReached
        };
        let points = self
            .points
            .iter()
            .map(|point| {
                let point_met = is_met(point);
                GoalPointCheck {
                    label: point.label.to_string(),
                    is_met: point_met,
                    phrases: if point_met || status != GoalStatus::NotReached {
                        Vec::new()
                    } else {
                        point
                            .phrases
                            .iter()
                            .map(|phrase| phrase.to_string())
                            .collect()
                    },
                }
            })
            .collect();
        RolePlayDebrief {
            title: self.title.to_string(),
            goal: self.goal.to_string(),
            status,
            points,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RolePlayBrief {
    pub title: String,
    pub eva_role: String,
    pub situation: String,
    pub goal: String,
    pub points: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ts_rs::TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum GoalStatus {
    Checking,
    Reached,
    NotReached,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct GoalPointCheck {
    pub label: String,
    pub is_met: bool,
    pub phrases: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ts_rs::TS)]
#[ts(export)]
pub struct RolePlayDebrief {
    pub title: String,
    pub goal: String,
    pub status: GoalStatus,
    pub points: Vec<GoalPointCheck>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::{GoalCoverage, TurnFeedback};

    fn ready(met: &[&str]) -> TurnCoaching {
        TurnCoaching::Ready {
            feedback: TurnFeedback {
                goal: Some(GoalCoverage {
                    met: met.iter().map(|id| id.to_string()).collect(),
                }),
                ..TurnFeedback::default()
            },
        }
    }

    const PACKS: [&RolePlayPack; 5] = [&STANDUP, &ARCHITECTURE, &ESTIMATE, &INCIDENT, &SMALL_TALK];

    #[test]
    fn every_pack_has_four_beats_and_distinct_goal_points_with_phrases() {
        for pack in PACKS {
            assert_eq!(pack.beats.len(), 4, "{}", pack.title);
            assert!(pack
                .beats
                .iter()
                .all(|beat| beat.ends_with(['?', '.', '!'])));
            let mut ids: Vec<&str> = pack.points.iter().map(|point| point.id).collect();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), pack.points.len(), "{}", pack.title);
            assert!(pack.points.iter().all(|point| point.phrases.len() == 2));
        }
    }

    #[test]
    fn the_goal_is_reached_once_every_point_is_met_across_answers() {
        let debrief = ESTIMATE.check_goal(&[ready(&["concern"]), ready(&["reason", "option"])]);
        assert_eq!(debrief.status, GoalStatus::Reached);
        assert!(debrief
            .points
            .iter()
            .all(|point| point.is_met && point.phrases.is_empty()));
    }

    #[test]
    fn a_missed_point_brings_the_phrases_that_would_have_helped() {
        let debrief = ESTIMATE.check_goal(&[ready(&["concern"]), ready(&["reason"])]);
        assert_eq!(debrief.status, GoalStatus::NotReached);
        let missed: Vec<&GoalPointCheck> = debrief
            .points
            .iter()
            .filter(|point| !point.is_met)
            .collect();
        assert_eq!(missed.len(), 1);
        assert_eq!(missed[0].label, ESTIMATE.points[2].label);
        assert_eq!(missed[0].phrases.len(), 2);
        assert!(debrief
            .points
            .iter()
            .filter(|point| point.is_met)
            .all(|point| point.phrases.is_empty()));
    }

    #[test]
    fn the_goal_waits_while_coaching_is_still_running() {
        let debrief = STANDUP.check_goal(&[ready(&["done"]), TurnCoaching::Pending]);
        assert_eq!(debrief.status, GoalStatus::Checking);
        assert!(debrief.points.iter().all(|point| point.phrases.is_empty()));
        assert_eq!(STANDUP.check_goal(&[]).status, GoalStatus::Checking);
    }

    #[test]
    fn failed_coaching_counts_as_not_met_and_unknown_ids_are_ignored() {
        let debrief = INCIDENT.check_goal(&[
            ready(&["impact", "made_up"]),
            TurnCoaching::Failed {
                reason: super::super::CoachingFailure::Other,
            },
            ready(&["cause"]),
        ]);
        assert_eq!(debrief.status, GoalStatus::NotReached);
        assert_eq!(
            debrief
                .points
                .iter()
                .map(|point| point.is_met)
                .collect::<Vec<_>>(),
            [true, true, false]
        );
    }
}
