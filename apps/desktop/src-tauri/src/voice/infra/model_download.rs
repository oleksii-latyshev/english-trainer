use crate::core::download::{hex, http_client, ChunkReader, CHUNK_BYTES};
use crate::voice::{
    domain::{VoiceModelProgress, VoiceModelSource, SUPERTONIC_MODEL},
    error::VoiceError,
    ports::VoiceModelStore,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

const PROGRESS_STEPS: u64 = 200;
const MAX_EXTRACTED_BYTES: u64 = 1024 * 1024 * 1024;
const PARTIAL_SUFFIX: &str = ".tar.bz2.partial";
const STAGING_SUFFIX: &str = ".extracting";

pub struct VoiceModelFiles {
    app_data: PathBuf,
}

impl VoiceModelFiles {
    pub fn new(app_data: PathBuf) -> Self {
        Self { app_data }
    }
}

pub fn models_root(app_data: &Path) -> PathBuf {
    app_data.join("voice-models")
}

pub fn model_directory(app_data: &Path) -> PathBuf {
    models_root(app_data).join(SUPERTONIC_MODEL.directory)
}

fn failed(message: &str) -> VoiceError {
    VoiceError::DownloadFailed(message.into())
}

fn interrupted() -> VoiceError {
    failed("The voice download was interrupted. Check your connection and try again.")
}

fn partial_path(root: &Path, source: &VoiceModelSource) -> PathBuf {
    root.join(format!("{}{PARTIAL_SUFFIX}", source.directory))
}

fn staging_path(root: &Path, source: &VoiceModelSource) -> PathBuf {
    root.join(format!("{}{STAGING_SUFFIX}", source.directory))
}

fn open_download(
    source: &VoiceModelSource,
    resume_from: u64,
) -> Result<reqwest::blocking::Response, VoiceError> {
    let client =
        http_client().ok_or_else(|| failed("The download could not be prepared. Please retry."))?;
    let mut request = client.get(source.url);
    if resume_from > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={resume_from}-"));
    }
    let response = request.send().map_err(|_| {
        failed("The voice could not be downloaded. Check your connection and try again.")
    })?;
    if !response.status().is_success() {
        return Err(failed(
            "The voice server did not provide the file. Please try again later.",
        ));
    }
    Ok(response)
}

impl VoiceModelStore for VoiceModelFiles {
    fn is_installed(&self) -> bool {
        model_directory(&self.app_data).is_dir()
    }

    fn download(
        &self,
        cancel: &AtomicBool,
        on_progress: &mut dyn FnMut(VoiceModelProgress),
    ) -> Result<(), VoiceError> {
        let source = SUPERTONIC_MODEL;
        let root = models_root(&self.app_data);
        fs::create_dir_all(&root).map_err(|_| {
            failed("The voices folder could not be created. Check its permissions.")
        })?;
        let partial = partial_path(&root, &source);
        let kept = fs::metadata(&partial).map_or(0, |metadata| metadata.len());
        let response = open_download(&source, kept)?;
        let resume_from = if kept > 0 && response.status().as_u16() == 206 {
            kept
        } else {
            0
        };
        let reader = ChunkReader::spawn(response, cancel);
        fetch_archive(reader, &partial, resume_from, &source, cancel, on_progress)?;
        install_archive(&partial, &root, &source)
    }
}

fn hash_prefix(partial: &Path, length: u64) -> Option<Sha256> {
    let mut file = fs::File::open(partial).ok()?.take(length);
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK_BYTES];
    let mut hashed = 0;
    loop {
        let count = file.read(&mut buffer).ok()?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        hashed += count as u64;
    }
    (hashed == length).then_some(hasher)
}

fn open_partial(partial: &Path, resume_from: u64) -> Result<(fs::File, Sha256, u64), VoiceError> {
    let save_failed = || failed("The voice could not be written to disk. Check the free space.");
    if resume_from > 0 {
        if let Some(hasher) = hash_prefix(partial, resume_from) {
            let file = fs::OpenOptions::new()
                .write(true)
                .open(partial)
                .map_err(|_| save_failed())?;
            file.set_len(resume_from).map_err(|_| save_failed())?;
            let mut file = file;
            std::io::Seek::seek(&mut file, std::io::SeekFrom::End(0)).map_err(|_| save_failed())?;
            return Ok((file, hasher, resume_from));
        }
    }
    let file = fs::File::create(partial).map_err(|_| save_failed())?;
    Ok((file, Sha256::new(), 0))
}

pub(super) fn fetch_archive(
    mut reader: impl Read,
    partial: &Path,
    resume_from: u64,
    source: &VoiceModelSource,
    cancel: &AtomicBool,
    on_progress: &mut dyn FnMut(VoiceModelProgress),
) -> Result<(), VoiceError> {
    let save_failed = || failed("The voice could not be written to disk. Check the free space.");
    let (mut file, mut hasher, mut downloaded) = open_partial(partial, resume_from)?;
    let step = (source.size_bytes / PROGRESS_STEPS).max(1);
    let mut reported = downloaded;
    let progress = |downloaded_bytes| VoiceModelProgress {
        downloaded_bytes,
        total_bytes: source.size_bytes,
    };
    on_progress(progress(downloaded));
    let mut buffer = vec![0u8; CHUNK_BYTES];
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(VoiceError::DownloadCancelled);
        }
        let count = reader.read(&mut buffer).map_err(|_| {
            if cancel.load(Ordering::Acquire) {
                VoiceError::DownloadCancelled
            } else {
                interrupted()
            }
        })?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
        file.write_all(&buffer[..count])
            .map_err(|_| save_failed())?;
        downloaded += count as u64;
        if downloaded > source.size_bytes {
            break;
        }
        if downloaded - reported >= step {
            reported = downloaded;
            on_progress(progress(downloaded));
        }
    }
    file.sync_all().map_err(|_| save_failed())?;
    drop(file);
    if downloaded < source.size_bytes {
        return Err(interrupted());
    }
    if downloaded != source.size_bytes || hex(&hasher.finalize()) != source.sha256 {
        let _ = fs::remove_file(partial);
        return Err(failed(
            "The downloaded voice did not match its checksum and was discarded. Please try again.",
        ));
    }
    on_progress(progress(downloaded));
    Ok(())
}

fn safe_relative_path(
    path: &Path,
    source: &VoiceModelSource,
) -> Result<Option<PathBuf>, VoiceError> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part),
            Component::CurDir => {}
            _ => return Err(unsafe_archive()),
        }
    }
    let mut parts = parts.into_iter();
    match parts.next() {
        None => Ok(None),
        Some(top) if top == source.directory => {
            let relative: PathBuf = parts.collect();
            Ok((!relative.as_os_str().is_empty()).then_some(relative))
        }
        Some(_) => Err(unsafe_archive()),
    }
}

fn unsafe_archive() -> VoiceError {
    failed("The downloaded voice archive was not safe to unpack and was discarded.")
}

fn unpack_failed() -> VoiceError {
    failed("The voice could not be unpacked. Check the free space and try again.")
}

fn unpack_into(
    archive: &Path,
    staging: &Path,
    source: &VoiceModelSource,
) -> Result<(), VoiceError> {
    let file = fs::File::open(archive).map_err(|_| unpack_failed())?;
    let mut tarball = tar::Archive::new(bzip2::read::BzDecoder::new(file));
    let mut total: u64 = 0;
    let mut files = 0;
    for entry in tarball.entries().map_err(|_| unpack_failed())? {
        let mut entry = entry.map_err(|_| unpack_failed())?;
        let kind = entry.header().entry_type();
        let path = entry.path().map_err(|_| unsafe_archive())?.into_owned();
        let Some(relative) = safe_relative_path(&path, source)? else {
            continue;
        };
        let destination = staging.join(relative);
        if kind.is_dir() {
            fs::create_dir_all(&destination).map_err(|_| unpack_failed())?;
        } else if kind.is_file() {
            total = total.saturating_add(entry.size());
            if total > MAX_EXTRACTED_BYTES {
                return Err(unsafe_archive());
            }
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).map_err(|_| unpack_failed())?;
            }
            entry.unpack(&destination).map_err(|_| unpack_failed())?;
            files += 1;
        } else {
            return Err(unsafe_archive());
        }
    }
    if files == 0 {
        return Err(unsafe_archive());
    }
    Ok(())
}

pub(super) fn install_archive(
    archive: &Path,
    root: &Path,
    source: &VoiceModelSource,
) -> Result<(), VoiceError> {
    let staging = staging_path(root, source);
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|_| unpack_failed())?;
    if let Err(error) = unpack_into(archive, &staging, source) {
        let _ = fs::remove_dir_all(&staging);
        let _ = fs::remove_file(archive);
        return Err(error);
    }
    let target = root.join(source.directory);
    let _ = fs::remove_dir_all(&target);
    fs::rename(&staging, &target).map_err(|_| {
        let _ = fs::remove_dir_all(&staging);
        unpack_failed()
    })?;
    let _ = fs::remove_file(archive);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::agy::runner::ScratchDirectory;

    const DIRECTORY: &str = "voice-model";

    fn archive_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut builder = tar::Builder::new(Vec::new());
        for (name, content) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_entry_type(tar::EntryType::Regular);
            let raw = header.as_old_mut();
            raw.name[..name.len()].copy_from_slice(name.as_bytes());
            header.set_cksum();
            builder.append(&header, *content).unwrap();
        }
        let tarball = builder.into_inner().unwrap();
        let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
        encoder.write_all(&tarball).unwrap();
        encoder.finish().unwrap()
    }

    fn good_archive() -> Vec<u8> {
        archive_of(&[
            ("voice-model/model.onnx", b"weights"),
            ("voice-model/voices/F1.bin", b"voice"),
        ])
    }

    fn source_of(archive: &[u8]) -> VoiceModelSource {
        VoiceModelSource {
            directory: DIRECTORY,
            url: "https://example.invalid/voice.tar.bz2",
            sha256: Box::leak(hex(&Sha256::digest(archive)).into_boxed_str()),
            size_bytes: archive.len() as u64,
        }
    }

    fn fetch(
        archive: &[u8],
        root: &Path,
        source: &VoiceModelSource,
        resume_from: u64,
    ) -> Result<(), VoiceError> {
        fs::create_dir_all(root).unwrap();
        fetch_archive(
            archive,
            &partial_path(root, source),
            resume_from,
            source,
            &AtomicBool::new(false),
            &mut |_| {},
        )
    }

    fn install(archive: &[u8], root: &Path, source: &VoiceModelSource) -> Result<(), VoiceError> {
        fetch(archive, root, source, 0)?;
        install_archive(&partial_path(root, source), root, source)
    }

    #[test]
    fn a_matching_download_is_unpacked_into_the_model_folder_and_the_archive_is_removed() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let source = source_of(&archive);
        let mut events = Vec::new();
        fs::create_dir_all(&root).unwrap();
        fetch_archive(
            archive.as_slice(),
            &partial_path(&root, &source),
            0,
            &source,
            &AtomicBool::new(false),
            &mut |progress| events.push(progress.downloaded_bytes),
        )
        .unwrap();
        install_archive(&partial_path(&root, &source), &root, &source).unwrap();
        assert_eq!(
            fs::read(root.join(DIRECTORY).join("model.onnx")).unwrap(),
            b"weights"
        );
        assert_eq!(
            fs::read(root.join(DIRECTORY).join("voices/F1.bin")).unwrap(),
            b"voice"
        );
        assert!(!partial_path(&root, &source).exists());
        assert!(!staging_path(&root, &source).exists());
        assert_eq!(events.first(), Some(&0));
        assert_eq!(events.last(), Some(&(archive.len() as u64)));
    }

    #[test]
    fn a_checksum_mismatch_discards_the_archive_and_installs_nothing() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let mut source = source_of(&archive);
        source.sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        let result = install(&archive, &root, &source);
        assert!(
            matches!(result, Err(VoiceError::DownloadFailed(message)) if message.contains("checksum"))
        );
        assert!(!partial_path(&root, &source).exists());
        assert!(!root.join(DIRECTORY).exists());
    }

    #[test]
    fn an_interrupted_download_keeps_the_partial_archive_and_installs_nothing() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let source = source_of(&archive);
        let result = fetch(&archive[..20], &root, &source, 0);
        assert!(matches!(result, Err(VoiceError::DownloadFailed(_))));
        assert_eq!(
            fs::read(partial_path(&root, &source)).unwrap(),
            &archive[..20]
        );
        assert!(!root.join(DIRECTORY).exists());
    }

    #[test]
    fn a_cancelled_download_can_resume_from_the_kept_bytes_and_still_verifies_everything() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let source = source_of(&archive);
        fs::create_dir_all(&root).unwrap();
        let cancel = AtomicBool::new(false);
        let first = fetch_archive(
            &archive[..30],
            &partial_path(&root, &source),
            0,
            &source,
            &cancel,
            &mut |progress| {
                if progress.downloaded_bytes == 0 {
                    cancel.store(true, Ordering::Release);
                }
            },
        );
        assert_eq!(first, Err(VoiceError::DownloadCancelled));
        fs::write(partial_path(&root, &source), &archive[..30]).unwrap();
        let mut events = Vec::new();
        fetch_archive(
            &archive[30..],
            &partial_path(&root, &source),
            30,
            &source,
            &AtomicBool::new(false),
            &mut |progress| events.push(progress.downloaded_bytes),
        )
        .unwrap();
        assert_eq!(events.first(), Some(&30));
        install_archive(&partial_path(&root, &source), &root, &source).unwrap();
        assert!(root.join(DIRECTORY).join("model.onnx").is_file());
    }

    #[test]
    fn resuming_on_top_of_corrupted_bytes_is_caught_by_the_checksum_and_discarded() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let source = source_of(&archive);
        let mut kept = archive[..30].to_vec();
        kept[5] ^= 0xff;
        fs::create_dir_all(&root).unwrap();
        fs::write(partial_path(&root, &source), &kept).unwrap();
        let result = fetch(&archive[30..], &root, &source, 30);
        assert!(matches!(result, Err(VoiceError::DownloadFailed(_))));
        assert!(!partial_path(&root, &source).exists());
    }

    #[test]
    fn a_stale_partial_file_is_replaced_when_the_download_starts_from_zero() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = good_archive();
        let source = source_of(&archive);
        fs::create_dir_all(&root).unwrap();
        fs::write(partial_path(&root, &source), b"short").unwrap();
        install(&archive, &root, &source).unwrap();
        assert!(root.join(DIRECTORY).join("model.onnx").is_file());
    }

    #[test]
    fn an_archive_that_climbs_out_of_the_models_folder_is_rejected_and_leaves_nothing() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let archive = archive_of(&[
            ("voice-model/model.onnx", b"weights"),
            ("voice-model/../../escaped.txt", b"gotcha"),
        ]);
        let source = source_of(&archive);
        let result = install(&archive, &root, &source);
        assert!(
            matches!(result, Err(VoiceError::DownloadFailed(message)) if message.contains("not safe"))
        );
        assert!(!directory.path().join("escaped.txt").exists());
        assert!(!root.join("escaped.txt").exists());
        assert!(!root.join(DIRECTORY).exists());
        assert!(!staging_path(&root, &source).exists());
    }

    #[test]
    fn absolute_paths_and_files_outside_the_model_folder_are_rejected() {
        for name in ["/etc/escaped.txt", "other-folder/model.onnx"] {
            let directory = ScratchDirectory::new().unwrap();
            let root = models_root(directory.path());
            let archive = archive_of(&[(name, b"x")]);
            let source = source_of(&archive);
            assert!(install(&archive, &root, &source).is_err(), "{name}");
            assert!(!root.join(DIRECTORY).exists());
        }
    }

    #[test]
    fn links_inside_the_archive_are_rejected() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_cksum();
        builder
            .append_link(&mut header, "voice-model/link", "/etc/passwd")
            .unwrap();
        let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::fast());
        encoder.write_all(&builder.into_inner().unwrap()).unwrap();
        let archive = encoder.finish().unwrap();
        let source = source_of(&archive);
        assert!(install(&archive, &root, &source).is_err());
        assert!(!root.join(DIRECTORY).exists());
    }

    #[test]
    fn a_failed_install_keeps_a_model_that_was_already_there() {
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        fs::create_dir_all(root.join(DIRECTORY)).unwrap();
        fs::write(root.join(DIRECTORY).join("model.onnx"), b"installed").unwrap();
        let archive = good_archive();
        let mut source = source_of(&archive);
        source.sha256 = "0000000000000000000000000000000000000000000000000000000000000000";
        assert!(install(&archive, &root, &source).is_err());
        assert_eq!(
            fs::read(root.join(DIRECTORY).join("model.onnx")).unwrap(),
            b"installed"
        );
    }

    #[test]
    fn the_voice_counts_as_installed_only_when_its_folder_exists() {
        let directory = ScratchDirectory::new().unwrap();
        let files = VoiceModelFiles::new(directory.path().to_path_buf());
        assert!(!files.is_installed());
        let root = models_root(directory.path());
        fs::create_dir_all(&root).unwrap();
        fs::write(
            partial_path(&root, &SUPERTONIC_MODEL),
            b"half of the archive",
        )
        .unwrap();
        fs::create_dir_all(staging_path(&root, &SUPERTONIC_MODEL)).unwrap();
        assert!(!files.is_installed());
        fs::create_dir_all(model_directory(directory.path())).unwrap();
        assert!(files.is_installed());
    }

    #[test]
    #[ignore = "Unpacks the real pinned archive named by ENG_TRAINER_VOICE_ARCHIVE"]
    fn the_real_pinned_archive_unpacks_with_every_model_file() {
        let archive = PathBuf::from(std::env::var_os("ENG_TRAINER_VOICE_ARCHIVE").unwrap());
        let directory = ScratchDirectory::new().unwrap();
        let root = models_root(directory.path());
        fs::create_dir_all(&root).unwrap();
        let copy = partial_path(&root, &SUPERTONIC_MODEL);
        fs::copy(archive, &copy).unwrap();
        install_archive(&copy, &root, &SUPERTONIC_MODEL).unwrap();
        for file in [
            "tts.json",
            "voice.bin",
            "vocoder.int8.onnx",
            "text_encoder.int8.onnx",
        ] {
            assert!(
                model_directory(directory.path()).join(file).is_file(),
                "{file}"
            );
        }
    }
}
