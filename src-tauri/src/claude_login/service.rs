use super::{
    domain::{classify, ClaudeLogin},
    error::ClaudeLoginError,
    ports::StatusReader,
};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Clone)]
pub struct LoginService {
    reader: Arc<dyn StatusReader>,
}

impl LoginService {
    pub fn new(reader: impl StatusReader + 'static) -> Self {
        Self {
            reader: Arc::new(reader),
        }
    }

    pub fn check(&self) -> Result<ClaudeLogin, ClaudeLoginError> {
        let reading = self.reader.read()?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| i64::try_from(elapsed.as_secs()).unwrap_or(0));
        Ok(classify(reading, now))
    }
}

#[cfg(test)]
mod tests {
    use super::super::domain::{LoginState, Reading};
    use super::*;

    struct Fixed(fn() -> Result<Reading, ClaudeLoginError>);

    impl StatusReader for Fixed {
        fn read(&self) -> Result<Reading, ClaudeLoginError> {
            (self.0)()
        }
    }

    #[test]
    fn classifies_what_the_reader_returns() {
        let service = LoginService::new(Fixed(|| Ok(Reading::NotInstalled)));
        assert_eq!(
            service.check().map(|login| login.state).ok(),
            Some(LoginState::NotInstalled)
        );
    }

    #[test]
    fn passes_a_reader_failure_through() {
        let service = LoginService::new(Fixed(|| Err(ClaudeLoginError::Workspace)));
        assert!(service.check().is_err());
    }
}
