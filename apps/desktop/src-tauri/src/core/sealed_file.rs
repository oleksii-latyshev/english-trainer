use chacha20poly1305::{
    aead::{Aead, KeyInit, Payload},
    ChaCha20Poly1305, Key, Nonce,
};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use thiserror::Error;

const FORMAT_VERSION: u8 = 1;
const NONCE_LEN: usize = 12;

#[derive(Debug, Error)]
pub enum SealedFileError {
    #[error("could not {operation} the sealed file")]
    Storage {
        operation: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("could not derive this computer's secret")]
    DeviceSecret,
    #[error("could not encrypt the secret")]
    Encryption,
    #[error("the sealed file cannot be decrypted on this computer")]
    Unreadable,
}

pub fn device_secret(context: &[u8]) -> Result<[u8; 32], SealedFileError> {
    let machine_id = machine_uid::get().map_err(|_| SealedFileError::DeviceSecret)?;
    Ok(secret_for(context, &machine_id))
}

pub fn secret_for(context: &[u8], machine_id: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(context);
    hasher.update(machine_id.trim().as_bytes());
    hasher.finalize().into()
}

fn cipher(secret: &[u8; 32]) -> ChaCha20Poly1305 {
    ChaCha20Poly1305::new(&Key::from(*secret))
}

pub fn remove(path: &Path) -> Result<(), SealedFileError> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(SealedFileError::Storage {
            operation: "remove",
            source,
        }),
    }
}

pub fn read(
    path: &Path,
    secret: &[u8; 32],
    context: &[u8],
) -> Result<Option<String>, SealedFileError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(source) => {
            return Err(SealedFileError::Storage {
                operation: "read",
                source,
            })
        }
    };
    let Some((&FORMAT_VERSION, rest)) = bytes.split_first() else {
        return Err(SealedFileError::Unreadable);
    };
    if rest.len() <= NONCE_LEN {
        return Err(SealedFileError::Unreadable);
    }
    let (nonce, sealed) = rest.split_at(NONCE_LEN);
    let nonce = Nonce::try_from(nonce).map_err(|_| SealedFileError::Unreadable)?;
    let plain = cipher(secret)
        .decrypt(
            &nonce,
            Payload {
                msg: sealed,
                aad: context,
            },
        )
        .map_err(|_| SealedFileError::Unreadable)?;
    String::from_utf8(plain)
        .map(Some)
        .map_err(|_| SealedFileError::Unreadable)
}

pub fn write(
    path: &Path,
    secret: &[u8; 32],
    context: &[u8],
    text: &str,
) -> Result<(), SealedFileError> {
    let mut nonce = [0u8; NONCE_LEN];
    getrandom::fill(&mut nonce).map_err(|_| SealedFileError::Encryption)?;
    let sealed = cipher(secret)
        .encrypt(
            &Nonce::from(nonce),
            Payload {
                msg: text.as_bytes(),
                aad: context,
            },
        )
        .map_err(|_| SealedFileError::Encryption)?;
    let mut contents = Vec::with_capacity(1 + NONCE_LEN + sealed.len());
    contents.push(FORMAT_VERSION);
    contents.extend_from_slice(&nonce);
    contents.extend_from_slice(&sealed);

    replace_atomically(path, &contents).map_err(|source| SealedFileError::Storage {
        operation: "write",
        source,
    })
}

fn replace_atomically(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    let temporary = path.with_extension("tmp");
    let written = owner_only_file(&temporary)
        .and_then(|mut file| file.write_all(contents).and_then(|()| file.sync_all()))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        discard_leftover_temporary_file(&temporary);
    }
    written
}

fn discard_leftover_temporary_file(temporary: &Path) {
    let _ = fs::remove_file(temporary);
}

fn owner_only_file(path: &Path) -> std::io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}
