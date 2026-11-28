const DAY_MS: i64 = 86_400_000;

const PROMPTS: &[&str] = &[
    "Tell me about a bug you chased recently.",
    "Tell me about a trip that did not go to plan.",
    "Tell me about a person who taught you something important.",
    "Tell me about the best meal you have had lately.",
    "Tell me about a decision at work that you would make differently now.",
    "Tell me about a place you go to think.",
    "Tell me about something you learned the hard way.",
    "Tell me about a tool or habit that changed how you work.",
    "Tell me about a day that surprised you.",
    "Tell me about a project you are proud of.",
];

/// The prompt for this day, moved on by `offset` each time the learner asks for another.
pub fn prompt_for(now_ms: i64, offset: u32) -> &'static str {
    let day = usize::try_from(now_ms.max(0) / DAY_MS).unwrap_or(0);
    let index = (day + usize::try_from(offset).unwrap_or(0)) % PROMPTS.len();
    PROMPTS[index]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_day_and_offset_give_the_same_prompt() {
        assert_eq!(prompt_for(5 * DAY_MS, 2), prompt_for(5 * DAY_MS + 1_000, 2));
    }

    #[test]
    fn asking_for_another_moves_to_the_next_prompt() {
        assert_ne!(prompt_for(5 * DAY_MS, 0), prompt_for(5 * DAY_MS, 1));
    }

    #[test]
    fn offsets_wrap_around_the_list() {
        let count = u32::try_from(PROMPTS.len()).unwrap();
        assert_eq!(prompt_for(0, 0), prompt_for(0, count));
    }
}
