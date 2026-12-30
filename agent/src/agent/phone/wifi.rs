//! Wi-Fi for the phone (`docs/ble.md`), through NetworkManager on the system bus: which networks
//! there are, joining one, and what the FIBER is connected to.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use futures_util::{FutureExt, StreamExt};
use serde_json::{Value as Json, json};
use tokio::time::Instant;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, message, proxy};

use crate::agent::requests::{Code, Failure};

/// How long a scan may take until the networks known by then are answered.
const SCAN: Duration = Duration::from_secs(10);
/// How long `wifi.connect` tries.
const CONNECT: Duration = Duration::from_secs(40);
/// How long Wi-Fi may take to be there after it was switched on.
const SWITCH_ON: Duration = Duration::from_secs(5);
/// How often what has no signal of its own is looked at.
const LOOK: Duration = Duration::from_millis(250);

/// `NMDeviceType`.
const ETHERNET: u32 = 1;
const WIFI: u32 = 2;
/// `NMDeviceState`: Wi-Fi is off or its driver not ready, it takes an address, it is connected, it
/// has given up.
const UNAVAILABLE: u32 = 20;
const IP_CONFIG: u32 = 70;
const ACTIVATED: u32 = 100;
const FAILED: u32 = 120;
/// `NMSettingsUpdate2Flags`: written to the disk.
const TO_DISK: u32 = 1;

/// The settings of a connection: by the setting's name, by the property's.
type Settings = HashMap<String, HashMap<String, OwnedValue>>;

#[proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager",
    gen_blocking = false
)]
trait NetworkManager {
    fn get_devices(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    fn add_and_activate_connection2(
        &self,
        connection: HashMap<&str, HashMap<&str, Value<'_>>>,
        device: &ObjectPath<'_>,
        specific_object: &ObjectPath<'_>,
        options: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<(OwnedObjectPath, OwnedObjectPath, HashMap<String, OwnedValue>)>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn wireless_enabled(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_wireless_enabled(&self, on: bool) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager/Settings",
    gen_blocking = false
)]
trait AllSettings {
    fn list_connections(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Settings.Connection",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait Profile {
    fn get_settings(&self) -> zbus::Result<Settings>;
    fn update2(
        &self,
        settings: HashMap<&str, HashMap<&str, Value<'_>>>,
        flags: u32,
        args: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<HashMap<String, OwnedValue>>;
    fn delete(&self) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Device",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait Device {
    #[zbus(property(emits_changed_signal = "false"))]
    fn device_type(&self) -> zbus::Result<u32>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn state(&self) -> zbus::Result<u32>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn ip4_config(&self) -> zbus::Result<OwnedObjectPath>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wired",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait Wired {
    #[zbus(property(emits_changed_signal = "false"))]
    fn carrier(&self) -> zbus::Result<bool>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.Device.Wireless",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait Wireless {
    fn request_scan(&self, options: HashMap<&str, Value<'_>>) -> zbus::Result<()>;
    fn get_all_access_points(&self) -> zbus::Result<Vec<OwnedObjectPath>>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn active_access_point(&self) -> zbus::Result<OwnedObjectPath>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn last_scan(&self) -> zbus::Result<i64>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.AccessPoint",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait AccessPoint {
    #[zbus(property(emits_changed_signal = "false"))]
    fn ssid(&self) -> zbus::Result<Vec<u8>>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn strength(&self) -> zbus::Result<u8>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn flags(&self) -> zbus::Result<u32>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn wpa_flags(&self) -> zbus::Result<u32>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn rsn_flags(&self) -> zbus::Result<u32>;
}

#[proxy(
    interface = "org.freedesktop.NetworkManager.IP4Config",
    default_service = "org.freedesktop.NetworkManager",
    gen_blocking = false
)]
trait Ip4Config {
    #[zbus(property(emits_changed_signal = "false"))]
    fn address_data(&self) -> zbus::Result<Vec<HashMap<String, OwnedValue>>>;
}

/// NetworkManager's or D-Bus's own error, for a person.
fn failed(error: impl std::fmt::Display) -> Failure {
    Failure::new(Code::Failed, format!("NetworkManager: {error}"))
}

/// How an access point is protected, as far as a phone can help: from the weakest to the strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Security {
    Open,
    /// Encrypted without a password (OWE), told as `open`.
    Owe,
    Wpa2,
    Wpa3,
}

impl Security {
    fn name(self) -> &'static str {
        match self {
            Security::Open | Security::Owe => "open",
            Security::Wpa2 => "wpa2",
            Security::Wpa3 => "wpa3",
        }
    }

    /// From `NM80211ApFlags` and the two `NM80211ApSecurityFlags`: every way to join it. None for one
    /// that takes more than a password (802.1X) or no password we can give (WEP).
    fn ways(flags: u32, wpa: u32, rsn: u32) -> Vec<Security> {
        const PRIVACY: u32 = 0x1;
        const PSK: u32 = 0x100;
        const SAE: u32 = 0x400;
        const OWE: u32 = 0x800;
        /// Open, and encrypted under another name.
        const OWE_TRANSITION: u32 = 0x1000;
        let either = wpa | rsn;
        if either == 0 {
            return if flags & PRIVACY == 0 {
                vec![Security::Open]
            } else {
                Vec::new()
            };
        }
        [
            (OWE_TRANSITION, Security::Open),
            (OWE, Security::Owe),
            (PSK, Security::Wpa2),
            (SAE, Security::Wpa3),
        ]
        .into_iter()
        .filter(|(bit, _)| either & bit != 0)
        .map(|(_, way)| way)
        .collect()
    }
}

/// A network, all its access points taken together.
#[derive(Clone, Debug, PartialEq)]
struct Network {
    /// In dBm, of its strongest access point.
    signal: i32,
    /// Every way one of its access points can be joined, the strongest last.
    ways: Vec<Security>,
}

/// NetworkManager's percents back in dBm: it counts -90 dBm as 30 % and -20 dBm as 100 %.
fn dbm(percent: u8) -> i32 {
    i32::from(percent.clamp(30, 100)) - 120
}

/// The IPv4 address in a device's `Ip4Config`, when it has one.
async fn address(conn: &Connection, device: &DeviceProxy<'_>) -> zbus::Result<Option<String>> {
    let config = device.ip4_config().await?;
    if config.as_str() == "/" {
        return Ok(None);
    }
    let config = Ip4ConfigProxy::builder(conn).path(config)?.build().await?;
    Ok(config
        .address_data()
        .await?
        .iter()
        .find_map(|one| String::try_from(one.get("address")?.try_clone().ok()?).ok()))
}

/// The first device of this type.
async fn device(conn: &Connection, wanted: u32) -> zbus::Result<Option<DeviceProxy<'static>>> {
    for path in NetworkManagerProxy::new(conn).await?.get_devices().await? {
        let device = DeviceProxy::builder(conn).path(path)?.build().await?;
        // One that went meanwhile is none.
        if device.device_type().await.is_ok_and(|kind| kind == wanted) {
            return Ok(Some(device));
        }
    }
    Ok(None)
}

/// The Wi-Fi of the FIBER, switched on.
struct Wifi {
    conn: Connection,
    device: DeviceProxy<'static>,
    wireless: WirelessProxy<'static>,
}

impl Wifi {
    async fn new(conn: &Connection) -> Result<Wifi, Failure> {
        let manager = NetworkManagerProxy::new(conn).await.map_err(failed)?;
        if !manager.wireless_enabled().await.map_err(failed)? {
            manager.set_wireless_enabled(true).await.map_err(failed)?;
        }
        let device = device(conn, WIFI)
            .await
            .map_err(failed)?
            .ok_or_else(|| Failure::new(Code::Failed, "the FIBER has no Wi-Fi"))?;
        let ready = Instant::now() + SWITCH_ON;
        while device.state().await.map_err(failed)? <= UNAVAILABLE {
            if Instant::now() >= ready {
                return Err(Failure::new(Code::Failed, "Wi-Fi is switched off"));
            }
            tokio::time::sleep(LOOK).await;
        }
        let path = device.inner().path().to_owned();
        let wireless = async { WirelessProxy::builder(conn).path(path)?.build().await }
            .await
            .map_err(failed)?;
        Ok(Wifi {
            conn: conn.clone(),
            device,
            wireless,
        })
    }

    /// Has NetworkManager look for networks. When it will not now (it has just done so), or that takes
    /// too long, what it knows already has to do.
    async fn scan(&self) -> zbus::Result<()> {
        let before = self.wireless.last_scan().await?;
        if self.wireless.request_scan(HashMap::new()).await.is_ok() {
            let over = Instant::now() + SCAN;
            while self.wireless.last_scan().await? == before && Instant::now() < over {
                tokio::time::sleep(LOOK).await;
            }
        }
        Ok(())
    }

    /// The networks NetworkManager knows of, by name.
    async fn networks(&self) -> zbus::Result<BTreeMap<String, Network>> {
        let mut networks: BTreeMap<String, Network> = BTreeMap::new();
        for path in self.wireless.get_all_access_points().await? {
            // An access point can go while they are read.
            let Ok((ssid, signal, ways)) = self.access_point(path).await else {
                continue;
            };
            // Hidden, or a name that JSON cannot carry back.
            let Ok(ssid) = String::from_utf8(ssid) else {
                continue;
            };
            if ssid.is_empty() || ways.is_empty() {
                continue;
            }
            let network = networks.entry(ssid).or_insert(Network {
                signal,
                ways: Vec::new(),
            });
            network.signal = network.signal.max(signal);
            network.ways.extend(ways);
            network.ways.sort();
            network.ways.dedup();
        }
        Ok(networks)
    }

    async fn access_point(&self, path: OwnedObjectPath) -> zbus::Result<(Vec<u8>, i32, Vec<Security>)> {
        let ap = AccessPointProxy::builder(&self.conn).path(path)?.build().await?;
        let ways = Security::ways(ap.flags().await?, ap.wpa_flags().await?, ap.rsn_flags().await?);
        Ok((ap.ssid().await?, dbm(ap.strength().await?), ways))
    }
}

/// `wifi.scan`: the strongest first, and as many as fit into `room` bytes of JSON.
pub async fn scan(conn: &Connection, room: usize) -> Result<Json, Failure> {
    let wifi = Wifi::new(conn).await?;
    wifi.scan().await.map_err(failed)?;
    let mut networks: Vec<_> = wifi.networks().await.map_err(failed)?.into_iter().collect();
    networks.sort_by_key(|(_, network)| -network.signal);
    let mut used = 0;
    let shown: Vec<Json> = networks
        .iter()
        .map(|(ssid, network)| {
            let security = network.ways.last().map_or("open", |way| way.name());
            json!({"ssid": ssid, "signal": network.signal, "security": security})
        })
        .take_while(|one| {
            used += one.to_string().len() + 1;
            used <= room
        })
        .collect();
    Ok(json!({"networks": shown}))
}

/// `net.status`.
pub async fn status(conn: &Connection) -> Result<Json, Failure> {
    let ethernet = async {
        let Some(device) = device(conn, ETHERNET).await? else {
            return Ok(Json::Null);
        };
        let wired = WiredProxy::builder(conn).path(device.inner().path())?;
        let up = wired.build().await?.carrier().await?;
        zbus::Result::Ok(json!({"up": up, "address": address(conn, &device).await?}))
    };
    let wifi = async {
        let Some(device) = device(conn, WIFI).await? else {
            return Ok(Json::Null);
        };
        let wireless = WirelessProxy::builder(conn).path(device.inner().path())?;
        let active = wireless.build().await?.active_access_point().await?;
        if active.as_str() == "/" {
            return Ok(Json::Null);
        }
        let ap = AccessPointProxy::builder(conn).path(active)?.build().await?;
        zbus::Result::Ok(json!({
            "ssid": String::from_utf8_lossy(&ap.ssid().await?),
            "signal": dbm(ap.strength().await?),
            "address": address(conn, &device).await?,
        }))
    };
    Ok(json!({
        "ethernet": ethernet.await.map_err(failed)?,
        "wifi": wifi.await.map_err(failed)?,
    }))
}

/// The security setting for a network, from the ways to join it; none when it is open.
fn security<'a>(
    ways: &[Security],
    password: &'a str,
) -> Result<Option<HashMap<&'a str, Value<'a>>>, Failure> {
    // A network that takes both is joined with WPA2: NetworkManager's `wpa-psk` takes WPA3 too where
    // the driver can.
    let key_mgmt = if ways.contains(&Security::Wpa2) {
        // 8 to 63 characters, or the key itself as 64 hex digits.
        let key = password.len() == 64 && password.bytes().all(|b| b.is_ascii_hexdigit());
        if !(8..=63).contains(&password.len()) && !key {
            return Err(Code::WrongPassword.into());
        }
        "wpa-psk"
    } else if ways.contains(&Security::Wpa3) {
        if password.is_empty() {
            return Err(Code::WrongPassword.into());
        }
        "sae"
    } else if ways.contains(&Security::Open) {
        return Ok(None);
    } else {
        return Ok(Some(HashMap::from([("key-mgmt", Value::from("owe"))])));
    };
    Ok(Some(HashMap::from([
        ("key-mgmt", Value::from(key_mgmt)),
        ("psk", Value::from(password)),
    ])))
}

/// Why joining a network with a password (`secured`) or without one failed, from
/// `NMDeviceStateReason` and whether the FIBER had joined it by then.
fn why(reason: u32, joined: bool, secured: bool) -> Failure {
    const IP_CONFIG_UNAVAILABLE: u32 = 5;
    const NO_SECRETS: u32 = 7;
    const SUPPLICANT_DISCONNECT: u32 = 8;
    const SUPPLICANT_TIMEOUT: u32 = 11;
    const DHCP_START_FAILED: u32 = 15;
    const DHCP_FAILED: u32 = 17;
    const SSID_NOT_FOUND: u32 = 53;
    match reason {
        NO_SECRETS | SUPPLICANT_DISCONNECT | SUPPLICANT_TIMEOUT if secured && !joined => {
            Code::WrongPassword.into()
        }
        SSID_NOT_FOUND => Code::NoSuchNetwork.into(),
        IP_CONFIG_UNAVAILABLE | DHCP_START_FAILED..=DHCP_FAILED => Code::NoAddress.into(),
        // Something else, once the network had let it in: an address is all that was missing.
        _ if joined => Code::NoAddress.into(),
        _ => Failure::new(
            Code::Failed,
            format!("could not join the network (reason {reason})"),
        ),
    }
}

/// `wifi.connect`. A network that gives an address is kept, in place of what NetworkManager had for the
/// same one; one that does not leaves nothing behind.
pub async fn connect(conn: &Connection, ssid: &str, password: &str) -> Result<Json, Failure> {
    let over = Instant::now() + CONNECT;
    let wifi = Wifi::new(conn).await?;
    // The phone has mostly just asked for a scan: a second one took 8 s on a FIBER.
    let mut networks = wifi.networks().await.map_err(failed)?;
    if !networks.contains_key(ssid) {
        wifi.scan().await.map_err(failed)?;
        networks = wifi.networks().await.map_err(failed)?;
    }
    let network = networks.get(ssid).ok_or(Code::NoSuchNetwork)?;
    let security = security(&network.ways, password)?;
    let secured = security.is_some();

    let mut settings = HashMap::from([
        (
            "connection",
            HashMap::from([
                ("id", Value::from(ssid)),
                ("type", Value::from("802-11-wireless")),
            ]),
        ),
        (
            "802-11-wireless",
            HashMap::from([
                ("ssid", Value::from(ssid.as_bytes())),
                ("mode", Value::from("infrastructure")),
            ]),
        ),
    ]);
    if let Some(security) = security {
        settings.insert("802-11-wireless-security", security);
    }
    let device_path = wifi.device.inner().path().to_owned();
    let (profile, mut states) = async {
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .sender("org.freedesktop.NetworkManager")?
            .interface("org.freedesktop.NetworkManager.Device")?
            .member("StateChanged")?
            .path(device_path.clone())?
            .build();
        let mut states = MessageStream::for_match_rule(rule, conn, None).await?;
        let (profile, _, _) = NetworkManagerProxy::new(conn)
            .await?
            .add_and_activate_connection2(
                settings,
                &device_path,
                &ObjectPath::from_static_str("/")?,
                HashMap::from([("persist", Value::from("volatile"))]),
            )
            .await?;
        // What came before the answer is about the network the FIBER leaves.
        while let Some(Some(_)) = states.next().now_or_never() {}
        let profile = ProfileProxy::builder(conn).path(profile)?.build().await?;
        zbus::Result::Ok((profile, states))
    }
    .await
    .map_err(failed)?;

    let mut joined = false;
    let address = async {
        loop {
            let Some(message) = states.next().await else {
                return Err(failed("the connection to it is gone"));
            };
            let (new, _, reason) = message
                .and_then(|m| m.body().deserialize::<(u32, u32, u32)>())
                .map_err(failed)?;
            match new {
                FAILED => return Err(why(reason, joined, secured)),
                IP_CONFIG..=ACTIVATED => joined = true,
                _ => {}
            }
            if new == ACTIVATED {
                // Connected, with IPv6 perhaps before IPv4.
                loop {
                    if let Some(address) = address(conn, &wifi.device).await.map_err(failed)? {
                        return Ok(address);
                    }
                    tokio::time::sleep(LOOK).await;
                }
            }
        }
    };
    let result = tokio::time::timeout_at(over, address).await;
    let result = result.unwrap_or_else(|_| {
        Err(if joined {
            Code::NoAddress.into()
        } else {
            Failure::new(Code::Failed, "could not join the network in time")
        })
    });
    let kept = match result {
        Ok(address) => profile
            .update2(HashMap::new(), TO_DISK, HashMap::new())
            .await
            .map(|_| address)
            .map_err(failed),
        Err(failure) => Err(failure),
    };
    match kept {
        Ok(address) => {
            if let Err(e) = remove_others(conn, ssid, &profile).await {
                eprintln!("the phone: an older connection for the same network stays: {e}");
            }
            Ok(json!({"address": address}))
        }
        Err(failure) => {
            if let Err(e) = profile.delete().await {
                eprintln!("the phone: the network that did not work stays until the next start: {e}");
            }
            Err(failure)
        }
    }
}

/// Removes what NetworkManager has for the same network, but `kept`.
async fn remove_others(conn: &Connection, ssid: &str, kept: &ProfileProxy<'_>) -> zbus::Result<()> {
    for path in AllSettingsProxy::new(conn).await?.list_connections().await? {
        if path.as_str() == kept.inner().path().as_str() {
            continue;
        }
        let profile = ProfileProxy::builder(conn).path(path)?.build().await?;
        // One that was removed meanwhile has no settings.
        let Ok(settings) = profile.get_settings().await else {
            continue;
        };
        let same = settings
            .get("802-11-wireless")
            .and_then(|wifi| wifi.get("ssid")?.try_clone().ok())
            .and_then(|name| Vec::<u8>::try_from(name).ok())
            .is_some_and(|name| name == ssid.as_bytes());
        if same {
            profile.delete().await?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ways_to_join() {
        use Security::*;
        // The flags as NetworkManager's documentation has them.
        assert_eq!(Security::ways(0, 0, 0), [Open]);
        assert_eq!(Security::ways(1, 0, 0), [], "WEP");
        assert_eq!(Security::ways(1, 0, 0x188), [Wpa2]);
        assert_eq!(
            Security::ways(1, 0x144, 0),
            [Wpa2],
            "the first WPA counts as wpa2"
        );
        assert_eq!(Security::ways(1, 0, 0x588), [Wpa2, Wpa3]);
        assert_eq!(Security::ways(1, 0, 0x488), [Wpa3]);
        assert_eq!(Security::ways(1, 0, 0x288), [], "802.1X");
        assert_eq!(Security::ways(0, 0, 0x1000), [Open]);
        assert_eq!(Security::ways(0, 0, 0x888), [Owe]);
    }

    #[test]
    fn the_setting_for_the_password() {
        let key = |ways: &[Security], password: &str| {
            security(ways, password)
                .map(|setting| setting.map(|s| s["key-mgmt"].downcast_ref::<&str>().unwrap().to_owned()))
                .map_err(|e| e.code)
        };
        let psk = Ok(Some("wpa-psk".to_owned()));
        assert_eq!(key(&[Security::Wpa2], "12345678"), psk);
        assert_eq!(key(&[Security::Wpa2, Security::Wpa3], "12345678"), psk);
        assert_eq!(key(&[Security::Wpa2], &"a".repeat(64)), psk, "the key itself");
        for wrong in ["", "1234567", &"x".repeat(64)] {
            assert_eq!(key(&[Security::Wpa2], wrong), Err(Code::WrongPassword));
        }
        assert_eq!(key(&[Security::Wpa3], "short"), Ok(Some("sae".to_owned())));
        assert_eq!(key(&[Security::Wpa3], ""), Err(Code::WrongPassword));
        assert_eq!(key(&[Security::Open], "ignored"), Ok(None));
        assert_eq!(key(&[Security::Owe], ""), Ok(Some("owe".to_owned())));
    }

    #[test]
    fn why_it_failed() {
        let code = |reason, joined, secured| why(reason, joined, secured).code;
        assert_eq!(code(7, false, true), Code::WrongPassword);
        assert_eq!(code(11, false, false), Code::Failed, "there was no password");
        assert_eq!(code(53, false, true), Code::NoSuchNetwork);
        assert_eq!(code(17, true, true), Code::NoAddress);
        assert_eq!(code(8, true, true), Code::NoAddress);
        assert_eq!(code(1, false, true), Code::Failed);
        assert_eq!((dbm(100), dbm(72), dbm(0)), (-20, -48, -90));
    }
}
