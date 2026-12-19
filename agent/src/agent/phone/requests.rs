//! The five requests a phone may send (`docs/ble.md`, "The requests"), answered as on MQTT: `data`
//! when it worked, a `code` and an `error` when it did not (D36). Wi-Fi is behind [`Wifi`], so the
//! answers are tested without NetworkManager.

use std::future::Future;

use serde_json::{Value, json};

use super::pieces::MESSAGE_AT_MOST;
use crate::agent::topics::Identity;

/// How a Wi-Fi network is protected, as `wifi.scan` names it. Networks protected otherwise (WEP,
/// WPA-Enterprise) are left out: `wifi.connect` takes a password alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Security {
    Open,
    Wpa2,
    Wpa3,
}

impl Security {
    pub fn word(self) -> &'static str {
        match self {
            Security::Open => "open",
            Security::Wpa2 => "wpa2",
            Security::Wpa3 => "wpa3",
        }
    }
}

/// One access point as the scan heard it. A network with several (2.4 and 5 GHz, or a few in a
/// building) is heard once per access point.
#[derive(Clone, Debug, PartialEq)]
pub struct AccessPoint {
    pub ssid: String,
    /// dBm.
    pub signal: i16,
    /// None: a protection `wifi.connect` cannot join.
    pub security: Option<Security>,
}

/// `net.status`: each part `None` when it is not there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NetStatus {
    pub ethernet: Option<Ethernet>,
    pub wifi: Option<WifiLink>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ethernet {
    pub up: bool,
    pub address: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WifiLink {
    pub ssid: String,
    pub signal: i16,
    pub address: Option<String>,
}

/// Why a request did not work: its `code` (D36) and the words for a person.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub error: String,
}

impl Refusal {
    pub fn new(code: &'static str, error: impl Into<String>) -> Self {
        Refusal {
            code,
            error: error.into(),
        }
    }

    pub fn failed(error: impl Into<String>) -> Self {
        Refusal::new("failed", error)
    }
}

/// Wi-Fi, as the requests need it: NetworkManager on a FIBER, made up in the tests.
pub trait Wifi {
    /// Every access point heard, after a fresh scan when one can be had in time.
    fn scan(&self) -> impl Future<Output = Result<Vec<AccessPoint>, Refusal>> + Send;
    /// Joins a network: the IPv4 address it got, or `wrong_password`, `no_such_network`,
    /// `no_address`.
    fn connect(&self, ssid: &str, password: &str) -> impl Future<Output = Result<String, Refusal>> + Send;
    fn status(&self) -> impl Future<Output = Result<NetStatus, Refusal>> + Send;
}

/// What `setup.state` answers: the apply's state as `fiber platform status` has it.
#[derive(Clone, Debug, PartialEq)]
pub struct SetupState {
    /// `running`, `done`, `partly`, `failed`, or `none` before the first apply.
    pub state: String,
    pub step: usize,
    pub steps: usize,
    pub component: Option<String>,
}

impl SetupState {
    /// From the apply's status file; `none` when there is none.
    pub fn read(path: &std::path::Path) -> Self {
        let status = std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<crate::platform::apply::Status>(&text).ok());
        match status {
            Some(status) => SetupState {
                state: serde_json::to_value(status.state)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_else(|| "failed".into()),
                step: status.step,
                steps: status.steps,
                component: status.component,
            },
            None => SetupState {
                state: "none".into(),
                step: 0,
                steps: 0,
                component: None,
            },
        }
    }
}

/// One entry per network: the strongest access point's `signal` and the strongest `security`
/// among them; hidden networks and protections that cannot be joined left out; the strongest
/// first.
pub fn networks(heard: Vec<AccessPoint>) -> Vec<AccessPoint> {
    let mut by_ssid: std::collections::BTreeMap<String, AccessPoint> = std::collections::BTreeMap::new();
    for ap in heard {
        if ap.ssid.is_empty() || ap.security.is_none() {
            continue;
        }
        match by_ssid.get_mut(&ap.ssid) {
            Some(known) => {
                known.signal = known.signal.max(ap.signal);
                known.security = known.security.max(ap.security);
            }
            None => {
                by_ssid.insert(ap.ssid.clone(), ap);
            }
        }
    }
    let mut networks: Vec<AccessPoint> = by_ssid.into_values().collect();
    networks.sort_by(|a, b| b.signal.cmp(&a.signal).then_with(|| a.ssid.cmp(&b.ssid)));
    networks
}

/// The answer of `wifi.scan`, as many networks as fit in one message, the strongest kept.
fn scan_data(id: &str, networks: &[AccessPoint]) -> Value {
    let entry = |ap: &AccessPoint| json!({"ssid": ap.ssid, "signal": ap.signal, "security": ap.security.map(Security::word)});
    let mut kept: Vec<Value> = networks.iter().map(entry).collect();
    loop {
        let data = json!({"networks": kept});
        let answer = json!({"id": id, "ok": true, "data": data});
        if answer.to_string().len() <= MESSAGE_AT_MOST || kept.is_empty() {
            return data;
        }
        kept.pop();
    }
}

/// What a request is answered from, besides Wi-Fi.
pub struct Sources {
    pub identity: Identity,
    /// The apply's status file.
    pub status: std::path::PathBuf,
}

/// Whether a message is a request at all: JSON with a string `id`. Anything else is dropped
/// without an answer, as on MQTT.
fn id_of(request: &Value) -> Option<String> {
    let id = request.get("id")?.as_str()?;
    (!id.is_empty() && id.len() <= 64).then(|| id.to_owned())
}

/// Answers one joined message, or nothing when it is not a request.
pub async fn answer<W: Wifi>(message: &[u8], wifi: &W, sources: &Sources) -> Option<Vec<u8>> {
    let request: Value = serde_json::from_slice(message).ok()?;
    let id = id_of(&request)?;
    let op = request.get("op").and_then(Value::as_str).unwrap_or("");
    let params = request.get("params").cloned().unwrap_or(Value::Null);
    let answer = match run(&id, op, &params, wifi, sources).await {
        Ok(data) => json!({"id": id, "ok": true, "data": data}),
        Err(refusal) => json!({"id": id, "ok": false, "code": refusal.code, "error": refusal.error}),
    };
    Some(answer.to_string().into_bytes())
}

fn string_param(params: &Value, key: &str) -> Result<String, Refusal> {
    match params.get(key) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(Refusal::new(
            "invalid_argument",
            format!("invalid argument: {key} is not a string"),
        )),
        None => Err(Refusal::new(
            "invalid_argument",
            format!("invalid argument: {key} is missing"),
        )),
    }
}

async fn run<W: Wifi>(
    id: &str,
    op: &str,
    params: &Value,
    wifi: &W,
    sources: &Sources,
) -> Result<Value, Refusal> {
    match op {
        "device.info" => Ok(json!({
            "name": sources.identity.name,
            "hardware": sources.identity.hardware,
            "serial": sources.identity.serial,
            "version": sources.identity.version,
        })),
        "setup.state" => {
            let setup = SetupState::read(&sources.status);
            Ok(json!({
                "state": setup.state,
                "step": setup.step,
                "steps": setup.steps,
                "component": setup.component,
            }))
        }
        "net.status" => {
            let status = wifi.status().await?;
            Ok(json!({
                "ethernet": status.ethernet.map(|e| json!({"up": e.up, "address": e.address})),
                "wifi": status.wifi.map(|w| json!({"ssid": w.ssid, "signal": w.signal, "address": w.address})),
            }))
        }
        "wifi.scan" => Ok(scan_data(id, &networks(wifi.scan().await?))),
        "wifi.connect" => {
            let ssid = string_param(params, "ssid")?;
            let password = string_param(params, "password")?;
            if ssid.is_empty() || ssid.len() > 32 {
                return Err(Refusal::new(
                    "invalid_argument",
                    "invalid argument: ssid is 1 to 32 bytes",
                ));
            }
            let address = wifi.connect(&ssid, &password).await?;
            Ok(json!({"address": address}))
        }
        _ => Err(Refusal::new("unknown_op", "unknown op")),
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Wi-Fi made up: what it heard, the networks it knows the password of, and what it joined.
    #[derive(Default)]
    pub struct MadeUp {
        pub heard: Vec<AccessPoint>,
        pub passwords: Vec<(String, String)>,
        /// A network that takes the password and gives no address.
        pub no_dhcp: Option<String>,
        pub joined: Mutex<Option<String>>,
    }

    impl Wifi for MadeUp {
        async fn scan(&self) -> Result<Vec<AccessPoint>, Refusal> {
            Ok(self.heard.clone())
        }

        async fn connect(&self, ssid: &str, password: &str) -> Result<String, Refusal> {
            if !self.heard.iter().any(|ap| ap.ssid == ssid) {
                return Err(Refusal::new("no_such_network", "no such network"));
            }
            if !self.passwords.iter().any(|(s, p)| s == ssid && p == password) {
                return Err(Refusal::new("wrong_password", "wrong password"));
            }
            if self.no_dhcp.as_deref() == Some(ssid) {
                return Err(Refusal::new("no_address", "no address"));
            }
            *self.joined.lock().unwrap() = Some(ssid.to_owned());
            Ok("192.168.1.57".into())
        }

        async fn status(&self) -> Result<NetStatus, Refusal> {
            Ok(NetStatus {
                ethernet: Some(Ethernet {
                    up: true,
                    address: Some("10.0.0.187".into()),
                }),
                wifi: self.joined.lock().unwrap().clone().map(|ssid| WifiLink {
                    ssid,
                    signal: -48,
                    address: Some("192.168.1.57".into()),
                }),
            })
        }
    }

    pub fn ap(ssid: &str, signal: i16, security: Option<Security>) -> AccessPoint {
        AccessPoint {
            ssid: ssid.into(),
            signal,
            security,
        }
    }

    pub fn sources(status: std::path::PathBuf) -> Sources {
        Sources {
            identity: Identity {
                version: "1.2.1".into(),
                hardware: "FIBER-R2 2.1".into(),
                serial: "10000000abcdef12".into(),
                name: "fiber-abcdef12".into(),
            },
            status,
        }
    }

    fn office() -> MadeUp {
        MadeUp {
            heard: vec![
                ap("Office", -70, Some(Security::Wpa2)),
                ap("Office", -52, Some(Security::Wpa2)),
                ap("Office", -80, Some(Security::Wpa3)),
                ap("", -40, Some(Security::Wpa2)),
                ap("Cafe", -60, Some(Security::Open)),
                ap("Corporate", -45, None),
                ap("Lab", -66, Some(Security::Wpa2)),
            ],
            passwords: vec![("Office".into(), "secret".into()), ("Lab".into(), "lab".into())],
            no_dhcp: Some("Lab".into()),
            ..MadeUp::default()
        }
    }

    async fn ask(request: Value, wifi: &MadeUp) -> Value {
        let sources = sources("/nowhere/status.json".into());
        let answer = answer(request.to_string().as_bytes(), wifi, &sources)
            .await
            .unwrap();
        serde_json::from_slice(&answer).unwrap()
    }

    #[test]
    fn one_entry_per_network() {
        let networks = networks(office().heard);
        let names: Vec<_> = networks.iter().map(|n| n.ssid.as_str()).collect();
        // Hidden and enterprise left out; the strongest first.
        assert_eq!(names, ["Office", "Cafe", "Lab"]);
        assert_eq!(networks[0].signal, -52);
        assert_eq!(networks[0].security, Some(Security::Wpa3));
    }

    #[tokio::test]
    async fn the_five_requests() {
        let wifi = office();
        let info = ask(json!({"id": "a1", "op": "device.info"}), &wifi).await;
        assert_eq!(
            info,
            json!({"id": "a1", "ok": true, "data": {"name": "fiber-abcdef12", "hardware": "FIBER-R2 2.1",
                "serial": "10000000abcdef12", "version": "1.2.1"}})
        );
        let setup = ask(json!({"id": "a2", "op": "setup.state"}), &wifi).await;
        assert_eq!(
            setup["data"],
            json!({"state": "none", "step": 0, "steps": 0, "component": null})
        );
        let scan = ask(json!({"id": "a3", "op": "wifi.scan"}), &wifi).await;
        assert_eq!(
            scan["data"]["networks"][0],
            json!({"ssid": "Office", "signal": -52, "security": "wpa3"})
        );
        let status = ask(json!({"id": "a4", "op": "net.status"}), &wifi).await;
        assert_eq!(
            status["data"],
            json!({"ethernet": {"up": true, "address": "10.0.0.187"}, "wifi": null})
        );
        let joined = ask(
            json!({"id": "a5", "op": "wifi.connect", "params": {"ssid": "Office", "password": "secret"}}),
            &wifi,
        )
        .await;
        assert_eq!(
            joined,
            json!({"id": "a5", "ok": true, "data": {"address": "192.168.1.57"}})
        );
        let status = ask(json!({"id": "a6", "op": "net.status"}), &wifi).await;
        assert_eq!(status["data"]["wifi"]["ssid"], "Office");
    }

    #[tokio::test]
    async fn the_codes() {
        let wifi = office();
        let connect = |ssid: &str, password: &str| json!({"id": "c1", "op": "wifi.connect", "params": {"ssid": ssid, "password": password}});
        let refused = |answer: Value| (answer["code"].as_str().unwrap().to_owned(), answer["ok"].clone());
        for (request, code) in [
            (connect("Office", "wrong"), "wrong_password"),
            (connect("Nowhere", "secret"), "no_such_network"),
            (connect("Lab", "lab"), "no_address"),
            (
                json!({"id": "c1", "op": "wifi.connect", "params": {"ssid": "Office"}}),
                "invalid_argument",
            ),
            (
                json!({"id": "c1", "op": "wifi.connect", "params": {"ssid": 7, "password": ""}}),
                "invalid_argument",
            ),
            (connect("", "x"), "invalid_argument"),
            (json!({"id": "c1", "op": "radio.pairing_open"}), "unknown_op"),
        ] {
            assert_eq!(
                refused(ask(request, &wifi).await),
                (code.to_owned(), json!(false))
            );
        }
        let answer = ask(connect("Office", "wrong"), &wifi).await;
        assert_eq!(
            answer,
            json!({"id": "c1", "ok": false, "code": "wrong_password", "error": "wrong password"})
        );
    }

    #[tokio::test]
    async fn not_a_request_gets_no_answer() {
        let wifi = office();
        let sources = sources("/nowhere".into());
        for message in [
            &b"not json"[..],
            br#"{"op":"device.info"}"#,
            br#"{"id":7}"#,
            br#"[1]"#,
        ] {
            assert_eq!(answer(message, &wifi, &sources).await, None);
        }
    }

    #[tokio::test]
    async fn a_long_scan_fits_one_message() {
        let wifi = MadeUp {
            heard: (0..200)
                .map(|n| {
                    ap(
                        &format!("network-with-a-long-name-{n:03}"),
                        -30 - (n % 60) as i16,
                        Some(Security::Wpa2),
                    )
                })
                .collect(),
            ..MadeUp::default()
        };
        let answer = answer(
            json!({"id": "s1", "op": "wifi.scan"}).to_string().as_bytes(),
            &wifi,
            &sources("/nowhere".into()),
        )
        .await
        .unwrap();
        assert!(answer.len() <= MESSAGE_AT_MOST);
        let answer: Value = serde_json::from_slice(&answer).unwrap();
        let kept = answer["data"]["networks"].as_array().unwrap();
        assert!(kept.len() > 20 && kept.len() < 200);
        assert_eq!(kept[0]["signal"], -30, "the strongest are kept");
    }

    #[test]
    fn the_setup_state_from_the_status_file() {
        let dir = crate::testdir::TestDir::new("phone-setup-state");
        let path = dir.path().join("status.json");
        std::fs::write(
            &path,
            r#"{"schema":1,"run":"r","release":"1.2.1","state":"running","step":2,"steps":5,
                "component":"mosquitto","restart_needed":false,"message":null,"results":[]}"#,
        )
        .unwrap();
        assert_eq!(
            SetupState::read(&path),
            SetupState {
                state: "running".into(),
                step: 2,
                steps: 5,
                component: Some("mosquitto".into()),
            }
        );
    }
}
