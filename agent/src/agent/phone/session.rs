//! The window and the phone in it: what Bluetooth says (a phone connected, paired, wrote a piece)
//! and what the front panel asks (open, close, forget), turned into what Bluetooth is told and
//! what the LCD shows. BlueZ is behind [`Bluetooth`], so the tests make it up.

use std::collections::VecDeque;
use std::future::Future;

use tokio::time::Instant;

use super::pieces::{Joiner, MTU_AT_LEAST, cut};
use super::window::Window;
use super::{Command, Shown};

/// What BlueZ tells the session. A device is its D-Bus object path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    Connected(String),
    Disconnected(String),
    /// A pairing with the passkey ended well.
    Paired(String),
    /// The passkey to show, for the phone to type in.
    Passkey(u32),
    /// The pairing the passkey was for ended, well or not.
    PasskeyDone,
    /// A write of `rpc_rx`, and the MTU of the link it came on.
    Piece {
        device: String,
        mtu: usize,
        bytes: Vec<u8>,
    },
}

/// What the session tells BlueZ.
pub trait Bluetooth {
    /// Advertising on, pairing allowed.
    fn open(&mut self) -> impl Future<Output = Result<(), String>> + Send;
    /// Advertising off, pairing refused, every link dropped.
    fn close(&mut self) -> impl Future<Output = ()> + Send;
    fn disconnect(&mut self, device: &str) -> impl Future<Output = ()> + Send;
    /// Removes every bond but this device's (D34).
    fn keep_only(&mut self, device: &str) -> impl Future<Output = ()> + Send;
    /// Removes every bond: *Forget the phone*.
    fn forget(&mut self) -> impl Future<Output = ()> + Send;
    /// A notification of `rpc_tx`.
    fn notify(&mut self, piece: Vec<u8>) -> impl Future<Output = ()> + Send;
}

pub struct Session<B: Bluetooth> {
    pub bluetooth: B,
    window: Option<Window>,
    /// The one phone connected (`docs/ble.md`: one phone at a time).
    phone: Option<String>,
    mtu: usize,
    joiner: Joiner,
    passkey: Option<u32>,
    /// Requests joined and not answered yet, in order.
    waiting: VecDeque<Vec<u8>>,
    /// Why the last open did not work, for the front panel.
    pub failed: Option<String>,
}

impl<B: Bluetooth> Session<B> {
    pub fn new(bluetooth: B) -> Self {
        Session {
            bluetooth,
            window: None,
            phone: None,
            mtu: MTU_AT_LEAST,
            joiner: Joiner::default(),
            passkey: None,
            waiting: VecDeque::new(),
            failed: None,
        }
    }

    /// What the front panel shows.
    pub fn shown(&self) -> Shown {
        Shown {
            until: self.window.as_ref().map(Window::until),
            passkey: self.passkey,
            connected: self.phone.is_some(),
        }
    }

    pub async fn command(&mut self, command: Command, now: Instant) {
        match command {
            Command::Open => {
                // A second press while it is open starts its time again.
                if self.window.is_none()
                    && let Err(e) = self.bluetooth.open().await
                {
                    self.failed = Some(e);
                    return;
                }
                self.failed = None;
                self.window = Some(Window::open(now));
            }
            Command::Close => self.close().await,
            Command::Forget => self.bluetooth.forget().await,
        }
    }

    async fn close(&mut self) {
        if self.window.take().is_some() {
            self.bluetooth.close().await;
        }
        self.gone();
    }

    /// The phone went: nothing of it is kept.
    fn gone(&mut self) {
        self.phone = None;
        self.mtu = MTU_AT_LEAST;
        self.joiner.clear();
        self.passkey = None;
        self.waiting.clear();
    }

    pub async fn heard(&mut self, heard: Heard, now: Instant) {
        match heard {
            Heard::Connected(device) => {
                let taken = self.phone.as_ref().is_some_and(|phone| *phone != device);
                if self.window.is_none() || taken {
                    self.bluetooth.disconnect(&device).await;
                } else if self.phone.is_none() {
                    self.phone = Some(device);
                    self.mtu = MTU_AT_LEAST;
                    self.joiner.clear();
                }
            }
            Heard::Disconnected(device) => {
                if self.phone.as_ref() == Some(&device) {
                    self.gone();
                }
            }
            Heard::Paired(device) => {
                self.passkey = None;
                if let Some(window) = &mut self.window {
                    window.paired(now);
                }
                self.bluetooth.keep_only(&device).await;
            }
            Heard::Passkey(passkey) => {
                if self.window.is_some() {
                    self.passkey = Some(passkey);
                }
            }
            Heard::PasskeyDone => self.passkey = None,
            Heard::Piece { device, mtu, bytes } => {
                if self.window.is_none() || self.phone.as_ref() != Some(&device) {
                    return;
                }
                self.mtu = mtu.max(MTU_AT_LEAST);
                if let Some(message) = self.joiner.take(&bytes) {
                    if let Some(window) = &mut self.window {
                        window.request_came(now);
                    }
                    self.waiting.push_back(message);
                }
            }
        }
    }

    /// The next request to answer, if any.
    pub fn next_request(&mut self) -> Option<Vec<u8>> {
        self.waiting.pop_front()
    }

    /// A request was answered (none: it was no request): the answer goes to the phone in pieces.
    pub async fn answered(&mut self, answer: Option<Vec<u8>>, now: Instant) {
        let Some(window) = &mut self.window else {
            return;
        };
        window.request_answered(now);
        if let Some(answer) = answer
            && self.phone.is_some()
        {
            for piece in cut(&answer, self.mtu) {
                self.bluetooth.notify(piece).await;
            }
        }
    }

    /// Once a second: the window closes when its time is up.
    pub async fn tick(&mut self, now: Instant) {
        if self.window.as_ref().is_some_and(|w| w.is_over(now)) {
            self.close().await;
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::time::Duration;

    /// BlueZ made up: what it was told, in order.
    #[derive(Default)]
    pub struct MadeUp {
        pub told: Vec<String>,
        pub notified: Vec<Vec<u8>>,
        pub refuse_open: bool,
    }

    impl Bluetooth for MadeUp {
        async fn open(&mut self) -> Result<(), String> {
            if self.refuse_open {
                return Err("no Bluetooth adapter".into());
            }
            self.told.push("open".into());
            Ok(())
        }
        async fn close(&mut self) {
            self.told.push("close".into());
        }
        async fn disconnect(&mut self, device: &str) {
            self.told.push(format!("disconnect {device}"));
        }
        async fn keep_only(&mut self, device: &str) {
            self.told.push(format!("keep only {device}"));
        }
        async fn forget(&mut self) {
            self.told.push("forget".into());
        }
        async fn notify(&mut self, piece: Vec<u8>) {
            self.notified.push(piece);
        }
    }

    const PHONE: &str = "/org/bluez/hci0/dev_AA";
    const OTHER: &str = "/org/bluez/hci0/dev_BB";

    fn piece(device: &str, bytes: &[u8]) -> Heard {
        Heard::Piece {
            device: device.into(),
            mtu: 23,
            bytes: bytes.to_vec(),
        }
    }

    #[tokio::test]
    async fn a_phone_pairs_asks_and_is_answered() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp::default());
        session.command(Command::Open, t0).await;
        assert_eq!(session.shown().until, Some(t0 + Duration::from_secs(300)));
        session.heard(Heard::Connected(PHONE.into()), t0).await;
        session.heard(Heard::Passkey(123_456), t0).await;
        assert_eq!(session.shown().passkey, Some(123_456));
        session.heard(Heard::Paired(PHONE.into()), t0).await;
        assert_eq!(session.shown().passkey, None);
        // A request in two pieces.
        let request = br#"{"id":"a1","op":"device.info"}"#;
        for p in cut(request, 23) {
            session.heard(piece(PHONE, &p), t0).await;
        }
        assert_eq!(session.next_request(), Some(request.to_vec()));
        assert_eq!(session.next_request(), None);
        let answer = vec![b'x'; 50];
        session.answered(Some(answer.clone()), t0).await;
        assert_eq!(session.bluetooth.notified, cut(&answer, 23));
        assert_eq!(
            session.bluetooth.told,
            ["open", "keep only /org/bluez/hci0/dev_AA"]
        );
    }

    #[tokio::test]
    async fn one_phone_at_a_time() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp::default());
        // Outside the window nobody stays.
        session.heard(Heard::Connected(PHONE.into()), t0).await;
        session.command(Command::Open, t0).await;
        session.heard(Heard::Connected(PHONE.into()), t0).await;
        session.heard(Heard::Connected(OTHER.into()), t0).await;
        // The second phone's pieces are not taken.
        session.heard(piece(OTHER, &[0xc0, b'{', b'}']), t0).await;
        assert_eq!(session.next_request(), None);
        assert_eq!(
            session.bluetooth.told,
            [
                "disconnect /org/bluez/hci0/dev_AA",
                "open",
                "disconnect /org/bluez/hci0/dev_BB"
            ]
        );
        // The first goes; the next may come.
        session.heard(Heard::Disconnected(PHONE.into()), t0).await;
        session.heard(Heard::Connected(OTHER.into()), t0).await;
        assert!(session.shown().connected);
    }

    #[tokio::test]
    async fn the_window_closes_and_drops_the_link() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp::default());
        session.command(Command::Open, t0).await;
        session.heard(Heard::Connected(PHONE.into()), t0).await;
        session.tick(t0 + Duration::from_secs(299)).await;
        assert!(session.shown().until.is_some());
        session.tick(t0 + Duration::from_secs(300)).await;
        assert_eq!(session.shown(), Shown::default());
        assert_eq!(session.bluetooth.told, ["open", "close"]);
        // A late answer goes nowhere.
        session
            .answered(Some(b"late".to_vec()), t0 + Duration::from_secs(301))
            .await;
        assert!(session.bluetooth.notified.is_empty());
    }

    #[tokio::test]
    async fn a_request_in_flight_keeps_the_window() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp::default());
        session.command(Command::Open, t0).await;
        session.heard(Heard::Connected(PHONE.into()), t0).await;
        let at = t0 + Duration::from_secs(299);
        session.heard(piece(PHONE, &[0xc0, b'{', b'}']), at).await;
        session.tick(t0 + Duration::from_secs(340)).await;
        assert!(session.shown().until.is_some(), "the answer is still awaited");
        let answered = t0 + Duration::from_secs(344);
        session.answered(Some(b"{}".to_vec()), answered).await;
        assert_eq!(session.shown().until, Some(answered + Duration::from_secs(300)));
    }

    #[tokio::test]
    async fn closing_and_forgetting_from_the_front_panel() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp::default());
        session.command(Command::Forget, t0).await;
        session.command(Command::Open, t0).await;
        session.command(Command::Open, t0 + Duration::from_secs(60)).await;
        assert_eq!(
            session.shown().until,
            Some(t0 + Duration::from_secs(360)),
            "a second press starts the time again"
        );
        session.command(Command::Close, t0).await;
        session.command(Command::Close, t0).await;
        assert_eq!(session.bluetooth.told, ["forget", "open", "close"]);
    }

    #[tokio::test]
    async fn without_bluetooth_the_window_does_not_open() {
        let t0 = Instant::now();
        let mut session = Session::new(MadeUp {
            refuse_open: true,
            ..MadeUp::default()
        });
        session.command(Command::Open, t0).await;
        assert_eq!(session.shown(), Shown::default());
        assert_eq!(session.failed.as_deref(), Some("no Bluetooth adapter"));
    }
}
