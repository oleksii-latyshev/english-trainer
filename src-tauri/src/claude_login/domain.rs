use serde::{Deserialize, Serialize};
use ts_rs::TS;

const SECONDS_PER_DAY: i64 = 86_400;
const EXPIRES_SOON_DAYS: i64 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum LoginState {
    SignedIn,
    ExpiresSoon,
    Expired,
    SignedOut,
    NotInstalled,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClaudeLogin {
    pub state: LoginState,
    pub days_left: Option<u32>,
}

impl ClaudeLogin {
    pub fn of(state: LoginState) -> Self {
        Self {
            state,
            days_left: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct AuthStatus {
    #[serde(rename = "loggedIn")]
    pub logged_in: bool,
    #[serde(rename = "loginExpiresAt", default)]
    pub login_expires_at: Option<String>,
}

pub enum Reading {
    NotInstalled,
    Unreadable,
    Status(AuthStatus),
}

pub fn classify(reading: Reading, now_seconds: i64) -> ClaudeLogin {
    match reading {
        Reading::NotInstalled => ClaudeLogin::of(LoginState::NotInstalled),
        Reading::Unreadable => ClaudeLogin::of(LoginState::Unknown),
        Reading::Status(status) => classify_status(&status, now_seconds),
    }
}

fn classify_status(status: &AuthStatus, now_seconds: i64) -> ClaudeLogin {
    if !status.logged_in {
        return ClaudeLogin::of(LoginState::SignedOut);
    }
    let Some(expires_at) = status.login_expires_at.as_deref().and_then(parse_instant) else {
        return ClaudeLogin::of(LoginState::SignedIn);
    };
    let remaining = expires_at - now_seconds;
    if remaining <= 0 {
        return ClaudeLogin::of(LoginState::Expired);
    }
    let days_left = (remaining + SECONDS_PER_DAY - 1) / SECONDS_PER_DAY;
    let state = if days_left <= EXPIRES_SOON_DAYS {
        LoginState::ExpiresSoon
    } else {
        LoginState::SignedIn
    };
    ClaudeLogin {
        state,
        days_left: u32::try_from(days_left).ok(),
    }
}

fn parse_instant(text: &str) -> Option<i64> {
    let (date, time) = text.trim_end_matches('Z').split_once('T')?;
    let mut date = date.split('-');
    let year: i64 = date.next()?.parse().ok()?;
    let month: i64 = date.next()?.parse().ok()?;
    let day: i64 = date.next()?.parse().ok()?;
    let mut time = time.split(':');
    let hour: i64 = time.next()?.parse().ok()?;
    let minute: i64 = time.next()?.parse().ok()?;
    let second: i64 = time.next()?.split('.').next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some(days_from_civil(year, month, day) * SECONDS_PER_DAY + hour * 3600 + minute * 60 + second)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let shifted_month = (month + 9) % 12;
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_800_000_000;

    fn status(logged_in: bool, expires_at: Option<&str>) -> Reading {
        Reading::Status(AuthStatus {
            logged_in,
            login_expires_at: expires_at.map(str::to_string),
        })
    }

    #[test]
    fn parses_an_instant_to_epoch_seconds() {
        assert_eq!(parse_instant("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(
            parse_instant("2027-01-09T03:30:27.214Z"),
            Some(1_799_465_427)
        );
        assert_eq!(parse_instant("2024-03-01T00:00:00Z"), Some(1_709_251_200));
        assert_eq!(parse_instant("not a date"), None);
    }

    #[test]
    fn a_distant_expiry_is_signed_in_with_days_left() {
        let login = classify(status(true, Some("2027-01-27T00:00:00Z")), NOW);
        assert_eq!(login.state, LoginState::SignedIn);
        assert_eq!(login.days_left, Some(12));
    }

    #[test]
    fn an_expiry_within_three_days_expires_soon() {
        let expires = NOW + 2 * SECONDS_PER_DAY + 60;
        let login = classify_status(&status_at(expires), NOW);
        assert_eq!(login.state, LoginState::ExpiresSoon);
        assert_eq!(login.days_left, Some(3));
    }

    #[test]
    fn an_expiry_in_the_past_is_expired() {
        let login = classify(status(true, Some("2020-01-01T00:00:00Z")), NOW);
        assert_eq!(login, ClaudeLogin::of(LoginState::Expired));
    }

    #[test]
    fn logged_out_is_signed_out_whatever_the_expiry() {
        let login = classify(status(false, Some("2099-01-01T00:00:00Z")), NOW);
        assert_eq!(login, ClaudeLogin::of(LoginState::SignedOut));
    }

    #[test]
    fn a_missing_expiry_counts_as_signed_in() {
        let login = classify(status(true, None), NOW);
        assert_eq!(login, ClaudeLogin::of(LoginState::SignedIn));
    }

    #[test]
    fn no_binary_and_unreadable_output_have_their_own_states() {
        assert_eq!(
            classify(Reading::NotInstalled, NOW),
            ClaudeLogin::of(LoginState::NotInstalled)
        );
        assert_eq!(
            classify(Reading::Unreadable, NOW),
            ClaudeLogin::of(LoginState::Unknown)
        );
    }

    fn status_at(expires: i64) -> AuthStatus {
        let days = expires.div_euclid(SECONDS_PER_DAY);
        let (year, month, day) = civil_from_days(days);
        let seconds = expires.rem_euclid(SECONDS_PER_DAY);
        AuthStatus {
            logged_in: true,
            login_expires_at: Some(format!(
                "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
                seconds / 3600,
                seconds % 3600 / 60,
                seconds % 60
            )),
        }
    }

    fn civil_from_days(days: i64) -> (i64, i64, i64) {
        let shifted = days + 719_468;
        let era = shifted.div_euclid(146_097);
        let day_of_era = shifted - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let year = year_of_era + era * 400 + i64::from(month <= 2);
        (year, month, day)
    }
}
