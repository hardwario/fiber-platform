//! The window in which a phone may set the FIBER up (`docs/ble.md`, "Who may talk"): how long it
//! stays open, and which phone it belongs to. Nothing here does I/O.

use std::time::Duration;

use tokio::time::Instant;

/// How long it stays open until a phone has paired, and then without a request (D35).
pub const IDLE: Duration = Duration::from_secs(5 * 60);
/// How long it stays open at most, however busy the phone.
pub const LONGEST: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    opened: Instant,
    /// When the 5 minutes were counted from last: the press, the pairing, an answer.
    since: Instant,
    /// A request is being answered: the 5 minutes do not run.
    busy: bool,
    /// The phone it belongs to while that is connected (its object in BlueZ).
    phone: Option<String>,
    paired: bool,
    /// The six digits to type into the phone.
    passkey: Option<u32>,
}

impl Window {
    pub fn open(now: Instant) -> Self {
        Window {
            opened: now,
            since: now,
            busy: false,
            phone: None,
            paired: false,
            passkey: None,
        }
    }

    /// When it closes, as things are.
    pub fn ends(&self, now: Instant) -> Instant {
        let idle = if self.busy { now } else { self.since };
        (idle + IDLE).min(self.opened + LONGEST)
    }

    /// A phone uses the service: whether the window is its. The first one takes it until it leaves.
    pub fn takes(&mut self, phone: &str) -> bool {
        match &self.phone {
            Some(known) => known == phone,
            None => {
                self.phone = Some(phone.to_owned());
                true
            }
        }
    }

    pub fn phone(&self) -> Option<&str> {
        self.phone.as_deref()
    }

    pub fn paired(&self) -> bool {
        self.paired
    }

    pub fn passkey(&self) -> Option<u32> {
        self.passkey
    }

    /// The digits to show, or none any more.
    pub fn show_passkey(&mut self, passkey: Option<u32>) {
        self.passkey = passkey;
    }

    /// The phone has paired: the 5 minutes start again.
    pub fn has_paired(&mut self, now: Instant) {
        self.paired = true;
        self.passkey = None;
        self.since = now;
    }

    /// A request came: only a paired phone can send one, also one that paired another day.
    pub fn asked(&mut self) {
        self.paired = true;
        self.passkey = None;
        self.busy = true;
    }

    /// The last request is answered: the 5 minutes start again.
    pub fn answered(&mut self, now: Instant) {
        self.busy = false;
        self.since = now;
    }

    /// The phone has left; the window waits for the next one, or for the same one, as long as it
    /// would have stayed open.
    pub fn left(&mut self) {
        self.phone = None;
        self.paired = false;
        self.passkey = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    #[tokio::test(start_paused = true)]
    async fn how_long_it_stays_open() {
        let start = Instant::now();
        let mut window = Window::open(start);
        // Connecting and reading `info` do not count.
        assert!(window.takes("/dev_A"));
        assert_eq!(window.ends(start + 4 * MINUTE), start + 5 * MINUTE);
        // Pairing does, and so does each answer, not the request itself.
        window.has_paired(start + 4 * MINUTE);
        assert_eq!(window.ends(start + 4 * MINUTE), start + 9 * MINUTE);
        window.asked();
        assert_eq!(window.ends(start + 8 * MINUTE), start + 13 * MINUTE);
        window.answered(start + 8 * MINUTE);
        assert_eq!(window.ends(start + 12 * MINUTE), start + 13 * MINUTE);
        // 30 minutes at most.
        window.asked();
        assert_eq!(window.ends(start + 29 * MINUTE), start + 30 * MINUTE);
        window.answered(start + 29 * MINUTE);
        assert_eq!(window.ends(start + 29 * MINUTE), start + 30 * MINUTE);
    }

    #[tokio::test(start_paused = true)]
    async fn one_phone_at_a_time() {
        let mut window = Window::open(Instant::now());
        assert!(window.takes("/dev_A"));
        assert!(window.takes("/dev_A"));
        assert!(!window.takes("/dev_B"));
        window.show_passkey(Some(4321));
        assert_eq!(window.passkey(), Some(4321));
        window.has_paired(Instant::now());
        assert_eq!(window.passkey(), None);
        assert!(window.paired());
        window.left();
        assert!(!window.paired());
        assert!(window.takes("/dev_B"));
        // One that paired another day shows it with its first request.
        window.asked();
        assert!(window.paired());
    }
}
