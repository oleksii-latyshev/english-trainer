use super::{
    domain::{VoiceModelOffer, VoiceModelProgress, SUPERTONIC_MODEL},
    error::VoiceError,
    ports::VoiceModelStore,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

#[derive(Clone)]
pub struct VoiceModelService {
    store: Arc<dyn VoiceModelStore>,
    downloading: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
}

struct DownloadGuard(Arc<AtomicBool>);

impl DownloadGuard {
    fn acquire(flag: &Arc<AtomicBool>) -> Option<Self> {
        (!flag.swap(true, Ordering::AcqRel)).then(|| Self(Arc::clone(flag)))
    }
}

impl Drop for DownloadGuard {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl VoiceModelService {
    pub fn new(store: impl VoiceModelStore + 'static) -> Self {
        Self {
            store: Arc::new(store),
            downloading: Arc::new(AtomicBool::new(false)),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn offer(&self) -> VoiceModelOffer {
        VoiceModelOffer {
            size_bytes: SUPERTONIC_MODEL.size_bytes,
            is_installed: self.store.is_installed(),
        }
    }

    pub fn download(
        &self,
        mut on_progress: impl FnMut(VoiceModelProgress),
    ) -> Result<(), VoiceError> {
        let _guard =
            DownloadGuard::acquire(&self.downloading).ok_or(VoiceError::DownloadInProgress)?;
        self.cancel.store(false, Ordering::Release);
        self.store.download(&self.cancel, &mut on_progress)
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeStore {
        installed: AtomicBool,
        outcome: Mutex<Option<VoiceError>>,
    }

    impl VoiceModelStore for Arc<FakeStore> {
        fn is_installed(&self) -> bool {
            self.installed.load(Ordering::Acquire)
        }

        fn download(
            &self,
            cancel: &AtomicBool,
            on_progress: &mut dyn FnMut(VoiceModelProgress),
        ) -> Result<(), VoiceError> {
            on_progress(VoiceModelProgress {
                downloaded_bytes: 1,
                total_bytes: 2,
            });
            if cancel.load(Ordering::Acquire) {
                return Err(VoiceError::DownloadCancelled);
            }
            match self.outcome.lock().map(|mut outcome| outcome.take()) {
                Ok(Some(error)) => Err(error),
                _ => {
                    self.installed.store(true, Ordering::Release);
                    Ok(())
                }
            }
        }
    }

    #[test]
    fn the_offer_says_not_installed_until_a_download_finishes() {
        let store = Arc::new(FakeStore::default());
        let service = VoiceModelService::new(Arc::clone(&store));
        assert!(!service.offer().is_installed);
        assert_eq!(service.offer().size_bytes, SUPERTONIC_MODEL.size_bytes);
        let mut steps = 0;
        service.download(|_| steps += 1).unwrap();
        assert_eq!(steps, 1);
        assert!(service.offer().is_installed);
    }

    #[test]
    fn a_failed_download_leaves_the_model_not_installed_and_can_be_retried() {
        let store = Arc::new(FakeStore::default());
        *store.outcome.lock().unwrap() = Some(VoiceError::DownloadFailed("offline".into()));
        let service = VoiceModelService::new(Arc::clone(&store));
        assert_eq!(
            service.download(|_| {}),
            Err(VoiceError::DownloadFailed("offline".into()))
        );
        assert!(!service.offer().is_installed);
        service.download(|_| {}).unwrap();
        assert!(service.offer().is_installed);
    }

    #[test]
    fn a_second_download_is_refused_while_one_runs_and_a_cancel_is_reset_by_the_next() {
        let store = Arc::new(FakeStore::default());
        let service = VoiceModelService::new(Arc::clone(&store));
        let guard = DownloadGuard::acquire(&service.downloading).unwrap();
        assert_eq!(
            service.download(|_| {}),
            Err(VoiceError::DownloadInProgress)
        );
        drop(guard);
        service.cancel();
        service.download(|_| {}).unwrap();
        assert!(service.offer().is_installed);
    }
}
