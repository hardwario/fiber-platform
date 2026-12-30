# The Bluetooth profile

How HARDWARIO Manager on a phone talks to a FIBER over Bluetooth Low Energy: to see which FIBER
it is, how far its setup is, and to put it on Wi-Fi. Nothing else goes over Bluetooth; everything
else is MQTT ([`mqtt-api.md`](mqtt-api.md)).

**Status: agreed with the people who make HARDWARIO Manager** (D3; GitHub issue 4, their review
2026-12-09, their yes 2026-12-16). Their three findings and three proposals are in this page: two
findings and one proposal as they made them, the rest as the maintainer decided (D34, D35, D36,
2026-12-16). The FIBER's side is being built (T29), and nothing of it was tried with a phone.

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
  byte, and at most 511 bytes whatever the MTU (512 is the longest value Bluetooth allows). A message
  that fits in one piece has bits 7 and 6 both set.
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
| `wifi.scan` | | `{"networks":[{"ssid","signal","security"}]}`: the strongest first, `signal` in dBm, `security` one of `open`, `wpa2`, `wpa3`. One entry per network: a network with several access points (2.4 and 5 GHz, or a few in a building) has the `signal` of its strongest and the strongest `security` among them. Left out: hidden networks (no SSID), those that take more than a password (802.1X), WEP ones, those whose name is not UTF-8, and the weakest when the answer would be longer than 4 KB | 15 s |
| `wifi.connect` | `{"ssid","password"}` | `{"address"}`, the IPv4 address it got | 45 s |
| `net.status` | | `{"ethernet":{"up","address"},"wifi":{"ssid","signal","address"}}`, `null` for what is not there: `wifi` while the FIBER is on no Wi-Fi network, an `address` it does not have. `up` is whether the cable has a link | 1 s |

After a restart of the FIBER `setup.state` tells how the last apply ended: `done` when every component came
up, else `partly`, with `step` and `steps` the number of components. `component` is there while one runs.

The app may ask again before an answer has come, 8 requests at most; one more is answered `failed`. The
same `id` used again is another request (on MQTT it is dropped).

Errors of their own, by `code`: `wifi.connect` answers `wrong_password`, `no_such_network` or
`no_address` (it joined, and no DHCP server answered). Any request can answer `unknown_op`,
`invalid_argument` and `failed`, as on MQTT ([`mqtt-api.md`](mqtt-api.md), "Requests"). The
password is not kept anywhere but in NetworkManager's own connection, readable by root alone.

## Who may talk

- **Nothing without a press on the FIBER.** The FIBER advertises, and takes a connection, only
  after *Set up from the phone* in its menu (T21). The display says so, and shows the time left.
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
  nothing else that goes on the air (BlueZ 5.82 puts `LocalName` into the scan response; read back on a
  FIBER, 2026-12-30). It is sent every 100 to 150 ms.
- **When the time is up,** or when the menu closes it, advertising stops and an open link is
  dropped.
- **The bond of the last phone is kept** (D34), one at most: the same phone comes back without
  the passkey, but still only after a press. The next phone that pairs replaces it, and *Forget
  the phone* in the menu removes it. An iPhone whose bond was replaced so, or whose FIBER was
  written again by FIBER Setup, needs *Settings, Bluetooth, Forget This Device* before it pairs
  again: iOS gives an app no way to remove a bond.

## On the FIBER

The agent does it, through two services Raspberry Pi OS has: BlueZ (`bluetoothd`) for Bluetooth and
NetworkManager for Wi-Fi, both over D-Bus.

- **Outside the window nothing of it is there:** no service, no advertisement, no pairing. The agent
  switches Bluetooth on for the window, and off again after it unless it was on before.
- **`rpc_rx` and `rpc_tx`** have BlueZ's flags `secure-write` and `secure-notify`: BlueZ itself refuses
  them on a link that was not paired with LE Secure Connections and a passkey.
- **The pairing agent** says that the FIBER can only show digits (`DisplayOnly`), so the phone types
  them. Every other way to pair is refused.
- **The advertisement is gone while a phone is connected,** and back when it leaves and the window is
  still open. A second device that connects all the same is dropped.
- **The bond.** The agent keeps the Bluetooth address of the phone that paired last
  (`/var/lib/fiber/agent/phone.json`), the bond itself is BlueZ's. It removes that one alone when the next
  phone pairs or *Forget the phone* asks for it, never a device somebody paired with the FIBER by hand.
- **The name** in the scan response is cut to 29 characters, which is what fits.
- **A scan** gives the signal in dBm from NetworkManager's percents (its own formula turned round,
  -90 to -20 dBm).
- **A network that works is kept, one that does not leaves nothing behind.** `wifi.connect` gives
  NetworkManager a connection in memory only. When it has an address, it is written, and an older
  connection for the same SSID removed; otherwise it is gone, and NetworkManager goes back to the network it
  was on.
- **`wifi.connect` is given up after 40 s:** `no_address` when the FIBER had joined by then, `failed`
  otherwise.
- **`bluetoothd`'s settings** are ours, `/etc/fiber/bluetooth.conf`: `[GATT] Client = false` (above),
  `ControllerMode = le` and `AutoEnable = false`, with which Bluetooth is off until something switches it
  on (`bluetoothd` does it by itself otherwise). With classic Bluetooth on, a phone may try to pair over that, and the FIBER would
  take such connections without advertising. A program of your own on the FIBER can still find and read
  Bluetooth LE sensors; it switches Bluetooth on first (`bluetoothctl power on`), or you set `AutoEnable = true`
  there. For classic Bluetooth (a speaker, a serial port) set `ControllerMode = dual`. Then restart
  `bluetooth`.

## If phones pair badly

Bluetooth pairing with a passkey works differently on different phones. Should the bench show it
unreliable, the plan is to keep the same six digits and the same flow on the screen, and do a key
exchange of our own above an unpaired link: a password-authenticated one, with the six digits as
the password, and the requests encrypted with the key it gives. That is a change of `schema`,
and is not designed here.

## Not decided here

- Whether *Set up from the phone* is also offered without a press when a FIBER has no network at
  all after its first start.
- What the app shows when `setup.state` is `partly` or `failed`.
