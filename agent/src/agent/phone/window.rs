//! How long the FIBER takes a phone after *Set up from the phone* (`docs/ble.md`, "Who may talk",
//! D35): 5 minutes from the press until a phone has paired, then 5 minutes without a request, and
//! 30 minutes from the press at the most.

use std::time::Duration;

use tokio::time::Instant;

/// From the press until a phone has paired. Connecting and reading `info` do not count.
pub const UNTIL_PAIRED: Duration = Duration::from_secs(5 * 60);
/// Once paired: without a request.
pub const IDLE: Duration = Duration::from_secs(5 * 60);
/// From the press, however busy the phone: so that one phone cannot hold the FIBER.
pub const AT_MOST: Duration = Duration::from_secs(30 * 60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    opened: Instant,
    /// A phone has paired, or a request came, which only a paired link can send.
    paired: bool,
    /// The last request that came or was answered.
    last: Instant,
    /// Requests not answered yet: the window stays open while there is one.
    in_flight: u32,
}

impl Window {
    pub fn open(now: Instant) -> Self {
        Window {
            opened: now,
            paired: false,
            last: now,
            in_flight: 0,
        }
    }

    /// When the window closes, as things stand.
    pub fn until(&self) -> Instant {
        let at_most = self.opened + AT_MOST;
        let soft = if !self.paired {
            self.opened + UNTIL_PAIRED
        } else if self.in_flight > 0 {
            at_most
        } else {
            self.last + IDLE
        };
        soft.min(at_most)
    }

    pub fn is_over(&self, now: Instant) -> bool {
        now >= self.until()
    }

    pub fn paired(&mut self, now: Instant) {
        if !self.paired {
            self.paired = true;
            self.last = now;
        }
    }

    pub fn request_came(&mut self, now: Instant) {
        self.paired(now);
        self.in_flight += 1;
        self.last = now;
    }

    pub fn request_answered(&mut self, now: Instant) {
        self.in_flight = self.in_flight.saturating_sub(1);
        self.last = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn five_minutes_from_the_press_until_paired() {
        let t0 = Instant::now();
        let window = Window::open(t0);
        assert_eq!(window.until(), t0 + 5 * MIN);
        assert!(!window.is_over(t0 + 5 * MIN - Duration::from_secs(1)));
        assert!(window.is_over(t0 + 5 * MIN));
    }

    #[test]
    fn once_paired_five_minutes_without_a_request() {
        let t0 = Instant::now();
        let mut window = Window::open(t0);
        window.paired(t0 + 4 * MIN);
        assert_eq!(window.until(), t0 + 9 * MIN);
        // A second word of pairing changes nothing.
        window.paired(t0 + 8 * MIN);
        assert_eq!(window.until(), t0 + 9 * MIN);
        window.request_came(t0 + 8 * MIN);
        window.request_answered(t0 + 8 * MIN + Duration::from_secs(1));
        assert_eq!(window.until(), t0 + 13 * MIN + Duration::from_secs(1));
    }

    #[test]
    fn a_request_counts_until_its_answer() {
        // A wifi.connect sent at 4:59 does not lose its answer.
        let t0 = Instant::now();
        let mut window = Window::open(t0);
        window.request_came(t0 + 4 * MIN + Duration::from_secs(59));
        assert!(!window.is_over(t0 + 20 * MIN));
        window.request_answered(t0 + 20 * MIN);
        assert_eq!(window.until(), t0 + 25 * MIN);
    }

    #[test]
    fn a_request_without_a_pairing_seen_is_a_paired_link() {
        // A phone that kept its bond does not pair again: its first request says it is paired.
        let t0 = Instant::now();
        let mut window = Window::open(t0);
        window.request_came(t0 + MIN);
        window.request_answered(t0 + MIN);
        assert_eq!(window.until(), t0 + 6 * MIN);
    }

    #[test]
    fn thirty_minutes_at_the_most() {
        let t0 = Instant::now();
        let mut window = Window::open(t0);
        for minute in 1..40 {
            window.request_came(t0 + minute * MIN);
            window.request_answered(t0 + minute * MIN);
        }
        assert_eq!(window.until(), t0 + 30 * MIN);
        let mut busy = Window::open(t0);
        busy.request_came(t0 + MIN);
        assert_eq!(busy.until(), t0 + 30 * MIN);
    }
}
