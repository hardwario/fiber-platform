//! *Set up from the phone* (T29): the Bluetooth profile of `docs/ble.md`, the FIBER's side of it.
//!
//! The logic is here without BlueZ and NetworkManager: the pieces ([`pieces`]), the window
//! ([`window`], D35), the requests ([`requests`], D36) and the session that ties them together
//! ([`session`]). On Linux, [`bluez`] and [`nm`] put it on the system bus with `zbus`. The agent
//! holds a [`Phone`]: it asks it to open, close or forget, and hears what the LCD shows.

pub mod pieces;
pub mod requests;
pub mod session;
pub mod window;

#[cfg(target_os = "linux")]
pub mod bluez;
#[cfg(target_os = "linux")]
pub mod nm;

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio::time::Instant;

use requests::{Sources, Wifi};
use session::{Bluetooth, Heard, Session};

/// The profile's service and its three characteristics (`docs/ble.md`, "The service").
pub const SERVICE: &str = "ea5e3690-d1ce-481c-91c3-6bb8d435935a";
pub const INFO: &str = "ea5e3691-d1ce-481c-91c3-6bb8d435935a";
pub const RPC_RX: &str = "ea5e3692-d1ce-481c-91c3-6bb8d435935a";
pub const RPC_TX: &str = "ea5e3693-d1ce-481c-91c3-6bb8d435935a";

/// The version of the profile.
pub const SCHEMA: u32 = 1;

/// What `info` reads: which FIBER it is, without pairing.
pub fn info(identity: &crate::agent::topics::Identity) -> Vec<u8> {
    serde_json::json!({
        "schema": SCHEMA,
        "name": identity.name,
        "hardware": identity.hardware,
        "version": identity.version,
    })
    .to_string()
    .into_bytes()
}

/// What the front panel asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// *Set up from the phone*.
    Open,
    /// A press while the window is open.
    Close,
    /// *Forget the phone*.
    Forget,
}

/// What the LCD shows of the window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// When the window closes; none while it is closed.
    pub until: Option<Instant>,
    /// The passkey, while a phone pairs.
    pub passkey: Option<u32>,
    /// A phone is connected.
    pub connected: bool,
}

/// What the agent hears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Shown(Shown),
    /// The window could not open: why.
    Failed(String),
}

/// The agent's end: commands in, events out.
pub struct Phone {
    pub to: mpsc::UnboundedSender<Command>,
    pub from: mpsc::UnboundedReceiver<Event>,
}

/// Runs a session until the agent's end goes: the commands, what BlueZ heard, the requests one
/// after another, and the window's time.
pub async fn serve<B, W>(
    bluetooth: B,
    mut heard: mpsc::UnboundedReceiver<Heard>,
    mut commands: mpsc::UnboundedReceiver<Command>,
    events: mpsc::UnboundedSender<Event>,
    wifi: Arc<W>,
    sources: Arc<Sources>,
) where
    B: Bluetooth,
    W: Wifi + Send + Sync + 'static,
{
    let mut session = Session::new(bluetooth);
    let mut shown = Shown::default();
    let mut answering: Option<tokio::task::JoinHandle<Option<Vec<u8>>>> = None;
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    loop {
        let answer = async {
            match &mut answering {
                Some(task) => task.await.ok().flatten(),
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            command = commands.recv() => match command {
                Some(command) => session.command(command, Instant::now()).await,
                None => return,
            },
            Some(h) = heard.recv() => session.heard(h, Instant::now()).await,
            answer = answer => {
                answering = None;
                session.answered(answer, Instant::now()).await;
            }
            _ = tick.tick() => session.tick(Instant::now()).await,
        }
        if answering.is_none()
            && let Some(message) = session.next_request()
        {
            let (wifi, sources) = (wifi.clone(), sources.clone());
            answering = Some(tokio::spawn(async move {
                requests::answer(&message, &*wifi, &sources).await
            }));
        }
        if let Some(why) = session.failed.take()
            && events.send(Event::Failed(why)).is_err()
        {
            return;
        }
        let now = session.shown();
        if now != shown {
            shown = now.clone();
            if events.send(Event::Shown(now)).is_err() {
                return;
            }
        }
    }
}

/// The agent's [`Phone`], with BlueZ and NetworkManager on the system bus. Without them (no
/// adapter, no BlueZ, not Linux), every open answers why, and the rest of the agent goes on.
pub fn spawn(identity: crate::agent::topics::Identity, status: std::path::PathBuf) -> Phone {
    let (to, commands) = mpsc::unbounded_channel();
    let (events, from) = mpsc::unbounded_channel();
    tokio::spawn(start(identity, status, commands, events));
    Phone { to, from }
}

#[cfg(target_os = "linux")]
async fn start(
    identity: crate::agent::topics::Identity,
    status: std::path::PathBuf,
    commands: mpsc::UnboundedReceiver<Command>,
    events: mpsc::UnboundedSender<Event>,
) {
    let sources = Arc::new(Sources {
        identity: identity.clone(),
        status,
    });
    match bluez::start(&identity).await {
        Ok((bluetooth, heard)) => {
            eprintln!("Bluetooth: the profile is registered with BlueZ");
            let wifi = Arc::new(nm::NetworkManager::new(bluetooth.connection()));
            serve(bluetooth, heard, commands, events, wifi, sources).await;
        }
        Err(e) => {
            eprintln!("Bluetooth: not there ({e}); *Set up from the phone* says so");
            refuse(e, commands, events).await;
        }
    }
}

#[cfg(not(target_os = "linux"))]
async fn start(
    _identity: crate::agent::topics::Identity,
    _status: std::path::PathBuf,
    commands: mpsc::UnboundedReceiver<Command>,
    events: mpsc::UnboundedSender<Event>,
) {
    refuse("no BlueZ on this system".into(), commands, events).await;
}

/// Without Bluetooth: each open is answered with why.
async fn refuse(
    why: String,
    mut commands: mpsc::UnboundedReceiver<Command>,
    events: mpsc::UnboundedSender<Event>,
) {
    while let Some(command) = commands.recv().await {
        if command == Command::Open && events.send(Event::Failed(why.clone())).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::requests::Security;
    use super::requests::tests::{MadeUp as MadeUpWifi, ap, sources};
    use super::*;

    #[test]
    fn info_says_which_fiber() {
        let sources = sources("/nowhere".into());
        let info: serde_json::Value = serde_json::from_slice(&info(&sources.identity)).unwrap();
        assert_eq!(
            info,
            serde_json::json!({"schema": 1, "name": "fiber-abcdef12", "hardware": "FIBER-R2 2.1",
                "version": "1.2.1"})
        );
    }

    /// Bluetooth that hands each notification out.
    struct Piped(mpsc::UnboundedSender<Vec<u8>>);

    impl Bluetooth for Piped {
        async fn open(&mut self) -> Result<(), String> {
            Ok(())
        }
        async fn close(&mut self) {}
        async fn disconnect(&mut self, _: &str) {}
        async fn keep_only(&mut self, _: &str) {}
        async fn forget(&mut self) {}
        async fn notify(&mut self, piece: Vec<u8>) {
            let _ = self.0.send(piece);
        }
    }

    /// The whole way: the front panel opens the window, a phone connects, pairs and asks to scan;
    /// the answer comes back in pieces that join to the scan; the window closes 5 minutes later.
    #[tokio::test(start_paused = true)]
    async fn a_scan_over_the_whole_way() {
        let (heard_tx, heard) = mpsc::unbounded_channel();
        let (commands_tx, commands) = mpsc::unbounded_channel();
        let (events, mut events_rx) = mpsc::unbounded_channel();
        let (notified, mut notified_rx) = mpsc::unbounded_channel();
        let wifi = Arc::new(MadeUpWifi {
            heard: vec![ap("Office", -52, Some(Security::Wpa2))],
            ..MadeUpWifi::default()
        });
        let task = tokio::spawn(serve(
            Piped(notified),
            heard,
            commands,
            events,
            wifi,
            Arc::new(sources("/nowhere".into())),
        ));
        commands_tx.send(Command::Open).unwrap();
        let Some(Event::Shown(shown)) = events_rx.recv().await else {
            panic!("no window")
        };
        assert!(shown.until.is_some());
        let phone = "/org/bluez/hci0/dev_AA".to_owned();
        heard_tx.send(Heard::Connected(phone.clone())).unwrap();
        heard_tx.send(Heard::Paired(phone.clone())).unwrap();
        for bytes in pieces::cut(br#"{"id":"s1","op":"wifi.scan"}"#, 23) {
            let device = phone.clone();
            heard_tx
                .send(Heard::Piece {
                    device,
                    mtu: 23,
                    bytes,
                })
                .unwrap();
        }
        let mut joiner = pieces::Joiner::default();
        let answer = loop {
            let piece = notified_rx.recv().await.unwrap();
            if let Some(answer) = joiner.take(&piece) {
                break answer;
            }
        };
        let answer: serde_json::Value = serde_json::from_slice(&answer).unwrap();
        assert_eq!(
            answer,
            serde_json::json!({"id": "s1", "ok": true,
                "data": {"networks": [{"ssid": "Office", "signal": -52, "security": "wpa2"}]}})
        );
        // Nothing more for 5 minutes: the window closes.
        let closed = loop {
            match events_rx.recv().await {
                Some(Event::Shown(shown)) if shown.until.is_none() => break Instant::now(),
                Some(_) => {}
                None => panic!("the session ended"),
            }
        };
        assert!(closed.duration_since(shown.until.unwrap()) < Duration::from_secs(400));
        drop(commands_tx);
        task.await.unwrap();
    }
}
