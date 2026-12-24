use crate::check_in::{domain::NudgeKind, ports::Nudger};
use std::sync::Arc;

pub struct ChoosingNudger {
    notification: Arc<dyn Nudger>,
    card: Arc<dyn Nudger>,
}

impl ChoosingNudger {
    pub fn new(notification: Arc<dyn Nudger>, card: Arc<dyn Nudger>) -> Self {
        Self { notification, card }
    }
}

impl Nudger for ChoosingNudger {
    fn ask_permission(&self) {
        self.notification.ask_permission();
    }

    fn ask_focus_access(&self) {
        self.card.ask_focus_access();
    }

    fn nudge(&self, kind: NudgeKind, body: &str, as_card: bool) {
        if as_card {
            self.card.nudge(kind, body, true);
        } else {
            self.notification.nudge(kind, body, false);
        }
    }

    fn withdraw(&self) {
        self.notification.withdraw();
        self.card.withdraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder {
        nudges: Mutex<Vec<NudgeKind>>,
        withdrawals: Mutex<u32>,
        focus_asks: Mutex<u32>,
    }

    impl Nudger for Recorder {
        fn ask_permission(&self) {}
        fn ask_focus_access(&self) {
            if let Ok(mut asks) = self.focus_asks.lock() {
                *asks += 1;
            }
        }
        fn nudge(&self, kind: NudgeKind, _body: &str, _as_card: bool) {
            if let Ok(mut nudges) = self.nudges.lock() {
                nudges.push(kind);
            }
        }
        fn withdraw(&self) {
            if let Ok(mut withdrawals) = self.withdrawals.lock() {
                *withdrawals += 1;
            }
        }
    }

    fn pair() -> (Arc<Recorder>, Arc<Recorder>, ChoosingNudger) {
        let notification = Arc::new(Recorder::default());
        let card = Arc::new(Recorder::default());
        let nudger = ChoosingNudger::new(notification.clone(), card.clone());
        (notification, card, nudger)
    }

    #[test]
    fn a_card_prompt_goes_to_the_card_and_posts_no_notification() {
        let (notification, card, nudger) = pair();
        nudger.nudge(NudgeKind::SelfTalk, "body", true);
        assert_eq!(
            card.nudges.lock().map(|n| n.clone()).ok(),
            Some(vec![NudgeKind::SelfTalk])
        );
        assert_eq!(notification.nudges.lock().map(|n| n.len()).ok(), Some(0));
    }

    #[test]
    fn a_prompt_without_the_card_stays_a_notification() {
        let (notification, card, nudger) = pair();
        nudger.nudge(NudgeKind::Construction, "body", false);
        assert_eq!(
            notification.nudges.lock().map(|n| n.clone()).ok(),
            Some(vec![NudgeKind::Construction])
        );
        assert_eq!(card.nudges.lock().map(|n| n.len()).ok(), Some(0));
    }

    #[test]
    fn withdrawing_clears_both_and_focus_access_belongs_to_the_card() {
        let (notification, card, nudger) = pair();
        nudger.withdraw();
        nudger.ask_focus_access();
        assert_eq!(notification.withdrawals.lock().map(|n| *n).ok(), Some(1));
        assert_eq!(card.withdrawals.lock().map(|n| *n).ok(), Some(1));
        assert_eq!(card.focus_asks.lock().map(|n| *n).ok(), Some(1));
        assert_eq!(notification.focus_asks.lock().map(|n| *n).ok(), Some(0));
    }
}
