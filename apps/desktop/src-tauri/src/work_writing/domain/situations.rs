use super::kind::WorkKind;
use serde::{Deserialize, Serialize};

const FALLBACK_STACK: &str = "the app";
const FALLBACK_ROLE: &str = "developer";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkProfile {
    pub role: String,
    pub stack: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[ts(export)]
pub struct WorkSituation {
    pub kind: WorkKind,
    pub from: String,
    pub message: String,
    pub context: String,
    pub ask: String,
}

struct Template {
    from: &'static str,
    message: &'static str,
    context: &'static str,
    ask: &'static str,
}

const SLACK_ASK: &str = "Your reply in the thread";
const PR_ASK: &str = "Your review comment";
const INCIDENT_ASK: &str = "Your update for the incident channel";
const EMAIL_ASK: &str = "Your email";
const STANDUP_ASK: &str = "Your standup update";

const SLACK: [Template; 5] = [
    Template {
        from: "Maria (product manager) · #release",
        message: "Hey! Can we ship the export fix today? The client keeps asking.",
        context: "The fix is merged, but QA found one failing test on Safari. You need one more day.",
        ask: SLACK_ASK,
    },
    Template {
        from: "Tom (engineering manager) · #team-backend",
        message: "Quick check: are you still on track to finish the {stack} migration this week?",
        context: "You are about two days behind because a dependency broke the build. You can still finish on Monday.",
        ask: SLACK_ASK,
    },
    Template {
        from: "Anna (designer) · #design-review",
        message: "Could you move the settings button to the top bar? It would match the new design.",
        context: "It is a small change, but the top bar is shared with two other screens. You can do it by Thursday if she approves the other screens.",
        ask: SLACK_ASK,
    },
    Template {
        from: "Leo (new teammate) · #dev-help",
        message: "Sorry to bother you. Do you know why the {stack} tests fail on my laptop but pass in CI?",
        context: "You think his local environment variables are missing. You have no time for a call today, but you can send a link to the setup guide.",
        ask: SLACK_ASK,
    },
    Template {
        from: "Sam (support lead) · #support-escalations",
        message: "A customer says the invoice page shows the wrong total. Is this a known bug?",
        context: "You have not seen it before. You can look at it after lunch and need the customer's account ID.",
        ask: SLACK_ASK,
    },
];

const PR: [Template; 5] = [
    Template {
        from: "Pull request · Add a bulk import endpoint",
        message: "The change adds a 400-line function that parses, validates and saves records, and it has no tests.",
        context: "The author is a teammate who joined last month. The idea is good, but the function is hard to review and could break existing imports.",
        ask: PR_ASK,
    },
    Template {
        from: "Pull request · Retry failed payments",
        message: "The retry loop has no limit and no delay between attempts.",
        context: "In production this could send hundreds of requests to the payment provider in a minute. You want a maximum number of retries and a backoff.",
        ask: PR_ASK,
    },
    Template {
        from: "Pull request · Rename user fields",
        message: "A few variable names changed from `user` to `account`, but the log messages still say `user`.",
        context: "It is a small point. The code works, and you do not want to block a good change over naming.",
        ask: PR_ASK,
    },
    Template {
        from: "Pull request · Cache the {stack} search results",
        message: "The cache never expires, so people will see old results after an update.",
        context: "The author is a senior colleague. You think a short time limit or an invalidation on update would fix it, but you are not sure which one fits.",
        ask: PR_ASK,
    },
    Template {
        from: "Pull request · Add a feature flag for the new checkout",
        message: "The flag is read in six places, and two of them use different defaults.",
        context: "The default should be off everywhere. You would like one helper function instead of six copies.",
        ask: PR_ASK,
    },
];

const INCIDENT: [Template; 5] = [
    Template {
        from: "Incident channel · #incident-checkout",
        message: "Checkout errors spiked at 14:10 after the 14:05 deploy. About 8% of payments fail.",
        context: "You are rolling back the deploy now. The rollback will take about 10 minutes. You do not know the root cause yet.",
        ask: INCIDENT_ASK,
    },
    Template {
        from: "Incident channel · #incident-api",
        message: "The {stack} API has been slow since 09:30. Customers see timeouts on the dashboard.",
        context: "The database is at full CPU because of one heavy query. You have stopped the report job that started it, and CPU is going down.",
        ask: INCIDENT_ASK,
    },
    Template {
        from: "Incident channel · #incident-login",
        message: "Some users cannot log in with Google. Password login works.",
        context: "The Google certificate expired this morning. You renewed it at 11:40, and most users can log in now. Support should check the rest.",
        ask: INCIDENT_ASK,
    },
    Template {
        from: "Incident channel · #incident-emails",
        message: "Customers did not get the order confirmation emails for two hours.",
        context: "The email queue was stuck. It is working again, and you are sending the missing emails. About 1,200 orders were affected.",
        ask: INCIDENT_ASK,
    },
    Template {
        from: "Incident channel · #incident-data",
        message: "The nightly job wrote duplicate rows into the reports table.",
        context: "No customer data was lost. Reports show wrong totals until the duplicates are removed, which you will finish tomorrow at 10:00.",
        ask: INCIDENT_ASK,
    },
];

const EMAIL: [Template; 5] = [
    Template {
        from: "Client: Elena Fischer, Operations Director",
        message: "Hello, can you tell us when the new reporting feature will be ready? We need a date for our board meeting.",
        context: "The feature is about 80% done. The earliest safe date is the end of next month. You want to promise only what you can keep.",
        ask: EMAIL_ASK,
    },
    Template {
        from: "Client: James Okafor, Head of IT",
        message: "Our team found that exported files have the wrong date format. Please fix this as soon as possible.",
        context: "You can reproduce it. A fix will be in the next release on Wednesday. Until then he can use the CSV export.",
        ask: EMAIL_ASK,
    },
    Template {
        from: "Client: Priya Nair, Product Owner",
        message: "We would like to add single sign-on to the project. Is it possible within the current budget?",
        context: "It is possible, but it needs about three extra weeks. You need her to confirm the identity provider before you can give a price.",
        ask: EMAIL_ASK,
    },
    Template {
        from: "Client: Marco Rossi, CTO",
        message: "We saw a short downtime yesterday evening. Can you explain what happened?",
        context: "A database update took longer than planned and the site was down for 12 minutes. It is fixed, and you will add a check so it does not repeat.",
        ask: EMAIL_ASK,
    },
    Template {
        from: "Client: Hannah Weiss, Project Manager",
        message: "Can we move our weekly call from Tuesday to Thursday?",
        context: "Thursday works for you in the morning only. You also need the updated requirements before the call.",
        ask: EMAIL_ASK,
    },
];

const STANDUP: [Template; 5] = [
    Template {
        from: "Daily standup · #team-standup",
        message: "Please post your update: what you did, what you will do, and what blocks you.",
        context: "Yesterday you spent most of the day on a flaky CI job and found it is a timing problem in one test. Today you will fix it. You are not blocked.",
        ask: STANDUP_ASK,
    },
    Template {
        from: "Daily standup · #team-standup",
        message: "Standup time! Post your update before 10:30, please.",
        context: "Yesterday you finished the {stack} upgrade in staging. Today you will test it with the data team. You are blocked until you get access to the test database.",
        ask: STANDUP_ASK,
    },
    Template {
        from: "Weekly update · #team-standup",
        message: "It is Friday. Please write a short summary of your week for the team.",
        context: "You shipped the invoice export, fixed two bugs and reviewed five pull requests. Next week you start the notification settings. You need a design decision from Anna.",
        ask: STANDUP_ASK,
    },
    Template {
        from: "Daily standup · #team-standup",
        message: "Please post your update. Remember to say if you need help.",
        context: "As a {role} you worked on a slow query yesterday and made it three times faster. Today you will write tests for it. You would like a second opinion on the index.",
        ask: STANDUP_ASK,
    },
    Template {
        from: "Daily standup · #team-standup",
        message: "Update, please. We are two people short this week, so tell us what you can take.",
        context: "Yesterday you were in planning meetings and made little progress on your ticket. Today you will finish the ticket, and you can take one small bug after that.",
        ask: STANDUP_ASK,
    },
];

fn bank(kind: WorkKind) -> &'static [Template] {
    match kind {
        WorkKind::SlackReply => &SLACK,
        WorkKind::PrReview => &PR,
        WorkKind::IncidentUpdate => &INCIDENT,
        WorkKind::ClientEmail => &EMAIL,
        WorkKind::Standup => &STANDUP,
    }
}

fn first_item(list: &str) -> Option<&str> {
    list.split([',', ';', '/'])
        .map(str::trim)
        .find(|item| !item.is_empty())
}

pub fn situation_for(kind: WorkKind, offset: u32, profile: &WorkProfile) -> WorkSituation {
    let bank = bank(kind);
    let template = &bank[offset as usize % bank.len()];
    let stack = first_item(&profile.stack).unwrap_or(FALLBACK_STACK);
    let role = first_item(&profile.role)
        .map(str::to_lowercase)
        .unwrap_or_else(|| FALLBACK_ROLE.to_string());
    let fill = |text: &str| text.replace("{stack}", stack).replace("{role}", &role);
    WorkSituation {
        kind,
        from: fill(template.from),
        message: fill(template.message),
        context: fill(template.context),
        ask: fill(template.ask),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [WorkKind; 5] = [
        WorkKind::SlackReply,
        WorkKind::PrReview,
        WorkKind::IncidentUpdate,
        WorkKind::ClientEmail,
        WorkKind::Standup,
    ];

    fn profile() -> WorkProfile {
        WorkProfile {
            role: "Backend Developer".into(),
            stack: "Rust, Postgres".into(),
        }
    }

    #[test]
    fn every_kind_has_at_least_four_situations() {
        for kind in KINDS {
            assert!(bank(kind).len() >= 4, "{kind:?}");
        }
    }

    #[test]
    fn no_placeholder_is_left_with_an_empty_or_a_filled_profile() {
        for kind in KINDS {
            for offset in 0..bank(kind).len() as u32 {
                for profile in [WorkProfile::default(), profile()] {
                    let situation = situation_for(kind, offset, &profile);
                    for text in [
                        &situation.from,
                        &situation.message,
                        &situation.context,
                        &situation.ask,
                    ] {
                        assert!(!text.contains('{') && !text.is_empty(), "{kind:?} {text}");
                    }
                    assert_eq!(situation.kind, kind);
                }
            }
        }
    }

    #[test]
    fn the_stack_and_role_come_from_the_profile() {
        let situation = situation_for(WorkKind::SlackReply, 1, &profile());
        assert!(situation.message.contains("Rust migration"));
        let standup = situation_for(WorkKind::Standup, 3, &profile());
        assert!(standup.context.contains("backend developer"));
        let generic = situation_for(WorkKind::SlackReply, 1, &WorkProfile::default());
        assert!(generic.message.contains("the app migration"));
    }

    #[test]
    fn the_offset_rotates_and_wraps_around_the_bank() {
        let size = bank(WorkKind::PrReview).len() as u32;
        let first = situation_for(WorkKind::PrReview, 0, &profile());
        let second = situation_for(WorkKind::PrReview, 1, &profile());
        assert_ne!(first, second);
        assert_eq!(situation_for(WorkKind::PrReview, size, &profile()), first);
    }
}
