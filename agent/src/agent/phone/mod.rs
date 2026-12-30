//! Wi-Fi from the phone (T29, `docs/ble.md`): the window in which HARDWARIO Manager on a phone may
//! talk to the FIBER over Bluetooth, its five requests, and the bond of the phone that paired last.
//!
//! It runs beside the agent's loop: the front panel opens and closes the window with a [`Command`],
//! and shows what [`Shown`] says. Outside the window nothing of it is on the bus.

mod bluez;
mod pieces;
#[cfg(test)]
mod tests;
mod wifi;
mod window;

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::{Mutex, mpsc, watch};
use tokio::time::Instant;
use zbus::Connection;

pub use window::Window;

use self::bluez::{Bluez, Event};
use self::pieces::{Join, MAX_MESSAGE, SMALLEST_MTU, cut};
use super::requests::{self, Answer, Code, Failure, Request};
use super::topics::Identity;
use crate::platform::apply::{ApplyState, Status};
use crate::platform::results::{Outcome, Results};

/// The version of the profile, in `info`.
const SCHEMA: u32 = 1;
/// How long BlueZ or NetworkManager may take to answer one call.
const CALL: Duration = Duration::from_secs(10);
/// The most requests that wait for their answers.
const WAITING: usize = 8;
/// What of [`MAX_MESSAGE`] is left for what goes round the networks of `wifi.scan`: the longest id
/// and the names.
const ROUND_A_SCAN: usize = 128;

/// What the front panel asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// *Set up from the phone*.
    Open,
    /// The window closed by hand, or a note read.
    Close,
    /// *Forget the phone*.
    Forget,
}

/// What the front panel shows over everything else.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Shown {
    #[default]
    Closed,
    Window(Window),
    /// Until a press: why the window cannot open, or what came of *Forget the phone*.
    Note(String),
}

/// The agent's end of it.
pub struct Phone {
    pub to: mpsc::UnboundedSender<Command>,
    pub shown: watch::Receiver<Shown>,
}

/// What the requests answer with, and where the bond is kept.
#[derive(Clone, Debug)]
pub struct About {
    pub identity: Identity,
    /// The progress of the apply, and the components' last results.
    pub status: PathBuf,
    pub results: PathBuf,
    /// The phone that paired last.
    pub kept: PathBuf,
}

/// A way to the system bus: the real one, or a socket pair in the tests.
pub trait Dial: Clone + Send + Sync + 'static {
    fn dial(&self) -> impl Future<Output = zbus::Result<Connection>> + Send;
}

/// The system bus.
#[derive(Clone)]
pub struct SystemBus;

impl Dial for SystemBus {
    async fn dial(&self) -> zbus::Result<Connection> {
        zbus::connection::Builder::system()?
            .method_timeout(CALL)
            .build()
            .await
    }
}

/// Starts it, on the agent's runtime.
pub fn spawn(dial: impl Dial, about: About) -> Phone {
    let (to, commands) = mpsc::unbounded_channel();
    let (show, shown) = watch::channel(Shown::Closed);
    tokio::spawn(drive(dial, about, commands, show));
    Phone { to, shown }
}

async fn drive(
    dial: impl Dial,
    about: About,
    mut commands: mpsc::UnboundedReceiver<Command>,
    show: watch::Sender<Shown>,
) {
    while let Some(command) = commands.recv().await {
        let note = match command {
            Command::Open => {
                eprintln!("the phone: the window is open");
                let closed = window(&dial, &about, &mut commands, &show).await;
                match &closed {
                    Ok(()) => eprintln!("the phone: the window is closed"),
                    Err(e) => eprintln!("the phone: no window: {e}"),
                }
                closed.err()
            }
            Command::Forget => {
                let note = forget(&dial, &about.kept).await;
                eprintln!("the phone: {note}");
                Some(note)
            }
            Command::Close => None,
        };
        show.send_replace(note.map_or(Shown::Closed, Shown::Note));
    }
}

/// The phone that paired last (`phone.json`); the bond itself is BlueZ's.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Kept {
    address: String,
}

impl Kept {
    fn load(path: &Path) -> Option<Kept> {
        serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string(self).unwrap_or_default())
    }
}

/// *Forget the phone*, and what to say of it.
async fn forget(dial: &impl Dial, path: &Path) -> String {
    let Some(kept) = Kept::load(path) else {
        return "No phone to forget.".into();
    };
    let removed = match dial.dial().await {
        Ok(conn) => bluez::forget(&conn, &kept.address).await,
        Err(e) => Err(e.to_string()),
    };
    match removed.and_then(|()| std::fs::remove_file(path).map_err(|e| e.to_string())) {
        Ok(()) => "The phone is forgotten.".into(),
        Err(e) => format!("Not forgotten: {e}"),
    }
}

/// A window from its opening to its end.
struct Session<'a, D> {
    dial: &'a D,
    about: &'a About,
    bluez: Bluez,
    window: Window,
    join: Join,
    /// Of the phone's link, from its last write.
    mtu: usize,
    /// Counts the phones, so that an answer goes only to the one that asked.
    turn: u32,
    /// Requests that wait for their answers.
    waiting: usize,
    answers: mpsc::UnboundedSender<(u32, Answer)>,
    /// One at a time uses Wi-Fi.
    wifi: Arc<Mutex<()>>,
}

async fn window(
    dial: &impl Dial,
    about: &About,
    commands: &mut mpsc::UnboundedReceiver<Command>,
    show: &watch::Sender<Shown>,
) -> Result<(), String> {
    let window = Window::open(Instant::now());
    show.send_replace(Shown::Window(window.clone()));
    let conn = dial.dial().await.map_err(|e| format!("no D-Bus: {e}"))?;
    let (events, mut from_bluez) = mpsc::unbounded_channel();
    let (answers, mut answered) = mpsc::unbounded_channel();
    let identity = &about.identity;
    let info = json!({
        "schema": SCHEMA,
        "name": identity.name,
        "hardware": identity.hardware,
        "version": identity.version,
    });
    let bluez = Bluez::open(&conn, &identity.name, info.to_string().into_bytes(), events).await?;
    let mut session = Session {
        dial,
        about,
        bluez,
        window,
        join: Join::default(),
        mtu: SMALLEST_MTU,
        turn: 0,
        waiting: 0,
        answers,
        wifi: Arc::default(),
    };
    let mut gone = false;
    loop {
        show.send_if_modified(|shown| {
            let now = Shown::Window(session.window.clone());
            let changed = *shown != now;
            *shown = now;
            changed
        });
        let ends = session.window.ends(Instant::now());
        tokio::select! {
            () = tokio::time::sleep_until(ends) => {
                let now = Instant::now();
                if session.window.ends(now) <= now {
                    break;
                }
            }
            command = commands.recv() => match command {
                Some(Command::Open) => {}
                _ => break,
            },
            Some(event) = from_bluez.recv() => session.event(event).await,
            event = session.bluez.signal() => match event {
                Some(event) => session.event(event).await,
                None => {
                    gone = true;
                    break;
                }
            },
            Some((turn, answer)) = answered.recv() => session.answer(turn, &answer).await,
        }
    }
    let phone = session.window.phone().map(str::to_owned);
    session.bluez.close(phone.as_deref()).await;
    if gone {
        return Err("BlueZ has stopped".into());
    }
    Ok(())
}

impl<D: Dial> Session<'_, D> {
    async fn event(&mut self, event: Event) {
        match event {
            Event::Uses(device, say) => {
                let may = self.takes(&device).await;
                let _ = say.send(may);
            }
            Event::Passkey(device, passkey, say) => {
                let may = self.takes(&device).await;
                if may {
                    self.window.show_passkey(Some(passkey));
                }
                let _ = say.send(may);
            }
            Event::PairingOver => self.window.show_passkey(None),
            Event::Paired(device) => {
                if self.window.phone() == Some(device.as_str()) {
                    eprintln!("the phone: paired");
                    self.window.has_paired(Instant::now());
                    if let Err(e) = self.keep(&device).await {
                        eprintln!("the phone: its bond: {e}");
                    }
                }
            }
            Event::Write {
                device,
                piece,
                mtu,
                say,
            } => {
                let may = self.takes(&device).await;
                let _ = say.send(may);
                if may {
                    self.mtu = mtu;
                    if let Some(message) = self.join.push(&piece) {
                        self.request(&message);
                    }
                }
            }
            Event::Left(device) => {
                if self.window.phone() == Some(device.as_str()) {
                    self.window.left();
                    self.join = Join::default();
                    self.turn = self.turn.wrapping_add(1);
                    if let Err(e) = self.bluez.advertise(true).await {
                        eprintln!("the phone: no advertisement: {e}");
                    }
                }
            }
        }
    }

    /// Whether the window is this device's; a second one is dropped.
    async fn takes(&mut self, device: &str) -> bool {
        let new = self.window.phone().is_none();
        // One that has left already must not take it: nothing would say again that it left.
        if new && !self.bluez.is_connected(device).await.unwrap_or(false) {
            return false;
        }
        if !self.window.takes(device) {
            let _ = self.bluez.disconnect(device).await;
            return false;
        }
        if new {
            if let Err(e) = self.bluez.advertise(false).await {
                eprintln!("the phone: the advertisement stays: {e}");
            }
            // One that paired another day needs no passkey: it counts as paired from here on.
            if self.bluez.is_paired(device).await.unwrap_or(false) {
                self.window.has_paired(Instant::now());
            }
        }
        true
    }

    /// Keeps the bond of the phone that has just paired, in place of the one before (D34).
    async fn keep(&self, device: &str) -> Result<(), String> {
        let address = self.bluez.address(device).await.map_err(|e| e.to_string())?;
        let path = &self.about.kept;
        if let Some(before) = Kept::load(path)
            && before.address != address
            && let Err(e) = self.bluez.remove(&before.address).await
        {
            eprintln!("the phone: the bond of the one before stays: {e}");
        }
        Kept { address }.save(path).map_err(|e| e.to_string())
    }

    /// Runs a request beside the window; its answer comes back to [`Session::answer`].
    fn request(&mut self, message: &[u8]) {
        let request = match requests::parse(message) {
            Ok(request) => request,
            Err(why) => {
                eprintln!("the phone: a request dropped: {why}");
                return;
            }
        };
        self.window.asked();
        self.waiting += 1;
        let (answers, turn) = (self.answers.clone(), self.turn);
        if self.waiting > WAITING {
            let refused = Failure::new(Code::Failed, "too many requests at once");
            let _ = answers.send((turn, Answer::error(&request.id, refused)));
            return;
        }
        let (dial, about, wifi) = (self.dial.clone(), self.about.clone(), self.wifi.clone());
        // On its own, so that a network being joined is not left halfway when the window closes.
        tokio::spawn(async move {
            let answer = match run(&dial, &about, &wifi, &request).await {
                Ok(data) => Answer::ok(&request.id, Some(data)),
                Err(failure) => {
                    eprintln!("the phone: {}: {failure}", request.op);
                    Answer::error(&request.id, failure)
                }
            };
            let _ = answers.send((turn, answer));
        });
    }

    async fn answer(&mut self, turn: u32, answer: &Answer) {
        self.waiting = self.waiting.saturating_sub(1);
        if turn == self.turn {
            for piece in cut(answer.payload().as_bytes(), self.mtu) {
                if let Err(e) = self.bluez.notify(&piece).await {
                    eprintln!("the phone: an answer is lost: {e}");
                    break;
                }
            }
        }
        if self.waiting == 0 {
            self.window.answered(Instant::now());
        }
    }
}

/// The five requests.
async fn run(dial: &impl Dial, about: &About, wifi: &Mutex<()>, request: &Request) -> Result<Value, Failure> {
    let identity = &about.identity;
    match request.op.as_str() {
        "device.info" => Ok(json!({
            "name": identity.name,
            "hardware": identity.hardware,
            "serial": identity.serial,
            "version": identity.version,
        })),
        "setup.state" => Ok(setup_state(about)),
        "net.status" => wifi::status(&bus(dial).await?).await,
        "wifi.scan" => {
            let _one = wifi.lock().await;
            wifi::scan(&bus(dial).await?, MAX_MESSAGE - ROUND_A_SCAN).await
        }
        "wifi.connect" => {
            let text = |name: &str| request.params.get(name).unwrap_or(&Value::Null).clone();
            let ssid = match text("ssid") {
                // The longest name a network can have is 32 bytes.
                Value::String(ssid) if (1..=32).contains(&ssid.len()) => ssid,
                _ => return Err(Failure::invalid("ssid is 1 to 32 bytes")),
            };
            let password = match text("password") {
                Value::String(password) => password,
                Value::Null => String::new(),
                _ => return Err(Failure::invalid("password is a string")),
            };
            let _one = wifi.lock().await;
            wifi::connect(&bus(dial).await?, &ssid, &password).await
        }
        _ => Err(Code::UnknownOp.into()),
    }
}

async fn bus(dial: &impl Dial) -> Result<Connection, Failure> {
    let failed = |e| Failure::new(Code::Failed, format!("no D-Bus: {e}"));
    dial.dial().await.map_err(failed)
}

/// `setup.state`: the apply since the last start, else what the last one left.
fn setup_state(about: &About) -> Value {
    let status = std::fs::read_to_string(&about.status)
        .ok()
        .and_then(|text| serde_json::from_str::<Status>(&text).ok());
    if let Some(status) = status {
        let component = status.component.filter(|_| status.state == ApplyState::Running);
        return json!({
            "state": status.state,
            "step": status.step,
            "steps": status.steps,
            "component": component,
        });
    }
    let results = Results::read(&about.results)
        .map(|r| r.components)
        .unwrap_or_default();
    let state = if results.is_empty() {
        "none"
    } else if results.values().all(|one| one.result == Outcome::Ok) {
        "done"
    } else {
        "partly"
    };
    json!({"state": state, "step": results.len(), "steps": results.len(), "component": null})
}
