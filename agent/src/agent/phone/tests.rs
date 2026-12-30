//! The whole window against BlueZ and NetworkManager made up at the other end of a socket pair, with
//! the test as the phone.

use std::collections::HashMap;
use std::sync::Mutex as StdMutex;

use futures_util::StreamExt;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value as Variant};
use zbus::{Guid, MatchRule, MessageStream, connection, interface, message};

use super::*;
use crate::testdir::TestDir;

const HCI: &str = "/org/bluez/hci0";
const PHONE: &str = "/org/bluez/hci0/dev_PHONE";
const OTHER: &str = "/org/bluez/hci0/dev_OTHER";
const OLD: &str = "/org/bluez/hci0/dev_OLD";
const GONE: &str = "/org/bluez/hci0/dev_GONE";
const PAIRING: &str = "/com/hardwario/fiber/pairing";
const NM: &str = "/org/freedesktop/NetworkManager";
const WLAN: &str = "/org/freedesktop/NetworkManager/Devices/2";
const NEW: &str = "/org/freedesktop/NetworkManager/Settings/9";

type Settings = HashMap<String, HashMap<String, OwnedValue>>;

/// What the two made-up services keep, and what was asked of them, in order.
#[derive(Default)]
struct World {
    log: Vec<String>,
    powered: bool,
    /// The settings `wifi.connect` gave, and whether the new network gave an address.
    added: Option<Settings>,
    address: bool,
    /// Made-up services stay as long as the world.
    conns: Vec<Connection>,
}

#[derive(Clone, Default)]
struct Bench(Arc<StdMutex<World>>);

impl Bench {
    fn say(&self, what: impl Into<String>) {
        self.0.lock().unwrap().log.push(what.into());
    }

    /// What was asked since the last time.
    fn log(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap().log)
    }

    /// The services on the first connection: the window's.
    fn conn(&self) -> Connection {
        self.0.lock().unwrap().conns[0].clone()
    }
}

impl Dial for Bench {
    async fn dial(&self) -> zbus::Result<Connection> {
        let (ours, theirs) = tokio::net::UnixStream::pair()?;
        let device = |address: &str, paired| Device {
            bench: self.clone(),
            address: address.into(),
            paired,
            connected: !address.starts_with("44"),
        };
        let point = |ssid: &str, strength, flags, wpa, rsn| Point {
            ssid: ssid.as_bytes().to_vec(),
            strength,
            flags,
            wpa,
            rsn,
        };
        let points = [
            point("Office", 60, 1, 0, 0x188),
            point("Office", 72, 1, 0, 0x588),
            point("Guests", 80, 0, 0, 0),
            point("", 90, 1, 0, 0x188),
            point("Company", 90, 1, 0, 0x288),
            point("Old", 90, 1, 0, 0),
        ];
        let mut services = connection::Builder::unix_stream(theirs)
            .server(Guid::generate())?
            .p2p()
            .serve_at("/", zbus::fdo::ObjectManager)?
            .serve_at("/org/bluez", Agents(self.clone()))?
            .serve_at(HCI, Adapter(self.clone()))?
            .serve_at(HCI, Gatt(self.clone()))?
            .serve_at(HCI, Advertising(self.clone()))?
            .serve_at(PHONE, device("11:11:11:11:11:11", false))?
            .serve_at(OTHER, device("22:22:22:22:22:22", false))?
            .serve_at(OLD, device("33:33:33:33:33:33", true))?
            .serve_at(GONE, device("44:44:44:44:44:44", false))?
            .serve_at(NM, Manager(self.clone()))?
            .serve_at(format!("{NM}/Settings"), AllSettings)?
            .serve_at(format!("{NM}/Settings/1"), Profile(self.clone(), "Office"))?
            .serve_at(format!("{NM}/Settings/2"), Profile(self.clone(), "Home"))?
            .serve_at(NEW, Profile(self.clone(), "Office"))?
            .serve_at(format!("{NM}/Devices/1"), NmDevice(self.clone(), 1))?
            .serve_at(format!("{NM}/Devices/1"), Wired)?
            .serve_at(WLAN, NmDevice(self.clone(), 2))?
            .serve_at(WLAN, Wireless(self.clone(), points.len()))?
            .serve_at(format!("{NM}/IP4Config/1"), Address("10.0.0.5"))?
            .serve_at(format!("{NM}/IP4Config/2"), Address("192.168.1.77"))?;
        for (n, point) in points.into_iter().enumerate() {
            services = services.serve_at(format!("{NM}/AccessPoint/{n}"), point)?;
        }
        let ours = connection::Builder::unix_stream(ours).p2p();
        let (services, ours) = tokio::try_join!(services.build(), ours.build())?;
        self.0.lock().unwrap().conns.push(services);
        Ok(ours)
    }
}

struct Agents(Bench);

#[interface(name = "org.bluez.AgentManager1")]
impl Agents {
    fn register_agent(&self, agent: OwnedObjectPath, capability: String) {
        self.0.say(format!("agent {agent} {capability}"));
    }

    fn request_default_agent(&self, _agent: OwnedObjectPath) {
        self.0.say("agent default");
    }

    fn unregister_agent(&self, _agent: OwnedObjectPath) {
        self.0.say("agent gone");
    }
}

struct Adapter(Bench);

#[interface(name = "org.bluez.Adapter1")]
impl Adapter {
    fn remove_device(&self, device: OwnedObjectPath) {
        self.0.say(format!("removed {device}"));
    }

    #[zbus(property)]
    fn powered(&self) -> bool {
        self.0.0.lock().unwrap().powered
    }

    #[zbus(property)]
    fn set_powered(&self, on: bool) {
        self.0.0.lock().unwrap().powered = on;
        self.0.say(format!("powered {on}"));
    }

    #[zbus(property)]
    fn pairable(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn set_pairable(&self, on: bool) {
        self.0.say(format!("pairable {on}"));
    }
}

struct Gatt(Bench);

#[interface(name = "org.bluez.GattManager1")]
impl Gatt {
    /// Reads the service as BlueZ does, and says what is in it.
    async fn register_application(
        &self,
        application: OwnedObjectPath,
        _options: HashMap<String, OwnedValue>,
        #[zbus(connection)] conn: &Connection,
    ) {
        let objects: HashMap<OwnedObjectPath, HashMap<String, HashMap<String, OwnedValue>>> = call(
            conn,
            application.as_str(),
            "org.freedesktop.DBus.ObjectManager",
            "GetManagedObjects",
            &(),
        )
        .await
        .unwrap();
        let mut found: Vec<String> = objects
            .iter()
            .flat_map(|(path, interfaces)| interfaces.iter().map(move |one| (path, one)))
            .filter(|(_, (name, _))| name.starts_with("org.bluez."))
            .map(|(path, (_, properties))| {
                let last = path.as_str().rsplit('/').next().unwrap();
                let uuid = String::try_from(properties["UUID"].try_clone().unwrap()).unwrap();
                let flags = properties.get("Flags").map(|flags| {
                    Vec::<String>::try_from(flags.try_clone().unwrap())
                        .unwrap()
                        .join(",")
                });
                format!("{last} {} {}", &uuid[..8], flags.unwrap_or_default())
            })
            .collect();
        found.sort();
        self.0.say(format!("service [{}]", found.join("; ")));
    }

    fn unregister_application(&self, _application: OwnedObjectPath) {
        self.0.say("service gone");
    }
}

struct Advertising(Bench);

#[interface(name = "org.bluez.LEAdvertisingManager1")]
impl Advertising {
    async fn register_advertisement(
        &self,
        advertisement: OwnedObjectPath,
        _options: HashMap<String, OwnedValue>,
        #[zbus(connection)] conn: &Connection,
    ) {
        let all: HashMap<String, OwnedValue> = call(
            conn,
            advertisement.as_str(),
            "org.freedesktop.DBus.Properties",
            "GetAll",
            &("org.bluez.LEAdvertisement1",),
        )
        .await
        .unwrap();
        let mut names: Vec<_> = all.keys().cloned().collect();
        names.sort();
        let name = String::try_from(all["LocalName"].try_clone().unwrap()).unwrap();
        self.0.say(format!("advertised {name} {}", names.join(",")));
    }

    fn unregister_advertisement(&self, _advertisement: OwnedObjectPath) {
        self.0.say("advertisement gone");
    }
}

struct Device {
    bench: Bench,
    address: String,
    paired: bool,
    connected: bool,
}

#[interface(name = "org.bluez.Device1")]
impl Device {
    fn disconnect(&self) {
        self.bench.say(format!("dropped {}", self.address));
    }

    #[zbus(property)]
    fn address(&self) -> &str {
        &self.address
    }

    #[zbus(property)]
    fn paired(&self) -> bool {
        self.paired
    }

    #[zbus(property)]
    fn connected(&self) -> bool {
        self.connected
    }
}

struct Manager(Bench);

#[interface(name = "org.freedesktop.NetworkManager")]
impl Manager {
    fn get_devices(&self) -> Vec<OwnedObjectPath> {
        [1, 2].map(|n| path(&format!("{NM}/Devices/{n}"))).into()
    }

    /// Joins by the password, and tells it as NetworkManager does.
    async fn add_and_activate_connection2(
        &self,
        settings: Settings,
        _device: OwnedObjectPath,
        _object: OwnedObjectPath,
        options: HashMap<String, OwnedValue>,
        #[zbus(connection)] conn: &Connection,
    ) -> (OwnedObjectPath, OwnedObjectPath, HashMap<String, OwnedValue>) {
        let persist = options["persist"].downcast_ref::<&str>().unwrap().to_owned();
        self.0.say(format!("joining, {persist}"));
        let password = settings
            .get("802-11-wireless-security")
            .map(|s| s["psk"].downcast_ref::<&str>().unwrap().to_owned());
        let states: &[(u32, u32)] = match password.as_deref() {
            Some("right password") => &[(40, 0), (50, 0), (60, 0), (50, 0), (70, 0), (80, 0), (100, 0)],
            Some("no dhcp here") => &[(40, 0), (50, 0), (70, 0), (120, 5)],
            Some("far away now") => &[(40, 0), (120, 53)],
            Some(_) => &[(40, 0), (50, 0), (60, 8), (120, 7)],
            None => &[(40, 0), (50, 0), (120, 11)],
        };
        self.0.0.lock().unwrap().added = Some(settings);
        let (conn, bench) = (conn.clone(), self.0.clone());
        // One about the network it leaves, before the answer.
        state(&conn, (120, 100, 7)).await;
        tokio::spawn(async move {
            for (new, reason) in states {
                tokio::time::sleep(Duration::from_millis(20)).await;
                state(&conn, (*new, 0, *reason)).await;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
            bench.0.lock().unwrap().address = states.last().unwrap().0 == 100;
        });
        (
            path(NEW),
            path(&format!("{NM}/ActiveConnection/9")),
            HashMap::new(),
        )
    }

    #[zbus(property)]
    fn wireless_enabled(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn set_wireless_enabled(&self, _on: bool) {}
}

async fn state(conn: &Connection, body: (u32, u32, u32)) {
    let interface = "org.freedesktop.NetworkManager.Device";
    conn.emit_signal(None::<&str>, WLAN, interface, "StateChanged", &body)
        .await
        .unwrap();
}

struct AllSettings;

#[interface(name = "org.freedesktop.NetworkManager.Settings")]
impl AllSettings {
    fn list_connections(&self) -> Vec<OwnedObjectPath> {
        [1, 2, 9].map(|n| path(&format!("{NM}/Settings/{n}"))).into()
    }
}

struct Profile(Bench, &'static str);

#[interface(name = "org.freedesktop.NetworkManager.Settings.Connection")]
impl Profile {
    fn get_settings(&self) -> HashMap<String, HashMap<String, OwnedValue>> {
        let ssid = Variant::from(self.1.as_bytes()).try_into().unwrap();
        let wifi = HashMap::from([("ssid".to_owned(), ssid)]);
        HashMap::from([("802-11-wireless".to_owned(), wifi)])
    }

    fn update2(
        &self,
        settings: Settings,
        flags: u32,
        _args: HashMap<String, OwnedValue>,
        #[zbus(header)] header: message::Header<'_>,
    ) -> HashMap<String, OwnedValue> {
        assert!(settings.is_empty());
        self.0.say(format!("written {} {flags}", last(&header)));
        HashMap::new()
    }

    fn delete(&self, #[zbus(header)] header: message::Header<'_>) {
        self.0.say(format!("deleted {}", last(&header)));
    }
}

fn last(header: &message::Header<'_>) -> String {
    let path = header.path().unwrap().as_str();
    path.rsplit('/').next().unwrap().to_owned()
}

struct NmDevice(Bench, u32);

#[interface(name = "org.freedesktop.NetworkManager.Device")]
impl NmDevice {
    #[zbus(property)]
    fn device_type(&self) -> u32 {
        self.1
    }

    #[zbus(property)]
    fn state(&self) -> u32 {
        30
    }

    #[zbus(property)]
    fn ip4_config(&self) -> OwnedObjectPath {
        match self.1 {
            2 if !self.0.0.lock().unwrap().address => path("/"),
            n => path(&format!("{NM}/IP4Config/{n}")),
        }
    }
}

struct Wired;

#[interface(name = "org.freedesktop.NetworkManager.Device.Wired")]
impl Wired {
    #[zbus(property)]
    fn carrier(&self) -> bool {
        true
    }
}

struct Wireless(Bench, usize);

#[interface(name = "org.freedesktop.NetworkManager.Device.Wireless")]
impl Wireless {
    fn request_scan(&self, _options: HashMap<String, OwnedValue>) -> zbus::fdo::Result<()> {
        // As when it has just scanned.
        Err(zbus::fdo::Error::Failed("Scanning not allowed".into()))
    }

    fn get_all_access_points(&self) -> Vec<OwnedObjectPath> {
        let points = (0..self.1).map(|n| path(&format!("{NM}/AccessPoint/{n}")));
        // One that went meanwhile.
        points.chain([path(&format!("{NM}/AccessPoint/99"))]).collect()
    }

    #[zbus(property)]
    fn active_access_point(&self) -> OwnedObjectPath {
        if self.0.0.lock().unwrap().address {
            path(&format!("{NM}/AccessPoint/1"))
        } else {
            path("/")
        }
    }

    #[zbus(property)]
    fn last_scan(&self) -> i64 {
        5
    }
}

struct Point {
    ssid: Vec<u8>,
    strength: u8,
    flags: u32,
    wpa: u32,
    rsn: u32,
}

#[interface(name = "org.freedesktop.NetworkManager.AccessPoint")]
impl Point {
    #[zbus(property)]
    fn ssid(&self) -> Vec<u8> {
        self.ssid.clone()
    }

    #[zbus(property)]
    fn strength(&self) -> u8 {
        self.strength
    }

    #[zbus(property)]
    fn flags(&self) -> u32 {
        self.flags
    }

    #[zbus(property)]
    fn wpa_flags(&self) -> u32 {
        self.wpa
    }

    #[zbus(property)]
    fn rsn_flags(&self) -> u32 {
        self.rsn
    }
}

struct Address(&'static str);

#[interface(name = "org.freedesktop.NetworkManager.IP4Config")]
impl Address {
    #[zbus(property)]
    fn address_data(&self) -> Vec<HashMap<String, OwnedValue>> {
        let address = Variant::from(self.0).try_into().unwrap();
        vec![HashMap::from([
            ("address".to_owned(), address),
            ("prefix".to_owned(), OwnedValue::from(24u32)),
        ])]
    }
}

fn path(text: &str) -> OwnedObjectPath {
    text.try_into().unwrap()
}

/// A call from the made-up BlueZ to the agent.
async fn call<B, R>(conn: &Connection, path: &str, interface: &str, method: &str, body: &B) -> zbus::Result<R>
where
    B: serde::Serialize + zbus::zvariant::DynamicType,
    R: serde::de::DeserializeOwned + zbus::zvariant::Type,
{
    let reply = conn
        .call_method(None::<&str>, path, Some(interface), method, body)
        .await?;
    reply.body().deserialize()
}

/// The test's side of the link: what a phone does, as BlueZ hands it on.
struct App {
    conn: Connection,
    device: &'static str,
    notified: MessageStream,
    join: Join,
}

const MTU: u16 = 40;

impl App {
    async fn new(bench: &Bench, device: &'static str) -> App {
        let conn = bench.conn();
        let rule = MatchRule::builder()
            .msg_type(message::Type::Signal)
            .path("/com/hardwario/fiber/phone/service/tx")
            .unwrap()
            .build();
        let notified = MessageStream::for_match_rule(rule, &conn, Some(1000))
            .await
            .unwrap();
        App {
            conn,
            device,
            notified,
            join: Join::default(),
        }
    }

    fn options(&self, offset: u16) -> HashMap<&'static str, Variant<'static>> {
        HashMap::from([
            (
                "device",
                Variant::from(ObjectPath::from_static_str_unchecked(self.device)),
            ),
            ("offset", Variant::from(offset)),
            ("mtu", Variant::from(MTU)),
        ])
    }

    async fn info(&self, offset: u16) -> zbus::Result<Vec<u8>> {
        call(
            &self.conn,
            "/com/hardwario/fiber/phone/service/info",
            "org.bluez.GattCharacteristic1",
            "ReadValue",
            &(self.options(offset),),
        )
        .await
    }

    async fn write(&self, piece: &[u8]) -> zbus::Result<()> {
        call(
            &self.conn,
            "/com/hardwario/fiber/phone/service/rx",
            "org.bluez.GattCharacteristic1",
            "WriteValue",
            &(piece, self.options(0)),
        )
        .await
    }

    async fn passkey(&self, passkey: u32) -> zbus::Result<()> {
        let device = ObjectPath::from_static_str_unchecked(self.device);
        call(
            &self.conn,
            PAIRING,
            "org.bluez.Agent1",
            "DisplayPasskey",
            &(device, passkey, 0u16),
        )
        .await
    }

    /// BlueZ's signal that one of the device's properties changed.
    async fn changed(&self, property: &str, now: bool) {
        let gone: [&str; 0] = [];
        let changed = HashMap::from([(property, Variant::from(now))]);
        self.conn
            .emit_signal(
                None::<&str>,
                self.device,
                "org.freedesktop.DBus.Properties",
                "PropertiesChanged",
                &("org.bluez.Device1", changed, gone.as_slice()),
            )
            .await
            .unwrap();
    }

    async fn ask(&mut self, id: &str, op: &str, params: Value) -> Value {
        let request = json!({"id": id, "op": op, "params": params}).to_string();
        for piece in cut(request.as_bytes(), MTU.into()) {
            self.write(&piece).await.unwrap();
        }
        self.answer().await
    }

    async fn answer(&mut self) -> Value {
        let answer = async {
            loop {
                let message = self.notified.next().await.unwrap().unwrap();
                let body = message.body();
                let (_, changed, _): (&str, HashMap<&str, Variant>, Vec<&str>) = body.deserialize().unwrap();
                let piece = Vec::<u8>::try_from(changed["Value"].try_clone().unwrap()).unwrap();
                assert!(piece.len() <= usize::from(MTU) - 3);
                if let Some(message) = self.join.push(&piece) {
                    return serde_json::from_slice(&message).unwrap();
                }
            }
        };
        tokio::time::timeout(Duration::from_secs(10), answer)
            .await
            .unwrap()
    }
}

fn about(dir: &TestDir) -> About {
    About {
        identity: Identity {
            version: "1.4.0".into(),
            hardware: "FIBER-R2 2.1".into(),
            serial: "10000000abcdef12".into(),
            name: "fiber-abcdef12".into(),
        },
        status: dir.path().join("status.json"),
        results: dir.path().join("results.json"),
        kept: dir.path().join("agent/phone.json"),
    }
}

/// Waits until the front panel would show what `is` looks for.
async fn shows(phone: &mut Phone, is: impl FnMut(&Shown) -> bool) -> Shown {
    tokio::time::timeout(Duration::from_secs(5), phone.shown.wait_for(is))
        .await
        .unwrap()
        .unwrap()
        .clone()
}

/// Waits until this was asked of the made-up services, and gives all of it.
async fn until(bench: &Bench, what: &str) -> Vec<String> {
    let mut log = Vec::new();
    for _ in 0..500 {
        log.extend(bench.log());
        if log.iter().any(|one| one.starts_with(what)) {
            return log;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no {what:?} in {log:?}");
}

async fn opened(dir: &TestDir) -> (Bench, Phone) {
    let bench = Bench::default();
    let phone = spawn(bench.clone(), about(dir));
    phone.to.send(Command::Open).unwrap();
    until(&bench, "advertised").await;
    (bench, phone)
}

#[tokio::test]
async fn a_window_from_the_press_to_its_end() {
    let dir = TestDir::new("phone-window");
    let bench = Bench::default();
    let mut phone = spawn(bench.clone(), about(&dir));
    assert_eq!(*phone.shown.borrow(), Shown::Closed);
    phone.to.send(Command::Open).unwrap();
    assert_eq!(
        until(&bench, "advertised").await,
        [
            "powered true",
            "agent /com/hardwario/fiber/pairing DisplayOnly",
            "agent default",
            "service [info ea5e3691 read; rx ea5e3692 secure-write; service ea5e3690 ; tx ea5e3693 secure-notify]",
            "advertised fiber-abcdef12 LocalName,MaxInterval,MinInterval,ServiceUUIDs,Type",
        ]
    );
    let is_open = |shown: &Shown| matches!(shown, Shown::Window(w) if w.phone().is_none());
    shows(&mut phone, is_open).await;

    // One that has left before its read is looked at does not take the window with it.
    assert!(App::new(&bench, GONE).await.info(0).await.is_err());
    assert!(bench.log().is_empty(), "advertised on");

    // A phone reads `info`, in two reads as with a small MTU: the advertisement goes.
    let mut app = App::new(&bench, PHONE).await;
    let info = app.info(0).await.unwrap();
    assert_eq!(app.info(20).await.unwrap(), info[20..]);
    assert!(app.info(500).await.is_err());
    assert_eq!(
        serde_json::from_slice::<Value>(&info).unwrap(),
        json!({"schema": 1, "name": "fiber-abcdef12", "hardware": "FIBER-R2 2.1", "version": "1.4.0"})
    );
    assert_eq!(until(&bench, "advertisement").await, ["advertisement gone"]);
    // A second one is refused and dropped, whatever it tries.
    let other = App::new(&bench, OTHER).await;
    assert!(other.info(0).await.is_err());
    assert!(other.passkey(1).await.is_err());
    assert!(other.write(b"\xC0{}").await.is_err());
    assert_eq!(bench.log(), ["dropped 22:22:22:22:22:22"; 3]);

    // It pairs: the digits on the display, then the bond kept in place of the one before.
    Kept {
        address: "33:33:33:33:33:33".into(),
    }
    .save(&about(&dir).kept)
    .unwrap();
    app.passkey(12345).await.unwrap();
    shows(
        &mut phone,
        |s| matches!(s, Shown::Window(w) if w.passkey() == Some(12345)),
    )
    .await;
    app.changed("Paired", true).await;
    shows(
        &mut phone,
        |s| matches!(s, Shown::Window(w) if w.paired() && w.passkey().is_none()),
    )
    .await;
    assert_eq!(until(&bench, "removed").await, [format!("removed {OLD}")]);
    let answer = app.ask("a1", "device.info", Value::Null).await;
    assert_eq!(
        answer,
        json!({"id": "a1", "ok": true, "data": {"name": "fiber-abcdef12", "hardware": "FIBER-R2 2.1",
            "serial": "10000000abcdef12", "version": "1.4.0"}})
    );
    assert_eq!(
        Kept::load(&about(&dir).kept).unwrap().address,
        "11:11:11:11:11:11"
    );

    // It leaves: advertised again, and the other may come.
    app.changed("Connected", false).await;
    until(&bench, "advertised").await;
    other.info(0).await.unwrap();
    until(&bench, "advertisement").await;

    // Closed by hand: everything away, the link too, and Bluetooth off as it was.
    phone.to.send(Command::Close).unwrap();
    shows(&mut phone, |shown| *shown == Shown::Closed).await;
    assert_eq!(
        bench.log(),
        [
            "dropped 22:22:22:22:22:22",
            "service gone",
            "agent gone",
            "powered false"
        ]
    );
}

#[tokio::test]
async fn every_other_way_to_pair_is_refused() {
    let dir = TestDir::new("phone-pairing");
    let (bench, _phone) = opened(&dir).await;
    let conn = bench.conn();
    let device = ObjectPath::from_static_str(PHONE).unwrap();
    for (method, with_passkey) in [
        ("RequestPinCode", false),
        ("RequestPasskey", false),
        ("RequestAuthorization", false),
        ("RequestConfirmation", true),
    ] {
        let agent = "org.bluez.Agent1";
        let error = if with_passkey {
            call::<_, ()>(&conn, PAIRING, agent, method, &(&device, 1u32)).await
        } else {
            call::<_, ()>(&conn, PAIRING, agent, method, &(&device,)).await
        };
        match error {
            Err(zbus::Error::MethodError(name, _, _)) => {
                assert_eq!(name.as_str(), "org.bluez.Error.Rejected", "{method}")
            }
            other => panic!("{method}: {other:?}"),
        }
    }
}

#[tokio::test]
async fn a_phone_that_paired_another_day() {
    let dir = TestDir::new("phone-known");
    let (bench, mut phone) = opened(&dir).await;
    let app = App::new(&bench, OLD).await;
    app.info(0).await.unwrap();
    shows(&mut phone, |s| matches!(s, Shown::Window(w) if w.paired())).await;
}

#[tokio::test]
async fn the_requests() {
    let dir = TestDir::new("phone-requests");
    let (bench, _phone) = opened(&dir).await;
    let mut app = App::new(&bench, PHONE).await;

    // Office once, with its strongest signal and security; no hidden one, none that wants more than
    // a password; the strongest first.
    let answer = app.ask("a1", "wifi.scan", Value::Null).await;
    assert_eq!(
        answer["data"],
        json!({"networks": [
            {"ssid": "Guests", "signal": -40, "security": "open"},
            {"ssid": "Office", "signal": -48, "security": "wpa3"},
        ]})
    );
    let answer = app.ask("a1", "net.status", Value::Null).await;
    assert_eq!(
        answer["data"],
        json!({"ethernet": {"up": true, "address": "10.0.0.5"}, "wifi": null}),
        "the same id again is another request"
    );
    assert_eq!(app.ask("a2", "reboot", Value::Null).await["code"], "unknown_op");
    let answer = app.ask("a3", "wifi.connect", json!({"password": "x"})).await;
    assert_eq!(answer["code"], "invalid_argument");
    let answer = app.ask("a4", "wifi.connect", json!({"ssid": "Nowhere"})).await;
    assert_eq!(answer["code"], "no_such_network");
    let short = json!({"ssid": "Office", "password": "short"});
    assert_eq!(
        app.ask("a5", "wifi.connect", short).await["code"],
        "wrong_password"
    );
    bench.log();

    // What does not work leaves nothing behind.
    for (ssid, password, code) in [
        ("Office", "wrong password", "wrong_password"),
        ("Office", "no dhcp here", "no_address"),
        ("Office", "far away now", "no_such_network"),
        ("Guests", "", "failed"),
    ] {
        let params = json!({"ssid": ssid, "password": password});
        assert_eq!(
            app.ask("b", "wifi.connect", params).await["code"],
            code,
            "{password}"
        );
        assert_eq!(bench.log(), ["joining, volatile", "deleted 9"], "{password}");
    }

    // What works is written, in place of the one for the same network, and of no other.
    let params = json!({"ssid": "Office", "password": "right password"});
    let answer = app.ask("c", "wifi.connect", params).await;
    assert_eq!(
        answer,
        json!({"id": "c", "ok": true, "data": {"address": "192.168.1.77"}})
    );
    assert_eq!(bench.log(), ["joining, volatile", "written 9 1", "deleted 1"]);
    let added = bench.0.lock().unwrap().added.take().unwrap();
    let text = |setting: &str, name: &str| added[setting][name].downcast_ref::<&str>().unwrap().to_owned();
    assert_eq!(text("connection", "type"), "802-11-wireless");
    assert_eq!(text("802-11-wireless-security", "key-mgmt"), "wpa-psk");
    let answer = app.ask("d", "net.status", Value::Null).await;
    assert_eq!(
        answer["data"]["wifi"],
        json!({"ssid": "Office", "signal": -48, "address": "192.168.1.77"})
    );
}

#[tokio::test]
async fn where_the_setup_is() {
    let dir = TestDir::new("phone-setup");
    let about = about(&dir);
    let state = || setup_state(&about);
    assert_eq!(
        state(),
        json!({"state": "none", "step": 0, "steps": 0, "component": null})
    );
    // After a restart only the results are left.
    let results = |last: &str| {
        json!({"schema": 1, "components": {
            "base": {"wanted": "on", "result": "ok", "finished": "2026-12-30T10:00:00Z"},
            "agent": {"wanted": "on", "result": last, "finished": "2026-12-30T10:00:00Z"}}})
        .to_string()
    };
    std::fs::write(&about.results, results("ok")).unwrap();
    assert_eq!(
        state(),
        json!({"state": "done", "step": 2, "steps": 2, "component": null})
    );
    std::fs::write(&about.results, results("failed")).unwrap();
    assert_eq!(state()["state"], "partly");
    let status = json!({"schema": 1, "run": "x", "release": "1.4.0", "state": "running", "step": 5,
        "steps": 6, "component": "node-red", "restart_needed": false, "message": null, "results": []});
    std::fs::write(&about.status, status.to_string()).unwrap();
    assert_eq!(
        state(),
        json!({"state": "running", "step": 5, "steps": 6, "component": "node-red"})
    );
}

#[tokio::test]
async fn forgetting_the_phone() {
    let dir = TestDir::new("phone-forget");
    let bench = Bench::default();
    let mut phone = spawn(bench.clone(), about(&dir));
    phone.to.send(Command::Forget).unwrap();
    let note = shows(&mut phone, |s| matches!(s, Shown::Note(_))).await;
    assert_eq!(note, Shown::Note("No phone to forget.".into()));
    // A press sends the note away.
    phone.to.send(Command::Close).unwrap();
    shows(&mut phone, |shown| *shown == Shown::Closed).await;

    let kept = about(&dir).kept;
    let address = "33:33:33:33:33:33".to_owned();
    Kept { address }.save(&kept).unwrap();
    phone.to.send(Command::Forget).unwrap();
    let note = shows(&mut phone, |s| matches!(s, Shown::Note(_))).await;
    assert_eq!(note, Shown::Note("The phone is forgotten.".into()));
    assert_eq!(
        bench.log(),
        [
            "powered true".into(),
            format!("removed {OLD}"),
            "powered false".into()
        ]
    );
    assert!(!kept.exists());
}

/// Nobody at the other end: the page says so, and the next window can open.
#[tokio::test]
async fn no_bus() {
    #[derive(Clone)]
    struct Nobody;
    impl Dial for Nobody {
        async fn dial(&self) -> zbus::Result<Connection> {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound).into())
        }
    }
    let dir = TestDir::new("phone-no-bus");
    let mut phone = spawn(Nobody, about(&dir));
    phone.to.send(Command::Open).unwrap();
    let note = shows(&mut phone, |s| matches!(s, Shown::Note(_))).await;
    assert!(
        matches!(&note, Shown::Note(why) if why.starts_with("no D-Bus: ")),
        "{note:?}"
    );
}
