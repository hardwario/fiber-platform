# The Bluetooth profile

How HARDWARIO Manager on a phone talks to a FIBER over Bluetooth Low Energy: to see which FIBER
it is, how far its setup is, and to put it on Wi-Fi. Nothing else goes over Bluetooth; everything
else is MQTT ([`mqtt-api.md`](mqtt-api.md)).

**Status: a draft (T28), reviewed by the people who make HARDWARIO Manager** (GitHub issue 4,
2026-12-09). Their three findings and three proposals are in this page: two findings and one
proposal as they made them, the rest as the maintainer decided (D34, D35, D36, 2026-12-16).
Both sides agreed (D3, 2026-12-16), and the FIBER's side is built (T29, "On the FIBER" below).
Not tried with a phone, nor on a FIBER.

## What it is for

A FIBER that has no network yet: written by FIBER Setup without Wi-Fi, or moved to another
place. Someone presses a button on the FIBER, opens HARDWARIO Manager, reads the code on the
FIBER's display into the phone, and picks a Wi-Fi network. From then on the FIBER is on the
network, and everything else is MQTT and SSH.

## The service

One primary service, with three characteristics. The UUIDs are the FIBER's own:

| | UUID | Properties | Needs pairing |
|---|---|---|---|
| The service | `ea5e3690-d1ce-481c-91c3-6bb8d435935a` | | |
| `info` | `ea5e3691-d1ce-481c-91c3-6bb8d435935a` | read | no |
| `rpc_rx` | `ea5e3692-d1ce-481c-91c3-6bb8d435935a` | write | yes |
| `rpc_tx` | `ea5e3693-d1ce-481c-91c3-6bb8d435935a` | notify | yes |

**`info`** is a UTF-8 JSON object that says which FIBER it is, without pairing, so the app can
show it in its list:

```json
{"schema":1,"name":"fiber-abcdef12","hardware":"FIBER-R2 2.1","version":"0.2.0"}
```

`schema` is the version of this profile, now **1**, under the same rule as MQTT's: it changes
with any change an app would notice. An app written for another number says so and stops.

**`rpc_rx` and `rpc_tx`** carry requests and their answers, the same JSON as on MQTT's `cmd`
and `rsp/{id}`:

```json
{"id":"a1","op":"wifi.scan"}
```
```json
{"id":"a1","ok":true,"data":{"networks":[{"ssid":"Office","signal":-52,"security":"wpa2"}]}}
```
```json
{"id":"a2","ok":false,"code":"wrong_password","error":"wrong password"}
```

An error carries a **`code`**, which the app matches and which never changes for the same
failure, beside the **`error`**, which is for a person (D36, as on MQTT). An app that meets a
`code` it does not know treats it as `failed`.

## Messages in pieces

A request or an answer can be longer than one write or notification (an ATT MTU of 23 bytes
leaves 20). Each message is UTF-8 JSON, at most 4 KB, sent in pieces:

- **Each piece** starts with one byte: bit 7 set on the last piece of a message, bit 6 set on
  the first, bits 0 to 5 the number of the piece from 0, counting on from 63 to 0 (a message of
  4 KB at the smallest MTU takes 216 pieces of 19 bytes).
- **The rest of the piece** is the next part of the message: at most the MTU less 3, less this
  byte. A message that fits in one piece has bits 7 and 6 both set.
- **A first piece** starts a new message; whatever came before and did not end is dropped. So is
  a message longer than 4 KB, and one with a piece missing (its number is not the next).

Both sides cut and join the same way. The FIBER answers on `rpc_tx` only when the app has
turned on its notifications.

## The requests

Only these five. Each gets one answer; the times are the longest the app waits.

| `op` | `params` | `data` | Answer within |
|---|---|---|---|
| `device.info` | | `{"name","hardware","serial","version"}` | 1 s |
| `setup.state` | | `{"state","step","steps","component"}`: `state` as `fiber platform status` has it (`running`, `done`, `partly`, `failed`, or `none` before the first apply) | 1 s |
| `wifi.scan` | | `{"networks":[{"ssid","signal","security"}]}`: the strongest first, `signal` in dBm, `security` one of `open`, `wpa2`, `wpa3`. One entry per network: a network with several access points (2.4 and 5 GHz, or a few in a building) has the `signal` of its strongest and the strongest `security` among them. Hidden networks (no SSID) are left out | 15 s |
| `wifi.connect` | `{"ssid","password"}` | `{"address"}`, the IPv4 address it got | 45 s |
| `net.status` | | `{"ethernet":{"up","address"},"wifi":{"ssid","signal","address"}}`, `null` for what is not there | 1 s |

Errors of their own, by `code`: `wifi.connect` answers `wrong_password`, `no_such_network` or
`no_address` (it joined, and no DHCP server answered). Any request can answer `unknown_op`,
`invalid_argument` and `failed`, as on MQTT ([`mqtt-api.md`](mqtt-api.md), "Requests"). The
password is not kept anywhere but in NetworkManager's own connection, readable by root alone.

## Who may talk

- **Nothing without a press on the FIBER.** The FIBER advertises, and takes a connection, only
  after *Set up from phone* in its menu (T21). The display says so, and shows the time left.
- **How long** (D35): 5 minutes from the press until a phone has paired (connecting and reading
  `info` do not count). Once paired, 5 minutes without a request on `rpc_rx`; a request counts
  until its answer is sent, and the display's count starts at 5:00 again with each one. At most
  30 minutes from the press, however busy the phone, so that one phone cannot hold the FIBER.
- **Pairing with a passkey:** LE Secure Connections, the FIBER shows the six digits on its display
  and the phone types them in. A link that is not paired that way, or is only encrypted, cannot
  write `rpc_rx` or subscribe to `rpc_tx`; `info` stays readable.
- **One phone at a time.** A second connection is refused while one is open.
- **Connecting asks nothing.** BlueZ's own GATT client is off for a phone that connects
  (`[GATT] Client = false` in `bluetoothd`'s settings): otherwise `bluetoothd` reads the phone's
  services, an iPhone answers some of those reads with *Insufficient Authentication*, BlueZ asks
  for security, and the iPhone asks for the passkey the moment it connects, before the app has
  read `info` or the user has picked a FIBER (seen by the app's developers on another FIBER
  service). The FIBER never needs the phone's services.
- **The advertisement** carries the service's UUID, and the **scan response** the FIBER's complete
  name (`fiber-abcdef12`). They do not fit in one: an advertisement holds 31 bytes, the flags take
  3 and the UUID 18, which leaves 10, and the name needs 16. The app scans actively, so it gets
  both without connecting. With BlueZ's `LEAdvertisement1`: `ServiceUUIDs` and `LocalName`,
  nothing else (BlueZ 5.82 puts `LocalName` into the scan response).
- **When the time is up,** or when a press on the FIBER closes it, advertising stops, the FIBER
  is no longer pairable, and an open link is dropped.
- **The bond of the last phone is kept** (D34), one at most: the same phone comes back without
  the passkey, but still only after a press. The next phone that pairs replaces it, and *Forget
  the phone* in the menu removes it. An iPhone whose bond was replaced so, or whose FIBER was
  written again by FIBER Setup, needs *Settings, Bluetooth, Forget This Device* before it pairs
  again: iOS gives an app no way to remove a bond.

## On the FIBER

The agent does it all, as the user `fiber-agent` ([`architecture.md`](architecture.md), "The
agent"), in `agent/src/agent/phone/`: a task of its own beside the agent's loop, which it tells
what the display shows. Over the system bus with `zbus`, nothing else:

- **BlueZ** gets the service as a GATT application, the advertisement (registered only while the
  window is open), and a pairing agent with the capability `DisplayOnly`, whose `DisplayPasskey`
  puts the six digits on the display and which refuses every other way to pair. The
  characteristics' flags are BlueZ's: `read` for `info`, `secure-write` for `rpc_rx`,
  `secure-notify` for `rpc_tx`, so BlueZ itself refuses a link that has not paired with LE Secure
  Connections. The adapter is pairable only while the window is open. A connection while another
  phone is connected, or outside the window, is dropped.
- **BlueZ's settings** are the FIBER's own (`/etc/fiber/bluetooth.conf`, read by `bluetoothd`
  through a drop-in): `[GATT] Client = false` and `ControllerMode = le`
  ([`provisioning.md`](provisioning.md), "The agent").
- **NetworkManager** scans, joins and reports, by the polkit rule the `agent` role writes. A
  connection to a network replaces any saved one of the same SSID, so that a new password counts,
  and is deleted again when it fails. The reason NetworkManager gives for a failure becomes the
  `code`: no secrets or a failed handshake `wrong_password`, no DHCP lease `no_address`, an SSID
  not found `no_such_network`. `signal` is NetworkManager's strength in percent turned back into
  dBm, so it is only as fine as the percent.
- **Without Bluetooth** (no adapter, BlueZ not running) the rest of the agent goes on, and *Set up
  from the phone* says why on the display for 10 s.

## If phones pair badly

Bluetooth pairing with a passkey works differently on different phones. Should the bench show it
unreliable, the plan is to keep the same six digits and the same flow on the screen, and do a key
exchange of our own above an unpaired link: a password-authenticated one, with the six digits as
the password, and the requests encrypted with the key it gives. That is a change of `schema`,
and is not designed here.

## Not decided here

- Whether *Set up from phone* is also offered without a press when a FIBER has no network at
  all after its first start.
- What the app shows when `setup.state` is `partly` or `failed`.
