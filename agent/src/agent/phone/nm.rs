//! Wi-Fi through NetworkManager on the system bus (`docs/ble.md`, "The requests"), which Raspberry
//! Pi OS uses for its network. The agent's user may scan, connect and keep a connection by the
//! polkit rule of the `agent` role. Not tried on a FIBER yet (T29).
//!
//! The numbers are NetworkManager's (`nm-dbus-interface.h`): device types and states, the reasons
//! a device fails, the flags of an access point.

use std::collections::HashMap;
use std::time::Duration;

use tokio::time::Instant;
use zbus::Connection;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

use super::requests::{AccessPoint, Ethernet, NetStatus, Refusal, Security, Wifi, WifiLink};

const NM: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";
const DEVICE: &str = "org.freedesktop.NetworkManager.Device";
const WIRELESS: &str = "org.freedesktop.NetworkManager.Device.Wireless";
const AP: &str = "org.freedesktop.NetworkManager.AccessPoint";

const TYPE_ETHERNET: u32 = 1;
const TYPE_WIFI: u32 = 2;
const STATE_UNAVAILABLE: u32 = 20;
const STATE_IP_CONFIG: u32 = 70;
const STATE_ACTIVATED: u32 = 100;
const ACTIVE_ACTIVATED: u32 = 2;
const ACTIVE_DEACTIVATED: u32 = 4;

const AP_PRIVACY: u32 = 0x1;
const KEY_MGMT_PSK: u32 = 0x100;
const KEY_MGMT_802_1X: u32 = 0x200;
const KEY_MGMT_SAE: u32 = 0x400;
const KEY_MGMT_OWE: u32 = 0x800;

/// How long a scan may take before the access points known so far are answered: inside the 15 s
/// the app waits.
const SCAN_AT_MOST: Duration = Duration::from_secs(10);
/// How long joining may take before it is given up: inside the 45 s the app waits.
const CONNECT_AT_MOST: Duration = Duration::from_secs(40);
const POLL: Duration = Duration::from_millis(250);

/// How an access point is protected, from its flags; none for what a password alone cannot join
/// (WEP, WPA-Enterprise, OWE).
pub fn security(flags: u32, wpa: u32, rsn: u32) -> Option<Security> {
    let keys = wpa | rsn;
    if keys == 0 {
        return (flags & AP_PRIVACY == 0).then_some(Security::Open);
    }
    if keys & (KEY_MGMT_802_1X | KEY_MGMT_OWE) != 0 && keys & (KEY_MGMT_PSK | KEY_MGMT_SAE) == 0 {
        return None;
    }
    if keys & KEY_MGMT_SAE != 0 {
        Some(Security::Wpa3)
    } else if keys & KEY_MGMT_PSK != 0 {
        Some(Security::Wpa2)
    } else {
        None
    }
}

/// dBm from NetworkManager's strength in percent: the inverse of its own mapping (-100 dBm is 0 %,
/// -40 dBm is 100 %, `nm_wifi_utils_level_to_quality`). Only as close as the percent is.
pub fn dbm(strength: u8) -> i16 {
    i16::from(strength.min(100)) * 60 / 100 - 100
}

/// Why a device failed, as a code: its reason (`NMDeviceStateReason`).
pub fn refusal(reason: u32) -> Refusal {
    match reason {
        // no secrets, the supplicant disconnected, its configuration failed, it failed, it timed out
        7..=11 => Refusal::new("wrong_password", "wrong password"),
        // no IP configuration, DHCP did not start, a DHCP error, DHCP failed
        5 | 15..=17 => Refusal::new("no_address", "no address"),
        // the SSID was not found
        53 => Refusal::new("no_such_network", "no such network"),
        _ => Refusal::failed(format!("the connection failed (NetworkManager reason {reason})")),
    }
}

pub struct NetworkManager {
    connection: Connection,
}

fn failed(e: impl std::fmt::Display) -> Refusal {
    Refusal::failed(format!("NetworkManager: {e}"))
}

impl NetworkManager {
    pub fn new(connection: Connection) -> Self {
        NetworkManager { connection }
    }

    async fn call<B, R>(&self, path: &str, interface: &str, method: &str, body: &B) -> Result<R, Refusal>
    where
        B: serde::Serialize + zbus::zvariant::DynamicType,
        R: for<'d> serde::Deserialize<'d> + zbus::zvariant::Type,
    {
        let reply = self
            .connection
            .call_method(Some(NM), path, Some(interface), method, body)
            .await
            .map_err(failed)?;
        reply.body().deserialize().map_err(failed)
    }

    async fn get<T>(&self, path: &str, interface: &str, name: &str) -> Result<T, Refusal>
    where
        T: TryFrom<OwnedValue>,
        T::Error: std::fmt::Display,
    {
        let value: OwnedValue = self
            .call(path, "org.freedesktop.DBus.Properties", "Get", &(interface, name))
            .await?;
        T::try_from(value).map_err(failed)
    }

    /// The first device of a type: its path and state.
    async fn device(&self, kind: u32) -> Result<Option<(OwnedObjectPath, u32)>, Refusal> {
        let devices: Vec<OwnedObjectPath> = self.call(NM_PATH, NM, "GetDevices", &()).await?;
        for device in devices {
            if self.get::<u32>(device.as_str(), DEVICE, "DeviceType").await? == kind {
                let state = self.get::<u32>(device.as_str(), DEVICE, "State").await?;
                return Ok(Some((device, state)));
            }
        }
        Ok(None)
    }

    async fn wifi_device(&self) -> Result<OwnedObjectPath, Refusal> {
        match self.device(TYPE_WIFI).await? {
            Some((_, state)) if state <= STATE_UNAVAILABLE => Err(Refusal::failed(
                "Wi-Fi is not available on this FIBER (turned off?)",
            )),
            Some((device, _)) => Ok(device),
            None => Err(Refusal::failed("this FIBER has no Wi-Fi")),
        }
    }

    /// The first IPv4 address of an IP4Config object.
    async fn address(&self, config: &OwnedObjectPath) -> Option<String> {
        if config.as_str() == "/" {
            return None;
        }
        let data: Vec<HashMap<String, OwnedValue>> = self
            .get(
                config.as_str(),
                "org.freedesktop.NetworkManager.IP4Config",
                "AddressData",
            )
            .await
            .ok()?;
        let first = data.first()?;
        String::try_from(first.get("address")?.try_clone().ok()?).ok()
    }

    async fn device_address(&self, device: &OwnedObjectPath) -> Option<String> {
        let config: OwnedObjectPath = self.get(device.as_str(), DEVICE, "Ip4Config").await.ok()?;
        self.address(&config).await
    }

    async fn access_point(&self, path: &OwnedObjectPath) -> Result<AccessPoint, Refusal> {
        let ssid: Vec<u8> = self.get(path.as_str(), AP, "Ssid").await?;
        let strength: u8 = self.get(path.as_str(), AP, "Strength").await?;
        let flags: u32 = self.get(path.as_str(), AP, "Flags").await?;
        let wpa: u32 = self.get(path.as_str(), AP, "WpaFlags").await?;
        let rsn: u32 = self.get(path.as_str(), AP, "RsnFlags").await?;
        Ok(AccessPoint {
            ssid: String::from_utf8_lossy(&ssid).into_owned(),
            signal: dbm(strength),
            security: security(flags, wpa, rsn),
        })
    }

    async fn access_points(&self, device: &OwnedObjectPath) -> Result<Vec<AccessPoint>, Refusal> {
        let paths: Vec<OwnedObjectPath> = self
            .call(device.as_str(), WIRELESS, "GetAllAccessPoints", &())
            .await?;
        let mut heard = Vec::new();
        for path in paths {
            // An access point can go between the list and the read.
            if let Ok(ap) = self.access_point(&path).await {
                heard.push(ap);
            }
        }
        Ok(heard)
    }

    /// A fresh scan, waited for until NetworkManager says it is done or [`SCAN_AT_MOST`] is over.
    /// A scan refused (one ran a moment ago) leaves the last one's access points.
    async fn rescan(&self, device: &OwnedObjectPath) {
        let before: i64 = self
            .get(device.as_str(), WIRELESS, "LastScan")
            .await
            .unwrap_or(-1);
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        if self
            .call::<_, ()>(device.as_str(), WIRELESS, "RequestScan", &(options,))
            .await
            .is_err()
        {
            return;
        }
        let until = Instant::now() + SCAN_AT_MOST;
        while Instant::now() < until {
            tokio::time::sleep(POLL).await;
            let last: i64 = self
                .get(device.as_str(), WIRELESS, "LastScan")
                .await
                .unwrap_or(before);
            if last != before {
                return;
            }
        }
    }

    /// The saved connections for this SSID: replaced by the new one, so a new password counts.
    async fn saved(&self, ssid: &[u8]) -> Vec<OwnedObjectPath> {
        let settings = "/org/freedesktop/NetworkManager/Settings";
        let Ok(all) = self
            .call::<_, Vec<OwnedObjectPath>>(
                settings,
                "org.freedesktop.NetworkManager.Settings",
                "ListConnections",
                &(),
            )
            .await
        else {
            return Vec::new();
        };
        let mut same = Vec::new();
        for path in all {
            let Ok(got) = self
                .call::<_, HashMap<String, HashMap<String, OwnedValue>>>(
                    path.as_str(),
                    "org.freedesktop.NetworkManager.Settings.Connection",
                    "GetSettings",
                    &(),
                )
                .await
            else {
                continue;
            };
            let theirs = got
                .get("802-11-wireless")
                .and_then(|w| w.get("ssid"))
                .and_then(|v| v.try_clone().ok())
                .and_then(|v| Vec::<u8>::try_from(v).ok());
            if theirs.as_deref() == Some(ssid) {
                same.push(path);
            }
        }
        same
    }

    async fn delete(&self, connection: &OwnedObjectPath) {
        let _ = self
            .call::<_, ()>(
                connection.as_str(),
                "org.freedesktop.NetworkManager.Settings.Connection",
                "Delete",
                &(),
            )
            .await;
    }

    /// Waits for an activation: the address, or why it failed.
    async fn activation(
        &self,
        device: &OwnedObjectPath,
        active: &OwnedObjectPath,
    ) -> Result<String, Refusal> {
        let until = Instant::now() + CONNECT_AT_MOST;
        let mut furthest = 0;
        while Instant::now() < until {
            tokio::time::sleep(POLL).await;
            let state = self
                .get::<u32>(device.as_str(), DEVICE, "State")
                .await
                .unwrap_or(0);
            furthest = furthest.max(state);
            // The active connection's object goes when the activation ends without success.
            let active_state = self
                .get::<u32>(
                    active.as_str(),
                    "org.freedesktop.NetworkManager.Connection.Active",
                    "State",
                )
                .await
                .unwrap_or(ACTIVE_DEACTIVATED);
            if active_state == ACTIVE_ACTIVATED && state == STATE_ACTIVATED {
                return self
                    .device_address(device)
                    .await
                    .ok_or_else(|| Refusal::new("no_address", "no address"));
            }
            if active_state == ACTIVE_DEACTIVATED {
                let (_, reason): (u32, u32) = self.get(device.as_str(), DEVICE, "StateReason").await?;
                return Err(refusal(reason));
            }
        }
        Err(if furthest >= STATE_IP_CONFIG {
            Refusal::new("no_address", "no address")
        } else {
            Refusal::failed(format!("not joined within {} s", CONNECT_AT_MOST.as_secs()))
        })
    }
}

impl Wifi for NetworkManager {
    async fn scan(&self) -> Result<Vec<AccessPoint>, Refusal> {
        let device = self.wifi_device().await?;
        self.rescan(&device).await;
        self.access_points(&device).await
    }

    async fn connect(&self, ssid: &str, password: &str) -> Result<String, Refusal> {
        let device = self.wifi_device().await?;
        let heard = |all: Vec<AccessPoint>| {
            super::requests::networks(all)
                .into_iter()
                .find(|n| n.ssid == ssid)
        };
        let network = match heard(self.access_points(&device).await?) {
            Some(network) => network,
            None => {
                self.rescan(&device).await;
                heard(self.access_points(&device).await?)
                    .ok_or_else(|| Refusal::new("no_such_network", "no such network"))?
            }
        };
        let key_mgmt = match network.security {
            Some(Security::Open) | None => None,
            Some(Security::Wpa2) => Some("wpa-psk"),
            Some(Security::Wpa3) => Some("sae"),
        };
        if key_mgmt.is_some() && !(8..=63).contains(&password.len()) {
            return Err(Refusal::new(
                "wrong_password",
                "wrong password: a WPA password has 8 to 63 characters",
            ));
        }
        for old in self.saved(ssid.as_bytes()).await {
            self.delete(&old).await;
        }
        let mut settings: HashMap<&str, HashMap<&str, Value<'_>>> = HashMap::new();
        settings.insert(
            "connection",
            HashMap::from([
                ("id", Value::from(ssid)),
                ("type", Value::from("802-11-wireless")),
                ("autoconnect", Value::from(true)),
            ]),
        );
        settings.insert(
            "802-11-wireless",
            HashMap::from([
                ("ssid", Value::from(ssid.as_bytes())),
                ("mode", Value::from("infrastructure")),
            ]),
        );
        if let Some(key_mgmt) = key_mgmt {
            settings.insert(
                "802-11-wireless-security",
                HashMap::from([
                    ("key-mgmt", Value::from(key_mgmt)),
                    ("psk", Value::from(password)),
                ]),
            );
        }
        settings.insert("ipv4", HashMap::from([("method", Value::from("auto"))]));
        settings.insert("ipv6", HashMap::from([("method", Value::from("auto"))]));
        let (connection, active): (OwnedObjectPath, OwnedObjectPath) = self
            .call(
                NM_PATH,
                NM,
                "AddAndActivateConnection",
                &(settings, &device, ObjectPath::from_static_str_unchecked("/")),
            )
            .await?;
        let joined = self.activation(&device, &active).await;
        if joined.is_err() {
            // A wrong password is not kept, and NetworkManager does not try it again.
            self.delete(&connection).await;
        }
        joined
    }

    async fn status(&self) -> Result<NetStatus, Refusal> {
        let ethernet = match self.device(TYPE_ETHERNET).await? {
            Some((device, state)) => Some(Ethernet {
                up: state == STATE_ACTIVATED,
                address: self.device_address(&device).await,
            }),
            None => None,
        };
        let wifi = match self.device(TYPE_WIFI).await? {
            Some((device, STATE_ACTIVATED)) => {
                let ap: OwnedObjectPath = self.get(device.as_str(), WIRELESS, "ActiveAccessPoint").await?;
                match self.access_point(&ap).await {
                    Ok(ap) => Some(WifiLink {
                        ssid: ap.ssid,
                        signal: ap.signal,
                        address: self.device_address(&device).await,
                    }),
                    Err(_) => None,
                }
            }
            _ => None,
        };
        Ok(NetStatus { ethernet, wifi })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn security_from_the_flags() {
        assert_eq!(security(0, 0, 0), Some(Security::Open));
        assert_eq!(security(AP_PRIVACY, 0, 0), None, "WEP");
        assert_eq!(security(AP_PRIVACY, 0, KEY_MGMT_PSK), Some(Security::Wpa2));
        assert_eq!(
            security(AP_PRIVACY, KEY_MGMT_PSK, 0),
            Some(Security::Wpa2),
            "WPA1 joins as wpa-psk"
        );
        assert_eq!(security(AP_PRIVACY, 0, KEY_MGMT_SAE), Some(Security::Wpa3));
        assert_eq!(
            security(AP_PRIVACY, 0, KEY_MGMT_PSK | KEY_MGMT_SAE),
            Some(Security::Wpa3)
        );
        assert_eq!(security(AP_PRIVACY, 0, KEY_MGMT_802_1X), None, "enterprise");
        assert_eq!(security(0, 0, KEY_MGMT_OWE), None, "enhanced open");
    }

    #[test]
    fn strength_to_dbm() {
        assert_eq!(dbm(100), -40);
        assert_eq!(dbm(0), -100);
        assert_eq!(dbm(80), -52);
        assert_eq!(dbm(255), -40);
    }

    #[test]
    fn reasons_to_codes() {
        assert_eq!(refusal(7).code, "wrong_password");
        assert_eq!(refusal(8).code, "wrong_password");
        assert_eq!(refusal(17).code, "no_address");
        assert_eq!(refusal(5).code, "no_address");
        assert_eq!(refusal(53).code, "no_such_network");
        assert_eq!(refusal(36).code, "failed");
    }
}
