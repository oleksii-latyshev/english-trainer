use super::crutch_service::CrutchService;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread;

struct Control {
    is_kicked: bool,
    is_shut_down: bool,
}

struct Shared {
    service: CrutchService,
    on_update: Box<dyn Fn(u64) + Send + Sync>,
    control: Mutex<Control>,
    wake: Condvar,
}

pub struct CrutchQueue {
    shared: Arc<Shared>,
}

#[derive(Clone)]
pub struct CrutchKicker {
    shared: Arc<Shared>,
}

impl CrutchQueue {
    pub fn start(
        service: CrutchService,
        on_update: impl Fn(u64) + Send + Sync + 'static,
    ) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            service,
            on_update: Box::new(on_update),
            control: Mutex::new(Control {
                is_kicked: true,
                is_shut_down: false,
            }),
            wake: Condvar::new(),
        });
        let running = shared.clone();
        thread::Builder::new()
            .name("crutch-phrases".into())
            .spawn(move || running.run())?;
        Ok(Self { shared })
    }

    pub fn kicker(&self) -> CrutchKicker {
        CrutchKicker {
            shared: self.shared.clone(),
        }
    }
}

impl CrutchKicker {
    pub fn kick(&self) {
        self.shared.control().is_kicked = true;
        self.shared.wake.notify_all();
    }
}

impl Drop for CrutchQueue {
    fn drop(&mut self) {
        self.shared.control().is_shut_down = true;
        self.shared.wake.notify_all();
    }
}

impl Shared {
    fn control(&self) -> MutexGuard<'_, Control> {
        self.control
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn run(&self) {
        while self.wait_for_work() {
            match self.service.refresh() {
                Ok(Some(session_id)) => (self.on_update)(session_id),
                Ok(None) => {}
                Err(error) => crate::diagnostics::log(
                    "crutches",
                    format_args!("Could not refresh crutch phrases: {error}"),
                ),
            }
        }
    }

    fn wait_for_work(&self) -> bool {
        let mut control = self.control();
        loop {
            if control.is_shut_down {
                return false;
            }
            if control.is_kicked {
                control.is_kicked = false;
                return true;
            }
            control = self
                .wake
                .wait(control)
                .unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversation::SessionStore;
    use crate::crutches::infra::SessionCrutchStore;
    use crate::crutches::test_support::{crutch_json, talk, ScriptedJudge, NOW};
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn the_queue_refreshes_at_start_and_announces_the_new_target_once() {
        let sessions = SessionStore::default();
        let mut latest = 0;
        for _ in 0..3 {
            latest = talk(&sessions, &[("when we speak about", 3)], 60);
        }
        let service = CrutchService::new(
            Arc::new(SessionCrutchStore::new(sessions.clone())),
            Arc::new(ScriptedJudge::answering(vec![crutch_json(
                "when we speak about",
                &["talking about", "when it comes to"],
            )])),
            || NOW,
        );
        let (sender, receiver) = mpsc::channel();
        let queue = CrutchQueue::start(service, move |session_id| {
            let _ = sender.send(session_id);
        })
        .unwrap();

        assert_eq!(
            receiver.recv_timeout(Duration::from_secs(10)).unwrap(),
            latest
        );
        queue.kicker().kick();
        assert!(receiver.recv_timeout(Duration::from_millis(300)).is_err());
    }
}
