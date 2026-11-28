//! When an earlier answer comes back: a day-based ladder, two passes on different days to leave.

pub const LADDER_DAYS: [u32; 4] = [1, 3, 7, 14];
pub const PASSES_TO_LEAVE: u8 = 2;
pub const DAY_MS: i64 = 86_400_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Review {
    pub passes: u8,
    pub interval_days: u32,
    pub due_day: i64,
    pub last_pass_day: Option<i64>,
    pub is_done: bool,
}

impl Review {
    pub fn fresh(today: i64) -> Self {
        Self {
            passes: 0,
            interval_days: LADDER_DAYS[0],
            due_day: today,
            last_pass_day: None,
            is_done: false,
        }
    }

    pub fn is_due(&self, today: i64) -> bool {
        !self.is_done && self.due_day <= today
    }

    pub fn after(self, passed: bool, today: i64) -> Self {
        if !passed {
            return Self {
                interval_days: LADDER_DAYS[0],
                due_day: today + i64::from(LADDER_DAYS[0]),
                ..self
            };
        }
        let is_new_day = self.last_pass_day != Some(today);
        let passes = if is_new_day {
            self.passes.saturating_add(1)
        } else {
            self.passes
        };
        let interval_days = next_interval(self.interval_days);
        Self {
            passes,
            interval_days,
            due_day: today + i64::from(interval_days),
            last_pass_day: Some(today),
            is_done: passes >= PASSES_TO_LEAVE,
        }
    }
}

fn next_interval(current: u32) -> u32 {
    LADDER_DAYS
        .iter()
        .copied()
        .find(|days| *days > current)
        .unwrap_or(LADDER_DAYS[LADDER_DAYS.len() - 1])
}

pub fn local_day(at_ms: i64, offset_ms: i64) -> i64 {
    (at_ms + offset_ms).div_euclid(DAY_MS)
}

pub fn day_start_ms(day: i64, offset_ms: i64) -> i64 {
    day * DAY_MS - offset_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: i64 = 3_600_000;

    #[test]
    fn a_new_answer_is_due_today_with_the_shortest_interval() {
        let review = Review::fresh(10);
        assert!(review.is_due(10));
        assert_eq!(review.interval_days, 1);
        assert_eq!(review.passes, 0);
    }

    #[test]
    fn a_pass_climbs_the_ladder_and_the_second_pass_leaves_the_queue() {
        let first = Review::fresh(10).after(true, 10);
        assert_eq!(
            (first.passes, first.interval_days, first.due_day),
            (1, 3, 13)
        );
        assert!(!first.is_done);
        assert!(!first.is_due(12));
        assert!(first.is_due(13));
        let second = first.after(true, 13);
        assert_eq!(second.passes, 2);
        assert!(second.is_done);
        assert!(!second.is_due(100));
    }

    #[test]
    fn the_ladder_stops_at_fourteen_days() {
        assert_eq!(next_interval(1), 3);
        assert_eq!(next_interval(3), 7);
        assert_eq!(next_interval(7), 14);
        assert_eq!(next_interval(14), 14);
    }

    #[test]
    fn a_miss_brings_the_answer_back_tomorrow_and_keeps_earlier_passes() {
        let passed = Review::fresh(10).after(true, 10);
        let missed = passed.after(false, 13);
        assert_eq!((missed.interval_days, missed.due_day), (1, 14));
        assert_eq!(missed.passes, 1);
        assert!(!missed.is_done);
    }

    #[test]
    fn two_passes_on_the_same_day_count_once() {
        let first = Review::fresh(10).after(true, 10);
        let again = Review {
            due_day: 10,
            ..first
        }
        .after(true, 10);
        assert_eq!(again.passes, 1);
        assert!(!again.is_done);
    }

    #[test]
    fn local_days_follow_the_utc_offset() {
        assert_eq!(local_day(23 * HOUR, 0), 0);
        assert_eq!(local_day(23 * HOUR, 2 * HOUR), 1);
        assert_eq!(day_start_ms(1, 2 * HOUR), DAY_MS - 2 * HOUR);
    }
}
