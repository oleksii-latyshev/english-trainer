use crate::core::sealed_file::{self, SealedFileError};
use crate::notion_export::{domain::NotionToken, error::NotionError, ports::TokenStore};
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "notion-token.enc";
const CONTEXT: &[u8] = b"english-trainer/notion-token/v1";

pub struct EncryptedTokenStore {
    path: PathBuf,
}

impl EncryptedTokenStore {
    pub fn in_folder(app_data: &Path) -> Self {
        Self {
            path: app_data.join(FILE_NAME),
        }
    }
}

impl TokenStore for EncryptedTokenStore {
    fn read(&self) -> Result<Option<NotionToken>, NotionError> {
        let secret = sealed_file::device_secret(CONTEXT)?;
        sealed_file::read(&self.path, &secret, CONTEXT)?
            .map(|text| NotionToken::parse(&text).map_err(|_| NotionError::TokenStorage))
            .transpose()
    }

    fn write(&self, token: &NotionToken) -> Result<(), NotionError> {
        let secret = sealed_file::device_secret(CONTEXT)?;
        Ok(sealed_file::write(
            &self.path,
            &secret,
            CONTEXT,
            token.expose(),
        )?)
    }

    fn remove(&self) -> Result<(), NotionError> {
        Ok(sealed_file::remove(&self.path)?)
    }
}

impl From<SealedFileError> for NotionError {
    fn from(_: SealedFileError) -> Self {
        Self::TokenStorage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_token_round_trips_through_a_sealed_file_and_is_removed() {
        let folder =
            std::env::temp_dir().join(format!("english-trainer-notion-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let store = EncryptedTokenStore::in_folder(&folder);
        assert_eq!(store.read().unwrap(), None);
        let token = NotionToken::parse("ntn_example_token_value").unwrap();
        store.write(&token).unwrap();
        let bytes = std::fs::read(folder.join(FILE_NAME)).unwrap();
        assert!(!bytes
            .windows(token.expose().len())
            .any(|window| window == token.expose().as_bytes()));
        assert_eq!(store.read().unwrap(), Some(token));
        store.remove().unwrap();
        assert_eq!(store.read().unwrap(), None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
