use crate::core::{IpcError, IpcErrorCode};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotionError {
    #[error("Connect Notion first.")]
    NotConnected,
    #[error("That does not look like a Notion token. Copy it again from the connection's page.")]
    TokenShape,
    #[error("The Notion token no longer works. Disconnect and paste a new one.")]
    TokenRejected,
    #[error("The Notion connection may not do this. Turn on read, insert and update content for it, then try again.")]
    MissingCapability,
    #[error("The connection cannot see any page. In Notion, create a page called English and give the connection access to it.")]
    NoSharedPage,
    #[error("The connection can see more than one page. Share only one, or name the one to use English.")]
    SeveralSharedPages,
    #[error("Notion is busy. The next sync will carry on.")]
    RateLimited,
    #[error("Could not reach Notion. Check the internet connection.")]
    Unreachable,
    #[error("Notion is having trouble. The next sync will try again.")]
    Server,
    #[error("Notion did not accept part of the data. Check that the databases still have their original properties.")]
    Rejected,
    #[error("Something the app wrote to is gone from Notion. The next sync will create it again.")]
    Gone,
    #[error(
        "The saved Notion token cannot be used on this computer. Disconnect and paste it again."
    )]
    TokenStorage,
    #[error("Could not read or save the local data for Notion.")]
    Storage,
    #[error("The sync was stopped.")]
    Cancelled,
}

impl From<NotionError> for IpcError {
    fn from(error: NotionError) -> Self {
        let code = match error {
            NotionError::TokenShape
            | NotionError::NoSharedPage
            | NotionError::SeveralSharedPages
            | NotionError::Rejected
            | NotionError::Gone => IpcErrorCode::InvalidRequest,
            NotionError::TokenRejected
            | NotionError::MissingCapability
            | NotionError::NotConnected => IpcErrorCode::Unauthorized,
            NotionError::RateLimited => IpcErrorCode::RateLimited,
            NotionError::Unreachable | NotionError::Server | NotionError::TokenStorage => {
                IpcErrorCode::Unavailable
            }
            NotionError::Storage => IpcErrorCode::DatabaseError,
            NotionError::Cancelled => IpcErrorCode::Cancelled,
        };
        Self::new(code, error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_failure_maps_to_the_code_the_ui_branches_on() {
        let code = |error: NotionError| IpcError::from(error).code;
        assert_eq!(code(NotionError::TokenRejected), IpcErrorCode::Unauthorized);
        assert_eq!(
            code(NotionError::NoSharedPage),
            IpcErrorCode::InvalidRequest
        );
        assert_eq!(code(NotionError::Unreachable), IpcErrorCode::Unavailable);
        assert_eq!(code(NotionError::Storage), IpcErrorCode::DatabaseError);
    }
}
