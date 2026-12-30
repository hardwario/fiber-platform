//! The FIBER's side of the Bluetooth profile (`docs/ble.md`), through BlueZ on the system bus: the
//! service with its three characteristics, the advertisement, and the pairing agent that shows the
//! passkey. All of it is there only between [`Bluez::open`] and [`Bluez::close`].

use std::collections::HashMap;

use futures_util::StreamExt;
use tokio::sync::{mpsc, oneshot};
use zbus::fdo::{ObjectManager, ObjectManagerProxy};
use zbus::names::OwnedInterfaceName;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};
use zbus::{Connection, MatchRule, MessageStream, interface, message, proxy};

use super::pieces::SMALLEST_MTU;

const SERVICE_UUID: &str = "ea5e3690-d1ce-481c-91c3-6bb8d435935a";
const INFO_UUID: &str = "ea5e3691-d1ce-481c-91c3-6bb8d435935a";
const RX_UUID: &str = "ea5e3692-d1ce-481c-91c3-6bb8d435935a";
const TX_UUID: &str = "ea5e3693-d1ce-481c-91c3-6bb8d435935a";

/// Our objects on the bus. BlueZ takes everything below [`APP`] for the service, so the other two are
/// beside it.
const APP: &str = "/com/hardwario/fiber/phone";
const SERVICE: &str = "/com/hardwario/fiber/phone/service";
const INFO: &str = "/com/hardwario/fiber/phone/service/info";
const RX: &str = "/com/hardwario/fiber/phone/service/rx";
const TX: &str = "/com/hardwario/fiber/phone/service/tx";
const AGENT: &str = "/com/hardwario/fiber/pairing";
const ADVERTISEMENT: &str = "/com/hardwario/fiber/advertisement";

const BLUEZ: &str = "org.bluez";
const DEVICE: &str = "org.bluez.Device1";
const CHARACTERISTIC: &str = "org.bluez.GattCharacteristic1";
const PROPERTIES: &str = "org.freedesktop.DBus.Properties";

/// How often it advertises, in ms: BlueZ's own 1280 ms is long to wait for in front of a phone.
const EVERY_MS: (u32, u32) = (100, 150);

/// The longest name a scan response has room for: 31 bytes, and two in front of the name.
const LONGEST_NAME: usize = 29;

/// Objects on the bus: by path, by interface, their properties.
type Objects = HashMap<OwnedObjectPath, HashMap<OwnedInterfaceName, HashMap<String, OwnedValue>>>;

#[proxy(
    interface = "org.bluez.Adapter1",
    default_service = "org.bluez",
    gen_blocking = false
)]
trait Adapter {
    fn remove_device(&self, device: &ObjectPath<'_>) -> zbus::Result<()>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn powered(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_powered(&self, on: bool) -> zbus::Result<()>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn pairable(&self) -> zbus::Result<bool>;
    #[zbus(property)]
    fn set_pairable(&self, on: bool) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.bluez.Device1",
    default_service = "org.bluez",
    gen_blocking = false
)]
trait Device {
    fn disconnect(&self) -> zbus::Result<()>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn address(&self) -> zbus::Result<String>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn paired(&self) -> zbus::Result<bool>;
    #[zbus(property(emits_changed_signal = "false"))]
    fn connected(&self) -> zbus::Result<bool>;
}

#[proxy(
    interface = "org.bluez.GattManager1",
    default_service = "org.bluez",
    gen_blocking = false
)]
trait GattManager {
    fn register_application(
        &self,
        application: &ObjectPath<'_>,
        options: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<()>;
    fn unregister_application(&self, application: &ObjectPath<'_>) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.bluez.LEAdvertisingManager1",
    default_service = "org.bluez",
    gen_blocking = false
)]
trait AdvertisingManager {
    fn register_advertisement(
        &self,
        advertisement: &ObjectPath<'_>,
        options: HashMap<&str, Value<'_>>,
    ) -> zbus::Result<()>;
    fn unregister_advertisement(&self, advertisement: &ObjectPath<'_>) -> zbus::Result<()>;
}

#[proxy(
    interface = "org.bluez.AgentManager1",
    default_service = "org.bluez",
    default_path = "/org/bluez",
    gen_blocking = false
)]
trait AgentManager {
    fn register_agent(&self, agent: &ObjectPath<'_>, capability: &str) -> zbus::Result<()>;
    fn request_default_agent(&self, agent: &ObjectPath<'_>) -> zbus::Result<()>;
    fn unregister_agent(&self, agent: &ObjectPath<'_>) -> zbus::Result<()>;
}

/// What BlueZ tells. A `Say` waits for whether the device may.
#[derive(Debug)]
pub enum Event {
    /// A device reads `info`.
    Uses(String, Say),
    /// It pairs: the six digits to show.
    Passkey(String, u32, Say),
    /// The pairing was given up.
    PairingOver,
    /// It has paired.
    Paired(String),
    /// A piece on `rpc_rx`, and the MTU of the link.
    Write {
        device: String,
        piece: Vec<u8>,
        mtu: usize,
        say: Say,
    },
    Left(String),
}

pub type Say = oneshot::Sender<bool>;

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
enum Refused {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected(String),
    NotAuthorized(String),
    InvalidOffset(String),
}

type Events = mpsc::UnboundedSender<Event>;

/// Asks the window whether a device may, with the event `make` makes.
async fn ask(events: &Events, make: impl FnOnce(Say) -> Event) -> Result<(), Refused> {
    let (say, said) = oneshot::channel();
    let _ = events.send(make(say));
    match said.await {
        Ok(true) => Ok(()),
        _ => Err(Refused::NotAuthorized("another phone is connected".into())),
    }
}

struct Service;

#[interface(name = "org.bluez.GattService1")]
impl Service {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> &str {
        SERVICE_UUID
    }

    #[zbus(property)]
    fn primary(&self) -> bool {
        true
    }
}

struct Characteristic {
    uuid: &'static str,
    /// What BlueZ lets a phone do, and on what link.
    flags: &'static [&'static str],
    /// What a read gives.
    value: Vec<u8>,
    events: Events,
}

/// The device, the offset and the MTU in the options of a read or a write.
fn options(options: &HashMap<String, OwnedValue>) -> Option<(String, usize, usize)> {
    let number = |name: &str| options.get(name).and_then(|v| u16::try_from(v).ok());
    let device = options.get("device")?.downcast_ref::<ObjectPath>().ok()?;
    let offset = number("offset").unwrap_or(0).into();
    let mtu = number("mtu").map_or(SMALLEST_MTU, usize::from);
    Some((device.to_string(), offset, mtu))
}

fn no_device() -> Refused {
    Refused::NotAuthorized("no device named".into())
}

#[interface(name = "org.bluez.GattCharacteristic1")]
impl Characteristic {
    #[zbus(property, name = "UUID")]
    fn uuid(&self) -> &str {
        self.uuid
    }

    #[zbus(property)]
    fn service(&self) -> ObjectPath<'_> {
        ObjectPath::from_static_str_unchecked(SERVICE)
    }

    #[zbus(property)]
    fn flags(&self) -> Vec<&str> {
        self.flags.to_vec()
    }

    async fn read_value(&self, given: HashMap<String, OwnedValue>) -> Result<Vec<u8>, Refused> {
        let (device, offset, _) = options(&given).ok_or_else(no_device)?;
        ask(&self.events, |say| Event::Uses(device, say)).await?;
        let rest = self.value.get(offset..);
        let rest = rest.ok_or_else(|| Refused::InvalidOffset("past the end".into()))?;
        Ok(rest.to_vec())
    }

    async fn write_value(&self, piece: Vec<u8>, given: HashMap<String, OwnedValue>) -> Result<(), Refused> {
        let (device, offset, mtu) = options(&given).ok_or_else(no_device)?;
        if offset != 0 {
            return Err(Refused::InvalidOffset("a piece is one write".into()));
        }
        ask(&self.events, |say| Event::Write {
            device,
            piece,
            mtu,
            say,
        })
        .await
    }

    /// BlueZ keeps which phone listens, and sends it what [`Bluez::notify`] gives.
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
    fn kind(&self) -> &str {
        "peripheral"
    }

    #[zbus(property, name = "ServiceUUIDs")]
    fn service_uuids(&self) -> Vec<&str> {
        vec![SERVICE_UUID]
    }

    /// Longer than the advertisement has room for: BlueZ puts it into the scan response.
    #[zbus(property)]
    fn local_name(&self) -> &str {
        &self.name
    }

    #[zbus(property)]
    fn min_interval(&self) -> u32 {
        EVERY_MS.0
    }

    #[zbus(property)]
    fn max_interval(&self) -> u32 {
        EVERY_MS.1
    }
}

/// The pairing agent: it shows six digits, and refuses every other way to pair.
struct Pairing {
    events: Events,
}

fn only_a_passkey() -> Refused {
    Refused::Rejected("the FIBER pairs with a passkey only".into())
}

#[interface(name = "org.bluez.Agent1")]
impl Pairing {
    fn release(&self) {}

    async fn display_passkey(
        &self,
        device: OwnedObjectPath,
        passkey: u32,
        _entered: u16,
    ) -> Result<(), Refused> {
        ask(&self.events, |say| {
            Event::Passkey(device.to_string(), passkey, say)
        })
        .await
    }

    fn cancel(&self) {
        let _ = self.events.send(Event::PairingOver);
    }

    fn request_pin_code(&self, _device: OwnedObjectPath) -> Result<String, Refused> {
        Err(only_a_passkey())
    }

    fn display_pin_code(&self, _device: OwnedObjectPath, _pin: String) -> Result<(), Refused> {
        Err(only_a_passkey())
    }

    fn request_passkey(&self, _device: OwnedObjectPath) -> Result<u32, Refused> {
        Err(only_a_passkey())
    }

    fn request_confirmation(&self, _device: OwnedObjectPath, _passkey: u32) -> Result<(), Refused> {
        Err(only_a_passkey())
    }

    fn request_authorization(&self, _device: OwnedObjectPath) -> Result<(), Refused> {
        Err(only_a_passkey())
    }

    fn authorize_service(&self, _device: OwnedObjectPath, _uuid: String) -> Result<(), Refused> {
        Err(only_a_passkey())
    }
}

/// BlueZ's or D-Bus's own error, for a person in front of the display.
fn words(error: zbus::Error) -> String {
    match &error {
        zbus::Error::MethodError(name, _, _) if name.as_str() == "org.bluez.Error.Blocked" => {
            "Bluetooth is blocked (rfkill)".into()
        }
        zbus::Error::MethodError(name, _, _)
            if name.as_str() == "org.freedesktop.DBus.Error.ServiceUnknown" =>
        {
            "BlueZ does not run".into()
        }
        _ => error.to_string(),
    }
}

/// The FIBER's Bluetooth adapter, switched on for as long as it is needed.
struct Radio {
    conn: Connection,
    adapter: AdapterProxy<'static>,
    was_powered: bool,
}

impl Radio {
    async fn on(conn: &Connection) -> Result<Radio, String> {
        let objects = objects(conn).await.map_err(words)?;
        // `hci0` before a Bluetooth stick.
        let path = objects
            .iter()
            .filter(|(_, interfaces)| {
                interfaces
                    .keys()
                    .any(|name| name.as_str() == "org.bluez.Adapter1")
            })
            .map(|(path, _)| path.clone())
            .min_by(|a, b| a.as_str().cmp(b.as_str()))
            .ok_or("no Bluetooth found")?;
        let on = async {
            let adapter = AdapterProxy::builder(conn).path(path)?.build().await?;
            let was_powered = adapter.powered().await?;
            if !was_powered {
                adapter.set_powered(true).await?;
            }
            zbus::Result::Ok(Radio {
                conn: conn.clone(),
                adapter,
                was_powered,
            })
        };
        on.await.map_err(words)
    }

    /// Off again, unless it was on before.
    async fn off(&self) -> zbus::Result<()> {
        if self.was_powered {
            return Ok(());
        }
        self.adapter.set_powered(false).await
    }

    /// Removes the device with this address, its bond with it; whether there was one.
    async fn remove(&self, address: &str) -> zbus::Result<bool> {
        let objects = objects(&self.conn).await?;
        let found = objects.iter().find(|(_, interfaces)| {
            interfaces.iter().any(|(name, properties)| {
                name.as_str() == DEVICE
                    && properties
                        .get("Address")
                        .and_then(|a| a.downcast_ref::<&str>().ok())
                        .is_some_and(|a| a == address)
            })
        });
        match found {
            Some((path, _)) => self.adapter.remove_device(path).await.map(|()| true),
            None => Ok(false),
        }
    }
}

async fn objects(conn: &Connection) -> zbus::Result<Objects> {
    let manager = ObjectManagerProxy::builder(conn)
        .destination(BLUEZ)?
        .path("/")?
        .build()
        .await?;
    Ok(manager.get_managed_objects().await?)
}

/// Removes the bond with this address outside the window.
pub async fn forget(conn: &Connection, address: &str) -> Result<(), String> {
    let radio = Radio::on(conn).await?;
    let removed = radio.remove(address).await;
    let off = radio.off().await;
    removed.and(off).map_err(words)
}

/// Everything BlueZ has of ours while the window is open.
pub struct Bluez {
    radio: Radio,
    was_pairable: bool,
    signals: MessageStream,
    advertised: bool,
}

impl Bluez {
    /// Puts the service there, for a FIBER with this `name` and this `info`, and advertises it.
    pub async fn open(conn: &Connection, name: &str, info: Vec<u8>, events: Events) -> Result<Bluez, String> {
        let radio = Radio::on(conn).await?;
        match Bluez::register(conn, &radio, name, info, events).await {
            Ok((signals, was_pairable)) => Ok(Bluez {
                radio,
                was_pairable,
                signals,
                advertised: true,
            }),
            Err(e) => {
                // What was registered goes with the connection.
                let _ = radio.off().await;
                Err(words(e))
            }
        }
    }

    async fn register(
        conn: &Connection,
        radio: &Radio,
        name: &str,
        info: Vec<u8>,
        events: Events,
    ) -> zbus::Result<(MessageStream, bool)> {
        let characteristic = |uuid, flags, value| Characteristic {
            uuid,
            flags,
            value,
            events: events.clone(),
        };
        let server = conn.object_server();
        server.at(APP, ObjectManager).await?;
        server.at(SERVICE, Service).await?;
        server
            .at(INFO, characteristic(INFO_UUID, &["read"], info))
            .await?;
        // BlueZ refuses both on a link that was not paired with a passkey and LE Secure Connections.
        server
            .at(RX, characteristic(RX_UUID, &["secure-write"], Vec::new()))
            .await?;
        server
            .at(TX, characteristic(TX_UUID, &["secure-notify"], Vec::new()))
            .await?;
        let name = name.chars().take(LONGEST_NAME).collect();
        server.at(ADVERTISEMENT, Advertisement { name }).await?;
        let pairing = Pairing {
            events: events.clone(),
        };
        server.at(AGENT, pairing).await?;

        // Told apart from what another program on the FIBER could send: the bus knows who BlueZ is.
        let rule = MatchRule::builder().msg_type(message::Type::Signal);
        let rule = if conn.is_bus() {
            let owner = zbus::fdo::DBusProxy::new(conn)
                .await?
                .get_name_owner(BLUEZ.try_into()?)
                .await?;
            rule.sender(owner.into_inner())?
        } else {
            rule
        };
        let signals = MessageStream::for_match_rule(rule.build(), conn, None).await?;

        let agent = ObjectPath::from_static_str(AGENT)?;
        let manager = AgentManagerProxy::new(conn).await?;
        manager.register_agent(&agent, "DisplayOnly").await?;
        manager.request_default_agent(&agent).await?;
        let was_pairable = radio.adapter.pairable().await?;
        if !was_pairable {
            radio.adapter.set_pairable(true).await?;
        }
        let path = radio.adapter.inner().path();
        GattManagerProxy::builder(conn)
            .path(path)?
            .build()
            .await?
            .register_application(&ObjectPath::from_static_str(APP)?, HashMap::new())
            .await?;
        AdvertisingManagerProxy::builder(conn)
            .path(path)?
            .build()
            .await?
            .register_advertisement(&ObjectPath::from_static_str(ADVERTISEMENT)?, HashMap::new())
            .await?;
        Ok((signals, was_pairable))
    }

    /// The next thing a device did that BlueZ tells with a signal; none when BlueZ is gone.
    pub async fn signal(&mut self) -> Option<Event> {
        loop {
            let message = self.signals.next().await?.ok()?;
            if let Some(event) = device_event(&message) {
                return Some(event);
            }
        }
    }

    /// Advertises, or stops.
    pub async fn advertise(&mut self, on: bool) -> zbus::Result<()> {
        if self.advertised == on {
            return Ok(());
        }
        self.advertised = on;
        let manager = AdvertisingManagerProxy::builder(&self.radio.conn)
            .path(self.radio.adapter.inner().path())?
            .build()
            .await?;
        let advertisement = ObjectPath::from_static_str(ADVERTISEMENT)?;
        if on {
            manager
                .register_advertisement(&advertisement, HashMap::new())
                .await
        } else {
            manager.unregister_advertisement(&advertisement).await
        }
    }

    /// Sends a piece on `rpc_tx`: BlueZ makes a notification of each change of the value.
    pub async fn notify(&self, piece: &[u8]) -> zbus::Result<()> {
        let changed = HashMap::from([("Value", Value::from(piece))]);
        let gone: [&str; 0] = [];
        self.radio
            .conn
            .emit_signal(
                None::<&str>,
                TX,
                PROPERTIES,
                "PropertiesChanged",
                &(CHARACTERISTIC, changed, gone.as_slice()),
            )
            .await
    }

    async fn device(&self, device: &str) -> zbus::Result<DeviceProxy<'static>> {
        DeviceProxy::builder(&self.radio.conn)
            .path(device.to_owned())?
            .build()
            .await
    }

    /// Whether the device has paired, now or another day.
    pub async fn is_paired(&self, device: &str) -> zbus::Result<bool> {
        self.device(device).await?.paired().await
    }

    pub async fn is_connected(&self, device: &str) -> zbus::Result<bool> {
        self.device(device).await?.connected().await
    }

    pub async fn address(&self, device: &str) -> zbus::Result<String> {
        self.device(device).await?.address().await
    }

    pub async fn disconnect(&self, device: &str) -> zbus::Result<()> {
        self.device(device).await?.disconnect().await
    }

    /// Removes the device with this address, its bond with it.
    pub async fn remove(&self, address: &str) -> zbus::Result<bool> {
        self.radio.remove(address).await
    }

    /// Takes everything away again, the link of the `phone` too.
    pub async fn close(mut self, phone: Option<&str>) {
        let _ = self.advertise(false).await;
        if let Some(phone) = phone {
            let _ = self.disconnect(phone).await;
        }
        let gone = async {
            let conn = &self.radio.conn;
            GattManagerProxy::builder(conn)
                .path(self.radio.adapter.inner().path())?
                .build()
                .await?
                .unregister_application(&ObjectPath::from_static_str(APP)?)
                .await?;
            AgentManagerProxy::new(conn)
                .await?
                .unregister_agent(&ObjectPath::from_static_str(AGENT)?)
                .await?;
            if !self.was_pairable {
                self.radio.adapter.set_pairable(false).await?;
            }
            zbus::Result::Ok(())
        };
        if let Err(e) = gone.await {
            eprintln!("the phone: Bluetooth: {e}");
        }
        if let Err(e) = self.radio.off().await {
            eprintln!("the phone: Bluetooth stays on: {e}");
        }
    }
}

/// What a signal of BlueZ's says of a device.
fn device_event(message: &message::Message) -> Option<Event> {
    let header = message.header();
    match header.member()?.as_str() {
        "PropertiesChanged" => {
            let body = message.body();
            let (interface, changed, _): (&str, HashMap<&str, Value>, Vec<&str>) = body.deserialize().ok()?;
            if interface != DEVICE {
                return None;
            }
            let device = header.path()?.to_string();
            match (changed.get("Connected"), changed.get("Paired")) {
                (Some(Value::Bool(false)), _) => Some(Event::Left(device)),
                (_, Some(Value::Bool(true))) => Some(Event::Paired(device)),
                _ => None,
            }
        }
        "InterfacesRemoved" => {
            let body = message.body();
            let (device, interfaces): (ObjectPath, Vec<&str>) = body.deserialize().ok()?;
            interfaces
                .contains(&DEVICE)
                .then(|| Event::Left(device.to_string()))
        }
        _ => None,
    }
}
