use super::super::{
    domain::{AuthStatus, Reading},
    error::ClaudeLoginError,
    ports::StatusReader,
};
use crate::providers::agy::runner::{execute, read_head, ScratchDirectory};
use crate::providers::claude::runner::resolve_binary;
use std::{process::Command, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(5);

pub struct CliStatusReader;

impl StatusReader for CliStatusReader {
    fn read(&self) -> Result<Reading, ClaudeLoginError> {
        let Some(binary) = resolve_binary() else {
            return Ok(Reading::NotInstalled);
        };
        let workspace = ScratchDirectory::new().map_err(|_| ClaudeLoginError::Workspace)?;
        let mut command = Command::new(binary);
        command
            .current_dir(workspace.path())
            .args(["auth", "status", "--json"]);
        let Ok(finished) = execute(&mut command, workspace.path(), TIMEOUT) else {
            return Ok(Reading::Unreadable);
        };
        Ok(parse_status(&read_head(&finished.stdout)))
    }
}

fn parse_status(output: &str) -> Reading {
    serde_json::from_str::<AuthStatus>(output).map_or(Reading::Unreadable, Reading::Status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_sign_in_fields() {
        let output = r#"{"loggedIn":true,"email":"a@b.c","orgName":"x","loginExpiresAt":"2027-01-09T03:30:27.214Z"}"#;
        let expected = AuthStatus {
            logged_in: true,
            login_expires_at: Some("2027-01-09T03:30:27.214Z".to_string()),
        };
        assert!(matches!(parse_status(output), Reading::Status(status) if status == expected));
    }

    #[test]
    fn accepts_a_signed_out_status_without_an_expiry() {
        assert!(matches!(
            parse_status(r#"{"loggedIn":false}"#),
            Reading::Status(AuthStatus {
                logged_in: false,
                login_expires_at: None
            })
        ));
    }

    #[test]
    fn unreadable_output_is_not_a_status() {
        assert!(matches!(
            parse_status("Unknown command"),
            Reading::Unreadable
        ));
        assert!(matches!(parse_status(""), Reading::Unreadable));
    }
}
