#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfileSummary {
    pub goals: String,
    pub role: String,
    pub stack: String,
    pub open_rules: Vec<RuleCount>,
    pub talks: u32,
    pub minutes: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCount {
    pub title: &'static str,
    pub open: u32,
}

const EXPLANATION: &str = "This page and the databases next to it are written by English Trainer, an app where the learner practises spoken English with an AI partner. Mistakes holds sentences the learner got wrong, each with a better version, the reason, the grammar rule and how well it is learned (New, Learning, Fixed, Archived). Phrases holds words and expressions the learner is studying. Talks holds one row for each finished conversation, with its date, length, pace and main corrections; Mistakes and Phrases link to the Talk they came from. Use them to see what the learner knows and what to practise next. Changes made here are not read back and can be overwritten by the next sync.";

const LISTED_RULES: usize = 8;

fn one_line(text: &str) -> String {
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if joined.is_empty() {
        "not filled in".to_owned()
    } else {
        joined
    }
}

pub fn profile_markdown(summary: &ProfileSummary) -> String {
    let mut rules = summary.open_rules.clone();
    rules.sort_by(|left, right| right.open.cmp(&left.open).then(left.title.cmp(right.title)));
    let rules = rules
        .iter()
        .take(LISTED_RULES)
        .map(|rule| format!("- {}: {}", rule.title, rule.open))
        .collect::<Vec<_>>()
        .join("\n");
    let rules = if rules.is_empty() {
        "None yet.".to_owned()
    } else {
        rules
    };
    format!(
        "{EXPLANATION}\n\n## About the learner\n\n- Goals: {}\n- Role: {}\n- Stack: {}\n\n## Rules with the most open mistakes\n\n{rules}\n\n## Totals\n\n- Talks: {}\n- Minutes: {:.0}\n",
        one_line(&summary.goals),
        one_line(&summary.role),
        one_line(&summary.stack),
        summary.talks,
        summary.minutes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_lists_the_most_frequent_open_rules_first() {
        let page = profile_markdown(&ProfileSummary {
            goals: "Speak\nfreely".into(),
            open_rules: vec![
                RuleCount {
                    title: "Articles",
                    open: 1,
                },
                RuleCount {
                    title: "Prepositions",
                    open: 3,
                },
            ],
            talks: 2,
            minutes: 12.4,
            ..ProfileSummary::default()
        });
        assert!(page.contains("- Goals: Speak freely"));
        assert!(page.contains("- Role: not filled in"));
        assert!(page.find("Prepositions: 3").unwrap() < page.find("Articles: 1").unwrap());
        assert!(page.contains("- Minutes: 12"));
    }
}
