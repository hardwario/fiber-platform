//! The profile on BlueZ, over the system bus with `zbus` (`docs/ble.md`): the GATT application with
//! its service and three characteristics, the advertisement, and the pairing agent that hands the
//! passkey to the LCD. Not tried on a FIBER yet (T29).
//!
//! The characteristics' flags are BlueZ's (`parse_chrc_flags` in BlueZ 5.82's
//! `src/gatt-database.c`): `secure-write` and `secure-notify` let only a link paired with LE Secure
//! Connections and the passkey write `rpc_rx` or turn on the notifications of `rpc_tx`; BlueZ
//! refuses the others, which is what makes a phone pair.

use std::collections::HashMap;

use futures_util::StreamExt;
use tokio::sync::mpsc;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, interface};

use super::session::{Bluetooth, Heard};
use super::{INFO, RPC_RX, RPC_TX, SERVICE};

const BLUEZ: &str = "org.bluez";
const APP: &str = "/io/hardwario/fiber/gatt";
const SERVICE_PATH: &str = "/io/hardwario/fiber/gatt/service0";
const INFO_PATH: &str = "/io/hardwario/fiber/gatt/service0/info";
const RPC_RX_PATH: &str = "/io/hardwario/fiber/gatt/service0/rpc_rx";
const RPC_TX_PATH: &str = "/io/hardwario/fiber/gatt/service0/rpc_tx";
const ADVERTISEMENT: &str = "/io/hardwario/fiber/advertisement";
const AGENT: &str = "/io/hardwario/fiber/agent";

/// The errors BlueZ understands from an application: `org.bluez.Error.*`.
#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
pub enum BluezError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected(String),
    InvalidOffset(String),
    NotSupported(String),
}

struct Service;

#[interface(name = "org.bluez.GattService1")]
impl Service {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> String {
        SERVICE.into()
    }

    #[zbus(property)]
    fn primary(&self) -> bool {
        true
    }
}

/// Which of the three a characteristic is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Info,
    RpcRx,
    RpcTx,
}

struct Characteristic {
    role: Role,
    /// `info`'s content.
    info: Vec<u8>,
    /// `rpc_tx`'s last piece: a change of it is a notification.
    value: Vec<u8>,
    heard: mpsc::UnboundedSender<Heard>,
}

fn device_of(options: &HashMap<String, OwnedValue>) -> Option<String> {
    let value = options.get("device")?;
    let path: ObjectPath<'_> = value.downcast_ref().ok()?;
    Some(path.to_string())
}

fn mtu_of(options: &HashMap<String, OwnedValue>) -> usize {
    options
        .get("mtu")
        .and_then(|v| v.downcast_ref::<u16>().ok())
        .map_or(super::pieces::MTU_AT_LEAST, usize::from)
}

#[interface(name = "org.bluez.GattCharacteristic1")]
impl Characteristic {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> String {
        match self.role {
            Role::Info => INFO,
            Role::RpcRx => RPC_RX,
            Role::RpcTx => RPC_TX,
        }
        .into()
    }

    #[zbus(property)]
    fn service(&self) -> OwnedObjectPath {
        OwnedObjectPath::from(ObjectPath::from_static_str_unchecked(SERVICE_PATH))
    }

    #[zbus(property)]
    fn flags(&self) -> Vec<String> {
        match self.role {
            Role::Info => vec!["read".into()],
            Role::RpcRx => vec!["secure-write".into()],
            Role::RpcTx => vec!["secure-notify".into()],
        }
    }

    #[zbus(property)]
    fn value(&self) -> Vec<u8> {
        self.value.clone()
    }

    /// `info`, read in parts when it is longer than the MTU (BlueZ passes the offset).
    fn read_value(&self, options: HashMap<String, OwnedValue>) -> Result<Vec<u8>, BluezError> {
        if self.role != Role::Info {
            return Err(BluezError::NotSupported("only info is read".into()));
        }
        let offset = options
            .get("offset")
            .and_then(|v| v.downcast_ref::<u16>().ok())
            .map_or(0, usize::from);
        if offset > self.info.len() {
            return Err(BluezError::InvalidOffset(format!("{offset}")));
        }
        Ok(self.info[offset..].to_vec())
    }

    fn write_value(&self, value: Vec<u8>, options: HashMap<String, OwnedValue>) -> Result<(), BluezError> {
        if self.role != Role::RpcRx {
            return Err(BluezError::NotSupported("only rpc_rx is written".into()));
        }
        let Some(device) = device_of(&options) else {
            return Err(BluezError::Rejected("no device".into()));
        };
        let _ = self.heard.send(Heard::Piece {
            device,
            mtu: mtu_of(&options),
            bytes: value,
        });
        Ok(())
    }

    /// BlueZ sends the notifications to every link that turned them on; nothing to do here.
    fn start_notify(&self) {}

    fn stop_notify(&self) {}
}

struct Advertisement {
    name: String,
}

#[interface(name = "org.bluez.LEAdvertisement1")]
impl Advertisement {
    fn release(&self) {}

    #[zbus(property, name = "Type")]
    fn kind(&self) -> String {
        "peripheral".into()
    }

    /// The UUID goes in the advertisement; it fills 18 of its 31 bytes (`docs/ble.md`).
    #[zbus(property, name = "ServiceUUIDs")]
    fn service_uuids(&self) -> Vec<String> {
        vec![SERVICE.into()]
    }

    /// BlueZ 5.82 puts the name in the scan response (`generate_scan_rsp` in `src/advertising.c`).
    #[zbus(property)]
    fn local_name(&self) -> String {
        self.name.clone()
    }
}

/// The pairing agent: the FIBER shows the passkey, the phone types it (`DisplayOnly`). Anything
/// that is not a passkey shown is refused, so a link without a passkey never pairs.
struct PairingAgent {
    heard: mpsc::UnboundedSender<Heard>,
}

#[interface(name = "org.bluez.Agent1")]
impl PairingAgent {
    fn release(&self) {}

    fn request_pin_code(&self, _device: OwnedObjectPath) -> Result<String, BluezError> {
        Err(BluezError::Rejected("a passkey, not a PIN".into()))
    }

    fn display_pin_code(&self, _device: OwnedObjectPath, _pincode: String) -> Result<(), BluezError> {
        Err(BluezError::Rejected("a passkey, not a PIN".into()))
    }

    fn request_passkey(&self, _device: OwnedObjectPath) -> Result<u32, BluezError> {
        Err(BluezError::Rejected("the FIBER shows the passkey".into()))
    }

    fn display_passkey(&self, _device: OwnedObjectPath, passkey: u32, _entered: u16) {
        let _ = self.heard.send(Heard::Passkey(passkey));
    }

    fn request_confirmation(&self, _device: OwnedObjectPath, _passkey: u32) -> Result<(), BluezError> {
        Err(BluezError::Rejected("the FIBER shows the passkey".into()))
    }

    fn request_authorization(&self, _device: OwnedObjectPath) -> Result<(), BluezError> {
        Err(BluezError::Rejected("pairing needs the passkey".into()))
    }

    fn authorize_service(&self, _device: OwnedObjectPath, _uuid: String) -> Result<(), BluezError> {
        Err(BluezError::Rejected("no other service".into()))
    }

    fn cancel(&self) {
        let _ = self.heard.send(Heard::PasskeyDone);
    }
}

/// BlueZ, as the session drives it.
pub struct BlueZ {
    connection: Connection,
    adapter: OwnedObjectPath,
    advertising: bool,
}

type Objects = HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>>;

async fn objects(connection: &Connection) -> zbus::Result<Objects> {
    let reply = connection
        .call_method(
            Some(BLUEZ),
            "/",
            Some("org.freedesktop.DBus.ObjectManager"),
            "GetManagedObjects",
            &(),
        )
        .await?;
    reply.body().deserialize()
}

fn flag(properties: &HashMap<String, OwnedValue>, name: &str) -> bool {
    properties
        .get(name)
        .and_then(|v| v.downcast_ref::<bool>().ok())
        .unwrap_or(false)
}

async fn set(
    connection: &Connection,
    path: &str,
    interface: &str,
    name: &str,
    value: Value<'_>,
) -> zbus::Result<()> {
    connection
        .call_method(
            Some(BLUEZ),
            path,
            Some("org.freedesktop.DBus.Properties"),
            "Set",
            &(interface, name, value),
        )
        .await
        .map(|_| ())
}

/// Registers the profile with BlueZ: the adapter powered and not pairable, the GATT application
/// and the agent in place, and a watch on the devices. The advertisement waits for the window.
pub async fn start(
    identity: &crate::agent::topics::Identity,
) -> Result<(BlueZ, mpsc::UnboundedReceiver<Heard>), String> {
    let connection = Connection::system()
        .await
        .map_err(|e| format!("no system bus: {e}"))?;
    let all = objects(&connection)
        .await
        .map_err(|e| format!("BlueZ does not answer: {e}"))?;
    let adapter = all
        .iter()
        .filter(|(_, interfaces)| {
            interfaces.contains_key("org.bluez.Adapter1") && interfaces.contains_key("org.bluez.GattManager1")
        })
        .map(|(path, _)| path.clone())
        .min_by(|a, b| a.as_str().cmp(b.as_str()))
        .ok_or("no Bluetooth adapter")?;
    let (heard, received) = mpsc::unbounded_channel();
    let bluez = BlueZ {
        connection: connection.clone(),
        adapter: adapter.clone(),
        advertising: false,
    };
    bluez
        .register(identity, heard.clone())
        .await
        .map_err(|e| format!("{e}"))?;
    tokio::spawn(watch(connection, heard));
    Ok((bluez, received))
}

impl BlueZ {
    pub fn connection(&self) -> Connection {
        self.connection.clone()
    }

    async fn register(
        &self,
        identity: &crate::agent::topics::Identity,
        heard: mpsc::UnboundedSender<Heard>,
    ) -> zbus::Result<()> {
        let adapter = self.adapter.as_str();
        set(
            &self.connection,
            adapter,
            "org.bluez.Adapter1",
            "Powered",
            Value::from(true),
        )
        .await?;
        set(
            &self.connection,
            adapter,
            "org.bluez.Adapter1",
            "Pairable",
            Value::from(false),
        )
        .await?;
        set(
            &self.connection,
            adapter,
            "org.bluez.Adapter1",
            "PairableTimeout",
            Value::from(0u32),
        )
        .await?;
        let server = self.connection.object_server();
        server.at(APP, zbus::fdo::ObjectManager).await?;
        server.at(SERVICE_PATH, Service).await?;
        for (path, role) in [
            (INFO_PATH, Role::Info),
            (RPC_RX_PATH, Role::RpcRx),
            (RPC_TX_PATH, Role::RpcTx),
        ] {
            let characteristic = Characteristic {
                role,
                info: super::info(identity),
                value: Vec::new(),
                heard: heard.clone(),
            };
            server.at(path, characteristic).await?;
        }
        server
            .at(
                ADVERTISEMENT,
                Advertisement {
                    name: identity.name.clone(),
                },
            )
            .await?;
        server.at(AGENT, PairingAgent { heard }).await?;
        let options: HashMap<&str, Value<'_>> = HashMap::new();
        self.connection
            .call_method(
                Some(BLUEZ),
                adapter,
                Some("org.bluez.GattManager1"),
                "RegisterApplication",
                &(ObjectPath::from_static_str_unchecked(APP), options),
            )
            .await?;
        let agent = ObjectPath::from_static_str_unchecked(AGENT);
        self.connection
            .call_method(
                Some(BLUEZ),
                "/org/bluez",
                Some("org.bluez.AgentManager1"),
                "RegisterAgent",
                &(&agent, "DisplayOnly"),
            )
            .await?;
        self.connection
            .call_method(
                Some(BLUEZ),
                "/org/bluez",
                Some("org.bluez.AgentManager1"),
                "RequestDefaultAgent",
                &(&agent,),
            )
            .await?;
        Ok(())
    }

    /// The devices with a bond, or connected.
    async fn devices(&self, with: &str) -> Vec<OwnedObjectPath> {
        let Ok(all) = objects(&self.connection).await else {
            return Vec::new();
        };
        all.into_iter()
            .filter_map(|(path, interfaces)| {
                let device = interfaces.get("org.bluez.Device1")?;
                let wanted = match with {
                    "bond" => flag(device, "Paired") || flag(device, "Bonded"),
                    _ => flag(device, "Connected"),
                };
                (wanted && path.as_str().starts_with(self.adapter.as_str())).then_some(path)
            })
            .collect()
    }

    async fn remove(&self, device: &OwnedObjectPath) {
        let removed = self
            .connection
            .call_method(
                Some(BLUEZ),
                self.adapter.as_str(),
                Some("org.bluez.Adapter1"),
                "RemoveDevice",
                &(device,),
            )
            .await;
        if let Err(e) = removed {
            eprintln!("Bluetooth: cannot remove the bond of {}: {e}", device.as_str());
        }
    }
}

impl Bluetooth for BlueZ {
    async fn open(&mut self) -> Result<(), String> {
        let adapter = self.adapter.as_str();
        set(
            &self.connection,
            adapter,
            "org.bluez.Adapter1",
            "Powered",
            Value::from(true),
        )
        .await
        .map_err(|e| format!("the adapter does not power on: {e}"))?;
        set(
            &self.connection,
            adapter,
            "org.bluez.Adapter1",
            "Pairable",
            Value::from(true),
        )
        .await
        .map_err(|e| format!("the adapter is not pairable: {e}"))?;
        if !self.advertising {
            let options: HashMap<&str, Value<'_>> = HashMap::new();
            self.connection
                .call_method(
                    Some(BLUEZ),
                    adapter,
                    Some("org.bluez.LEAdvertisingManager1"),
                    "RegisterAdvertisement",
                    &(ObjectPath::from_static_str_unchecked(ADVERTISEMENT), options),
                )
                .await
                .map_err(|e| format!("cannot advertise: {e}"))?;
            self.advertising = true;
        }
        Ok(())
    }

    async fn close(&mut self) {
        let adapter = self.adapter.clone();
        if self.advertising {
            let _ = self
                .connection
                .call_method(
                    Some(BLUEZ),
                    adapter.as_str(),
                    Some("org.bluez.LEAdvertisingManager1"),
                    "UnregisterAdvertisement",
                    &(ObjectPath::from_static_str_unchecked(ADVERTISEMENT),),
                )
                .await;
            self.advertising = false;
        }
        if let Err(e) = set(
            &self.connection,
            adapter.as_str(),
            "org.bluez.Adapter1",
            "Pairable",
            Value::from(false),
        )
        .await
        {
            eprintln!("Bluetooth: the adapter stays pairable: {e}");
        }
        for device in self.devices("connected").await {
            self.disconnect(device.as_str()).await;
        }
    }

    async fn disconnect(&mut self, device: &str) {
        let _ = self
            .connection
            .call_method(Some(BLUEZ), device, Some("org.bluez.Device1"), "Disconnect", &())
            .await;
    }

    async fn keep_only(&mut self, device: &str) {
        for other in self.devices("bond").await {
            if other.as_str() != device {
                self.remove(&other).await;
            }
        }
    }

    async fn forget(&mut self) {
        for device in self.devices("bond").await {
            self.remove(&device).await;
        }
    }

    async fn notify(&mut self, piece: Vec<u8>) {
        let server = self.connection.object_server();
        let Ok(characteristic) = server.interface::<_, Characteristic>(RPC_TX_PATH).await else {
            return;
        };
        let mut tx = characteristic.get_mut().await;
        tx.value = piece;
        if let Err(e) = tx.value_changed(characteristic.signal_emitter()).await {
            eprintln!("Bluetooth: a notification was not sent: {e}");
        }
    }
}

/// Watches BlueZ's devices: a phone connected or gone, a phone that paired.
async fn watch(connection: Connection, heard: mpsc::UnboundedSender<Heard>) {
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender(BLUEZ)
        .and_then(|b| b.interface("org.freedesktop.DBus.Properties"))
        .and_then(|b| b.member("PropertiesChanged"))
        .and_then(|b| b.add_arg("org.bluez.Device1"))
        .map(|b| b.build());
    let rule = match rule {
        Ok(rule) => rule,
        Err(e) => {
            eprintln!("Bluetooth: cannot watch the devices: {e}");
            return;
        }
    };
    let mut stream = match zbus::MessageStream::for_match_rule(rule, &connection, None).await {
        Ok(stream) => stream,
        Err(e) => {
            eprintln!("Bluetooth: cannot watch the devices: {e}");
            return;
        }
    };
    while let Some(message) = stream.next().await {
        let Ok(message) = message else { continue };
        let header = message.header();
        let Some(path) = header.path() else { continue };
        let device = path.to_string();
        let Ok((_, changed, _)) = message
            .body()
            .deserialize::<(String, HashMap<String, OwnedValue>, Vec<String>)>()
        else {
            continue;
        };
        if let Some(connected) = changed
            .get("Connected")
            .and_then(|v| v.downcast_ref::<bool>().ok())
        {
            let event = if connected {
                Heard::Connected(device.clone())
            } else {
                Heard::Disconnected(device.clone())
            };
            if heard.send(event).is_err() {
                return;
            }
        }
        if changed.get("Paired").and_then(|v| v.downcast_ref::<bool>().ok()) == Some(true)
            && (heard.send(Heard::Paired(device.clone())).is_err() || heard.send(Heard::PasskeyDone).is_err())
        {
            return;
        }
    }
}
