use crate::core::sealed_file::{self, SealedFileError};
use crate::gemini_key::{error::GeminiKeyError, ports::KeyStore};
use std::path::{Path, PathBuf};

const FILE_NAME: &str = "gemini-api-key.enc";
const CONTEXT: &[u8] = b"english-trainer/gemini-api-key/v1";

pub struct EncryptedFileStore {
    path: PathBuf,
}

impl EncryptedFileStore {
    pub fn in_folder(app_data: &Path) -> Self {
        Self {
            path: app_data.join(FILE_NAME),
        }
    }
}

impl KeyStore for EncryptedFileStore {
    fn exists(&self) -> Result<bool, GeminiKeyError> {
        Ok(self.path.is_file())
    }

    fn read(&self) -> Result<Option<String>, GeminiKeyError> {
        Ok(sealed_file::read(&self.path, &device_secret()?, CONTEXT)?)
    }

    fn write(&self, key: &str) -> Result<(), GeminiKeyError> {
        Ok(sealed_file::write(
            &self.path,
            &device_secret()?,
            CONTEXT,
            key,
        )?)
    }

    fn remove(&self) -> Result<(), GeminiKeyError> {
        Ok(sealed_file::remove(&self.path)?)
    }
}

fn device_secret() -> Result<[u8; 32], GeminiKeyError> {
    Ok(sealed_file::device_secret(CONTEXT)?)
}

impl From<SealedFileError> for GeminiKeyError {
    fn from(error: SealedFileError) -> Self {
        match error {
            SealedFileError::Storage { operation, source } => Self::Storage { operation, source },
            SealedFileError::DeviceSecret => Self::DeviceSecret,
            SealedFileError::Encryption => Self::Encryption,
            SealedFileError::Unreadable => Self::Unreadable,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const KEY: &str = "AIzaSyExampleExampleExample1";
    const FORMAT_VERSION: u8 = 1;

    fn read_key(path: &Path, secret: &[u8; 32]) -> Result<Option<String>, GeminiKeyError> {
        Ok(sealed_file::read(path, secret, CONTEXT)?)
    }

    fn write_key(path: &Path, secret: &[u8; 32], key: &str) -> Result<(), GeminiKeyError> {
        Ok(sealed_file::write(path, secret, CONTEXT, key)?)
    }

    fn a_device_secret() -> [u8; 32] {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret).unwrap();
        secret
    }

    fn temp_key_file(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("english-trainer-key-{name}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        dir.join(FILE_NAME)
    }

    #[test]
    fn saved_key_round_trips_and_is_not_stored_in_plain_text() {
        let path = temp_key_file("round-trip");
        let secret = a_device_secret();
        write_key(&path, &secret, KEY).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert!(!bytes
            .windows(KEY.len())
            .any(|window| window == KEY.as_bytes()));
        assert_eq!(read_key(&path, &secret).unwrap().as_deref(), Some(KEY));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_file_from_another_computer_or_a_damaged_file_is_rejected() {
        let path = temp_key_file("foreign");
        let this_computer = a_device_secret();
        let another_computer = a_device_secret();
        write_key(&path, &this_computer, KEY).unwrap();
        assert!(matches!(
            read_key(&path, &another_computer),
            Err(GeminiKeyError::Unreadable)
        ));
        fs::write(&path, [FORMAT_VERSION, 1, 2, 3]).unwrap();
        assert!(matches!(
            read_key(&path, &this_computer),
            Err(GeminiKeyError::Unreadable)
        ));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_missing_file_means_no_key() {
        let path = temp_key_file("missing");
        assert_eq!(read_key(&path, &a_device_secret()).unwrap(), None);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    fn from_hex(hex: &str) -> Vec<u8> {
        (0..hex.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&hex[index..index + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn the_device_secret_derivation_is_unchanged() {
        assert_eq!(
            sealed_file::secret_for(CONTEXT, " 0000-MACHINE-ID\n").to_vec(),
            from_hex("41fc43aa10b54af15c63937ca490e6dde4f2cfb9cf26df30db9b7e9cbf55a48f")
        );
    }

    #[test]
    fn a_key_file_written_by_the_previous_crypto_crates_still_reads() {
        let path = temp_key_file("previous-format");
        fs::write(
            &path,
            from_hex(
                "01090909090909090909090909bd3081b6b777cecbb21f6079ae94d3b40c4524e24f690cf62fdb5be42d6f2e2e602bc264be0a63f7357cb0895d3f",
            ),
        )
        .unwrap();
        assert_eq!(
            read_key(&path, &[7u8; 32]).unwrap().as_deref(),
            Some("AIzaSyKnownAnswerKnownAnswer01")
        );
        assert!(matches!(
            read_key(&path, &[8u8; 32]),
            Err(GeminiKeyError::Unreadable)
        ));
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn device_secret_is_stable_on_this_computer() {
        assert_eq!(device_secret().unwrap(), device_secret().unwrap());
    }

    #[test]
    fn removing_a_missing_file_succeeds() {
        let path = temp_key_file("remove-missing");
        let store = EncryptedFileStore { path: path.clone() };
        assert!(store.remove().is_ok());
        assert!(!store.exists().unwrap());
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
