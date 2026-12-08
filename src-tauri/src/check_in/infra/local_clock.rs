use crate::check_in::{domain::Moment, error::CheckInError, ports::LocalClock};

pub struct SystemLocalClock;

pub fn moment_at(epoch_ms: i64) -> rusqlite::Result<Moment> {
    let connection = rusqlite::Connection::open_in_memory()?;
    connection.query_row(
        "SELECT CAST(julianday(date(?1 / 1000, 'unixepoch', 'localtime')) - 2440587.5 AS INTEGER),
                CAST(strftime('%H', ?1 / 1000, 'unixepoch', 'localtime') AS INTEGER) * 60
                  + CAST(strftime('%M', ?1 / 1000, 'unixepoch', 'localtime') AS INTEGER),
                CAST(strftime('%w', ?1 / 1000, 'unixepoch', 'localtime') AS INTEGER)",
        [epoch_ms],
        |row| {
            let weekday: i64 = row.get(2)?;
            Ok(Moment {
                epoch_ms,
                local_day: row.get(0)?,
                minute_of_day: row.get(1)?,
                is_weekend: weekday == 0 || weekday == 6,
            })
        },
    )
}

impl LocalClock for SystemLocalClock {
    fn now(&self) -> Result<Moment, CheckInError> {
        moment_at(crate::learning::now_ms()).map_err(CheckInError::storage("read the time for"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_time_fields_stay_in_range_and_days_follow_minutes() {
        let start = moment_at(1_700_000_000_000).unwrap();
        assert!(start.minute_of_day < 24 * 60);
        let next_day = moment_at(1_700_000_000_000 + 24 * 60 * 60 * 1000).unwrap();
        assert_eq!(next_day.local_day, start.local_day + 1);
        assert_eq!(next_day.minute_of_day, start.minute_of_day);
    }

    #[test]
    fn saturday_and_sunday_are_the_weekend() {
        let mut weekend_days = 0;
        for day in 0..7 {
            if moment_at(1_700_000_000_000 + day * 24 * 60 * 60 * 1000)
                .unwrap()
                .is_weekend
            {
                weekend_days += 1;
            }
        }
        assert_eq!(weekend_days, 2);
    }
}
