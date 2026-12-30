# TASKS

The plan of the FIBER platform and where it stands: every task (`T1`, `T2`, ...) and every decision
(`D1`, `D2`, ...), each in one of the five sections below.

This file is kept true at every moment, so that a session can stop anywhere and the next one can
go on from here alone. [`AGENTS.md`](AGENTS.md), "Tasks and decisions", says how. Numbers are
never reused or changed.

**The goal.** Someone ticks a few boxes in FIBER Setup, starts the FIBER, and finds a working,
pre-wired IoT stack on plain Raspberry Pi OS that they can read, change and apply again.

**Where the details are.** A task says what to do, in which order, what to watch out for and how
to tell that it is done. The facts it works with are in the documents: the board in
[`docs/hardware.md`](docs/hardware.md), the design in
[`docs/architecture.md`](docs/architecture.md), the components and their package sources in
[`docs/provisioning.md`](docs/provisioning.md), the questions for the bench in
[`docs/bench-checks.md`](docs/bench-checks.md).

| Milestone | What | Tasks | Done when |
|---|---|---|---|
| M0 | Foundations and bench checks | T1 to T3, T74, T80, T82 | Both microcontrollers answer their bootloader from the CM4; CI is green (T1 done) |
| M1 | Provisioning | T4 to T12, T51, T54, T55, T57, T60, T61, T64, T67, T69, T70, T71, T72, T73, T79, T81, T83, T84, T85 | A FIBER written with every box ticked comes up by itself; a second apply changes nothing |
| M2 | The agent's core and the south bridge | T13 to T18, T66, T68, T75, T86, T87 | The agent flashes the south bridge on its own and shows the board on MQTT (its three lines held on a FIBER, 2026-11-21; T17 done 2026-12-16, the LTE modem's lines left to an LTE component) |
| M3 | Thermometers | T19 | A DS18B20 shows up on MQTT and in a Node-RED flow |
| M4 | The front panel | T20, T21 | The LCD shows the name and the address; the buttons move through the pages (held on a FIBER, 2026-11-19) |
| M5 | The north bridge | T22 to T27, T47, T53, T68, T76, T77, T78 | TOWER nodes pair with the FIBER and their events arrive on MQTT (held on a FIBER with two nodes, 2026-11-20; the 24 hours and a replay on air are left, T27) |
| M6 | Bluetooth | T28, T29 | A phone puts a FIBER on Wi-Fi |
| M7 | Documentation and polish | T30 to T33 | A new user gets from the box to a thermometer in a flow with the documentation alone |

**The order.** M1 and M2 do not depend on each other and can go side by side. The three tasks
that answer the biggest unknowns come first: T2 (do the bootloaders answer), T3 (does the south
bridge firmware fit) and T22 (does the radio hear a TOWER node), which can start as soon as T2
is done, long before the rest of M5.

## Tasks in progress

### T29. Wi-Fi from the phone (M6)

State (2026-12-30): started at the maintainer's word, after T75 and T86. Read and checked first, on
`fiber-19cb4010` (1.3.1, reading only) and in the sources of BlueZ 5.82 and NetworkManager 1.52.1:
Bluetooth is soft-blocked on the image; nothing else sets `bluetoothd`'s `ExecStart`; any user may talk to
BlueZ over D-Bus, and NetworkManager asks polkit; `[GATT] Client = false` turns the GATT client off only for
a device that connects to the FIBER, so a program of the user's that reads Bluetooth sensors is not touched;
FIBER Setup writes the Wi-Fi country also without a Wi-Fi network. The documents, the agent's code with its
tests (`zbus` 5.19.2; BlueZ and NetworkManager made up on a socket pair) and the role are written and
committed (`eb02452`, CI green). HARDWARIO Manager quotes *Set up from the phone* word for word, which is one character more than
the menu had room for, so the menu is drawn from edge to edge now.

On the bench without a phone (2026-12-30, a bench build run through drop-ins in `/run`, the files of the role
put there by hand): the menu's item, pressed by pulling the buttons' lines low, opens the window; BlueZ takes
the service and the advertisement; on the air (`btmon`) the service's UUID in the advertisement (21 bytes,
flags 0x04) and the name in the scan response, every 100 to 150 ms (BlueZ's own 1.28 s was too slow for
somebody who waits); *up* and *down* leave it open, *enter* closes it, an agent that is stopped closes it,
and each time Bluetooth is off again. As the user `fiber-agent`: the state of both networks, a scan with 14
to 17 networks (4 to 8 s), and a network that is not there refused as `no_such_network`. The FIBER's Wi-Fi
was not changed. A window nobody used closed by itself after 5:00. The bench build is off again and
Bluetooth blocked as before; `target/t29/on.sh` and `off.sh` put it there and take it away.

The `fiber` program grew from 6.6 MB (1.3.1) to 11.7 MB and the release archive from 2.6 MB to 4.3 MB; `zbus`
brings 42 packages. T87 made both smaller than in 1.3.1.

Next: the bench with a phone and the maintainer (what it needs is in `docs/bench-checks.md`, check 7). It
waits for a HARDWARIO Manager with the new profile: the maintainer asked Matěj Přikryl by email for a build
for Android and iPhone (2026-12-30), no answer yet. It is `apps/manager!555` (branch
`feat/fiber-platform-only`, `82fdd387`, 2026-12-21), which contains `!515` and follows the agreed profile; it
is not in the app's `dev`, and has conflicts with it in 8 files. It must be a debug or profile build: a release build of the app hides FIBER. Its code was read
against the FIBER's (2026-12-30): the UUIDs, the pieces, the five requests, their fields, times and codes are
the same on both sides. Joining a network was tried against a made-up NetworkManager only.

- [x] The documents: `docs/ble.md` ("On the FIBER"), `docs/front-panel.md` (the menu and the pages),
      `docs/provisioning.md` ("The agent") (2026-12-30)
- [x] `agent/src/agent/phone/pieces.rs`: messages cut and joined (2026-12-30)
- [x] `agent/src/agent/phone/window.rs`: the window, its times and one phone at a time (D35), without I/O (2026-12-30)
- [x] `agent/src/agent/phone/wifi.rs`: NetworkManager with `zbus`: the scan (one entry per SSID, hidden
      ones left out), connect with its three errors, the state
- [x] `agent/src/agent/phone/bluez.rs`: the GATT service, the advertisement (`ServiceUUIDs` and
      `LocalName`, nothing else, so that BlueZ puts the name in the scan response) and the pairing agent
- [x] The bond of the last phone kept, one at most (D34), and never a bond that is not a phone's of ours
- [x] The five requests and their answers, with codes (D36): `wrong_password`, `no_such_network`,
      `no_address` and `failed` added to the agent's
- [x] The LCD: the pages, *Set up from the phone* and *Forget the phone*
- [x] The `agent` role: Bluetooth unblocked, `bluetoothd` with `/etc/fiber/bluetooth.conf` by a drop-in, the
      polkit rule; the last two on the footprint list
- [x] Tests with BlueZ and NetworkManager made up on a socket pair; `just check`, `just check-converge`
      (2026-12-30, both passed)
- [x] On the bench without a phone: BlueZ takes the service and the advertisement, the scan lists the
      networks, the menu and the pages
- [ ] On the bench with a phone and the maintainer: pairing, a wrong passkey, a wrong password, Wi-Fi
      (`docs/bench-checks.md`, check 7)
- [ ] FIBER Setup shows its choice "set Wi-Fi later from your phone" again (T12): there it is one constant,
      `PHONE_SETUP` in `src/lib/wizard.svelte.ts`, for its first release with a platform that has this

- Needs: T21, T28 (both done).
- Done when: a phone with the updated HARDWARIO Manager puts a FIBER on Wi-Fi, and a wrong passkey is
  refused.

### T75. A `code` beside every `error` (D36) (M2)

State (2026-12-30): started at the maintainer's word, before T29, which needs the codes. Every place that
answers with an error is read, and the table in `docs/mqtt-api.md` is corrected where it and the code
differed: `south_bridge_silent` taken out (nothing answers it: the south bridge's ops answer `ok` while it
is silent, D40), `flashing` added (the north bridge being written already), `failed` marked as not answered
yet. The code (`Code` and `Failure` in `agent/src/agent/requests.rs`), its tests and `just check` are done,
and `fiber-19cb4010` answered with the codes; it runs the published 1.3.1 again. Committed at the
maintainer's word. Only the docs site is left, at the next release.

D36 (2026-12-16): every error the agent answers carries a stable `code` beside its `error`, on
MQTT and Bluetooth alike, so that a client matches the code and not the words. The codes are
written first, in `docs/mqtt-api.md` ("Requests") and `docs/ble.md`.

- [x] The codes in `docs/mqtt-api.md`, one for each error the agent answers today (read in
      `agent/src/agent/`, `crates/flasher`), and Bluetooth's own in `docs/ble.md` (2026-12-16,
      `493c2d5`)
- [x] `Answer` carries a code: an enum of the table's codes; the requests, the flasher's errors and
      the radio service's answer with theirs. `failed` is in the table alone: every failure has a code of
      its own so far (2026-12-30)
- [x] `fiber` itself: what it prints stays the `error`; nothing in it, in `examples/` or in `hil/`
      matches the words. The converge test looks for two printed lines, which did not change (2026-12-30)
- [x] Tests: each code from the place that answers it; the document's table and its example read by
      the tests and compared with the enum and the answer. The order of the keys is not held: JSON gives
      it no meaning, and every payload has its keys sorted (2026-12-30)
- [x] `just check` (2026-12-30)
- [x] Once on a FIBER through `mosquitto_pub`: `fiber-19cb4010`, 2026-12-30, the program run as the agent
      through a drop-in in `/run`. Nine requests that must fail answered `unknown_op`,
      `invalid_argument`, `no_such_node` and `pairing_open`, each with its words, and two that must not
      answered `ok`. The other codes are held by the tests alone: they need a FIBER with a part missing or
      a flash that fails. The first program had the bridges' images cut short by a mistake of the bench
      script: the agent wrote a broken image to the north bridge, and refused the empty one for the south
      bridge before erasing anything. The published agent wrote the north bridge's own image back about
      a minute later. The two nodes could not be tried after that: work in the `tower` repository had
      written another app to one of them before the check, and both are paired with another gateway
      since (`0x4ebb5a77`). The north bridge hears them: 79 frames not for it in 84 minutes
- [ ] The docs site's MQTT page says it, at the next release

- Needs: D36 (2026-12-16).
- Done when: every error answer of the agent carries a code from the table, held by the tests,
  and once on a FIBER through `mosquitto_pub`.

### T70. MQTT over TLS as a setting: `mqtt.tls` (M1)

State (2026-12-13): started at the maintainer's word ("we should improve the platform to make it
smooth, do it"), after the docs page `docs.hardwario.com/fiber/mqtt-tls/` (website-hardwario-docs
pull request 350) set TLS up by hand: a certificate authority with `openssl`, a second password
file, a drop-in `tls.conf` with its own `per_listener_settings`. That works (tried in a Debian
trixie container with Mosquitto 2.0.21, 2026-12-13), but Mosquitto refuses to start once
`mqtt.lan` is turned on beside it, and the certificate runs out unseen. The design, written into
`docs/provisioning.md` before the code:

- **`settings.mqtt.tls`** (`false` by default): port 8883 on every interface, over TLS, with the
  login of `/etc/mosquitto/fiber-passwd` (the one of port 1884, made once from FIBER Setup's
  login). Independent of `mqtt.lan`: either, both or neither. Port 1883 on loopback stays as it
  is; the agent and the other components never use TLS (D19).
- **The FIBER's own certificate authority,** made once: its key in
  `/etc/fiber/secrets/mqtt-ca.key`, its certificate `/etc/fiber/mqtt-ca.crt` (10 years), which a
  client copies and trusts. ECDSA P-256.
- **Mosquitto's certificate,** `/etc/mosquitto/certs/fiber-server.crt` and `.key` (root and the
  group `mosquitto`, 0640), for `<name>.local` and `<name>`, 825 days (the most Apple's TLS
  accepts). Made again, with a new key, when it is missing, not signed by the authority, not for
  the FIBER's name, or has fewer than 90 days left.
- **One script does it,** `fiber-mqtt-cert` in the role: run by every apply, and by
  `fiber-mqtt-cert.timer` 10 minutes after each start and then every week, which restarts Mosquitto only when it made a new certificate. So the
  certificate never runs out on a FIBER that is left alone, and a renamed FIBER gets one for its
  new name.

Written: the docs, the setting, the role, the converge test's steps 7c to 7g. `just lint-ansible`
and `shellcheck` pass. The first converge run passed 7c to 7g and every step up to the footprint
(10b), which found `/var/lib/systemd/timers/stamp-fiber-mqtt-cert.timer`: systemd's stamp of a
timer with `Persistent=true`. The timer now counts from the start instead (`OnBootSec=10min`,
`OnUnitActiveSec=1w`), which writes no stamp. The second converge run passed every step (the
footprint: 0 paths not accounted for, after the converge and after the uninstall); `just check`,
`just check-install` and `just check-container` pass. Committed and pushed at the maintainer's
word, CI green (`605346e`, 49138993412). Next: a release and FIBER Setup's side, at the
maintainer's word; then a FIBER.

- [x] `docs/provisioning.md` (the settings, Mosquitto, the paths), `docs/mqtt-api.md` and
      `docs/examples.md` (how a client connects), the README
- [x] `agent/src/platform/file.rs` (`Mqtt::tls`), the comment line in a new `platform.yaml`
      (`agent/src/platform/mod.rs`), their tests (`cargo test -p fiber-agent`, 2026-12-13)
- [x] The role: the script, `fiber.conf` for every mix of `lan` and `tls`, the password file for
      either (`lan.yml` is now `login.yml`), the timer on with `tls` and off without it or with
      the component, `openssl` in its packages; `provision/components.yaml` (port 8883
      `when: mqtt.tls`); `provision/footprint.yaml`. The script tried alone in a Debian trixie
      container: made once, nothing the second time, made again near its end and with another
      key; a client by name got in over 8883, without the login and by address it was refused
- [x] The converge test: 8883 listens only with `tls`; a client that trusts `mqtt-ca.crt` gets
      in with the login, not without it, not without TLS; `lan` and `tls` together; a second apply
      changes nothing; a certificate near its end, or for another name, is made again by the
      timer's service and Mosquitto takes it; `tls: false` closes 8883 and stops the timer.
      Passed on the computer (2026-12-13), the footprint and the uninstall too
- [x] `just lint-ansible`, the converge test, `just check`, `just check-install`,
      `just check-container` (2026-12-13). Not run: the image test (`just image`), which the
      release workflow runs
- [x] Committed and pushed at the maintainer's word (2026-12-13), CI green (`605346e`,
      49138993412)
- [x] Released (T71), at the maintainer's word (2026-12-13); then FIBER Setup: a choice beside *Also from the
      network* (the seed's `mqtt.tls`, `--mqtt-tls`, an `mqtts://` link): `8a52c69`, released in
      FIBER Setup 1.4.0 (2026-12-14); and the docs
      page `fiber/mqtt-tls` written again around the setting (website-hardwario-docs pull request
      351, merged and live 2026-12-14)
- [ ] On a FIBER: `mqtt.tls` turned on, a client on another computer gets in over 8883

- Needs: T8.
- Done when: the converge test holds the steps above, and on a FIBER a client on another computer
  reads `fiber/#` over port 8883, trusting `mqtt-ca.crt`.

### T33. Retire the earlier repositories (M7)

State (2026-12-07): started at the maintainer's word ("archive this: hardwario/fiber-agent"), D12's
condition met (FIBER Setup writes the platform since its 1.3.x). Found before: `fiber-agent` has 5
releases (v6.0.0 to v6.0.4, 2026-11-04 and 05, 60 downloads), no open issue or pull request; its
`bootstrap.sh` is fetched from `main` and takes the latest release's files, which an archived
repository still serves. Its README was left as it is (no pointer to this repository). Archived
the same day. Next: `fiber-platform-legacy`, at the maintainer's word.

- [x] `hardwario/fiber-agent` archived (`gh repo archive`, 2026-12-07); its `bootstrap.sh` (200)
      and its latest release's files (`fiber-agent-arm64.tar.gz` by `releases/latest`, 206) still
      download
- [ ] `hardwario/fiber-platform-legacy` archived, at the maintainer's word

- Needs: T12. D12: left as they are until a FIBER Setup with the new installer is out, then
  archived.
- Done when: both repositories are archived.

### T59. Gateways on the network: ChirpStack Gateway Bridge on UDP 1700 (M1)

State (2026-12-06): started at the maintainer's word, after a MikroTik LoRaWAN gateway could not
reach ChirpStack on a FIBER (`fiber-096101c7`, release 1.0.2). Found there: nothing listens on UDP
1700; ChirpStack 4 takes gateways only over MQTT (`eu868/gateway/+/event/+`), and the platform
brings a bridge only for the RAK5146 card (the concentrator daemon and the MQTT forwarder, started
by udev). Steps to install the Gateway Bridge by hand on that FIBER, as a test, were given to the
maintainer; we did not run them. Read in its package (4.1.2, arm64, from ChirpStack's source the
FIBER already has): its `postinst` creates the user `gatewaybridge`, copies its unit into
`/lib/systemd/system` and enables it, but starts it only on an upgrade; its settings file is a
conffile, set to `gatewaybridge` and 0640 by `postinst`; its default topics have no region prefix.
D32 answered: the bridge runs whenever ChirpStack does, no setting. The maintainer installed it
by hand on that FIBER (step 1, the settings as in the role's template); a gateway made up on the
computer (`provision/tests/udp-gateway.py`) reached ChirpStack there through it: "Message received
from gateway ... topic=eu868/gateway/<id>/event/up", then "Getting gateway meta-data failed ...
Object does not exist" (not added). Written: the role, `components.yaml` (`protocol: udp`, read by
`catalog.rs`), the footprint and its test, the uninstall's purge line, `docs/provisioning.md`, the
README, the converge and image tests. Checked on the computer: `just lint-ansible`, `just check`,
the converge test (9a: the made-up gateway's frame reached ChirpStack; the footprint: 0 paths not
accounted for, also after the uninstall) and the image test (the bridge off in the image, running
after the first start without a network). The image test needed a folder with the one new image:
`build.sh` and `image-test` take the first file their pattern matches, and `dist/` and
`target/image/` on this computer still hold older releases' files. Committed, CI green (`07cee8d`,
47637916394); released in 1.1.0 (T60). Left: a real gateway on a FIBER with 1.1.0 (the
hand-installed bridge on `fiber-096101c7` is taken over by the role as it is: same package, its
settings rewritten).

- [x] D32 answered (2026-12-06: always, with the component)
- [x] The role: `chirpstack-gateway-bridge` from ChirpStack's source, off until ChirpStack's
      password is set (its package enables it on install, also in the image); its settings
      (Semtech UDP on `0.0.0.0:1700`, the local broker, the topics under the region's prefix,
      `gatewaybridge` and 0640 as its package sets them); started after ChirpStack in the
      bootstrap; stopped in `disable`
- [x] `provision/components.yaml`: the service, port 1700 over UDP (a `protocol` field, read by
      `agent/src/platform/catalog.rs`), the size; `provision/footprint.yaml` and the footprint
      test (the unit its package's script copies, and its alias)
- [x] `docs/provisioning.md`, and wherever the ports are named (the README)
- [x] The converge test: the bridge runs, starts with the FIBER and listens on UDP 1700; a frame
      from a made-up gateway reaches ChirpStack on `eu868/gateway/<id>/event/up`; a second apply
      changes nothing; `disable` stops it. Passed on the computer (2026-12-06)
- [x] The image test: it is not enabled in the image, and runs after the first start. Passed on
      the computer (2026-12-06)
- [x] `just lint-ansible`, the converge test, `just check` (2026-12-06)
- [x] Committed, CI green (`07cee8d`, 47637916394)
- [x] FIBER Setup's side goes to T12: its next copy of `components.yaml` has `protocol: udp`,
      which its reader (`deny_unknown_fields`) refuses until it knows the field
- [ ] On a FIBER: the MikroTik gateway, pointed at the FIBER's address and added in ChirpStack,
      shows uplinks

- Needs: T9; D32 (2026-12-06).
- Done when: the converge test holds the steps above, and on a FIBER a gateway pointed at its
  address on UDP 1700 (its Gateway ID added in ChirpStack) shows uplinks.

### T2. Bench checks on a FIBER (M0)

State (2026-12-14): **check 3 answered,** at the maintainer's word ("battery over 4.0 V,
RAKwireless card installed, test that it works"): the RAK5146 USB card works on `fiber-19cb4010`
(10.0.0.195, release 1.1.2, PoE, the cell at 4.0 V) with nothing driving GPIO11; ChirpStack shows
its uplinks (T9). On the way, a trap: the card was off USB at first because a USB cable joined the
USB-B socket to the maintainer's laptop, and that gives the bus to the socket (`docs/hardware.md`).
The kernel log had the card on USB from 2026-12-13 01:51:29 to 2026-12-14 08:15:32; what took it
off at 08:15 was the cable; what brought it at 01:51 (the cable's laptop, or the cell crossing
`U27`'s start while it charged from about 3.2 V) is not known. Read in RAK's datasheet: pin 22 is
not used on the USB card, pin 13 resets its STM32 (on the FIBER: TP96 only), pin 31 is its GPS's
UART input (so GPIO10 reads high while the card has its 3.3 V). Not measured (no meter at the
bench): `POWER_EN`, `BAT+`, the card's 3.3 V, so whether `U27`'s `EN` is overstressed on PoE stays
open. Written into `docs/bench-checks.md` and `docs/hardware.md`. Left: the probe on a second unit,
and the docs step for the rest. 2026-12-16 (night, no bench): the docs step done (`86ec23c`; the page's
status line still said check 3 waited for a cell); the second unit's south bridge was written by
the agent on 2026-12-12 (T66), so its bootloader answers there too, but its option bytes were
never read. Left: the probe on that unit, which needs the agent stopped (the maintainer's word).
State (2026-11-19): everything that needs no eyes, ears or hands is answered, on one unit; what is
left needs someone at the bench. Evening: the FIBER shut down cleanly (release `0.1.0-bench.12`,
the north bridge holding the spike's receive image) for the maintainer to fit a RAK5146 card;
check 3 next, with nothing driving GPIO11 first. The FIBER (reachable over SSH as `fiber`, sudo with FIBER Setup's
default password) is a plain Raspberry Pi OS of 2026-10-06 (trixie, kernel 6.18.60) on a CM4 rev
1.1 with 1 GB (`a03141`), written by FIBER Setup 1.2.0; the platform is installed on it since
(see T12). A J-Link on the computer is wired to the south bridge's SWD header; it was used last,
to read the south bridge's pins (T16), and that confirmed the warning below: since then the CM4
cannot reach the south bridge's bootloader (`fiber firmware chip south` gets `0x00`), until the
next power-on. The firmware runs; a new one would have to go through the J-Link. Answered: both bootloaders (check 1); the I2C bus and its three chips; the clock;
`/dev/spidev6.0` and PWM channel 1 (check 2 and 6 in part, all in `docs/bench-checks.md`). The
earlier software's LCD driver was read: ST7920, mode 3, 400 kHz, and the picture turned by 180
degrees. The maintainer looked: the agent's pages show, and the panel is mounted upside down, so
the turn stays (T20). The maintainer saw the pages upright, the backlight lit, the buttons and the
buzzer working. After a power cycle (2026-11-19) the buzzer stayed silent at power-on, and the CM4
reached the south bridge's bootloader again (the J-Link's reads had shut it out until then).
2026-11-20: shut out once more with no SWD access since the power cycle of the evening before (the
agent's write got `0x00`), the J-Link still wired to the SWD header; a power cycle let the CM4 in
again. So the J-Link's presence on the header is enough, not only its reads: unplug it from the
header before relying on the CM4's way into the south bridge. On 2026-11-21 the J-Link was taken
off and the FIBER started without it: `fiber firmware chip south` and `chip north` both read
their chip (0x453, `0xFEFFFEAA`; 0x497, `0x3FFFF0AA`). Left,
for someone at the bench: a RAK5146 card in the slot; a second unit. 2026-11-23: a second unit
with a cell and a RAK5146 card (`fiber-19cb4010` at 10.0.0.198, written with 1.0.1): the card did
not show on USB at any level of GPIO10 and 11 (`docs/bench-checks.md`, check 3); the cell at 3.76 V,
under `U27`'s 3.8 V, so the card's power is the open question. At 3.84 V the same, and the card's
LED stayed dark (the maintainer). No GPIO can switch the card: `U27`'s `EN` is `POWER_EN` through a
0 R, a net near the +12 V rail, where the TPS62933's `EN` is rated to about 6 V
(`docs/hardware.md`). To measure: TP45, TP38, C69/C70. The test pattern is
`hil/lcd_test.py` (a copy is in the home directory of `fiber` on the unit; stop the agent first,
it drives the LCD).

What only a real board answers. Flashing, recovery, the LCD and the ChirpStack role all rest on
these answers, and each takes minutes ([`docs/bench-checks.md`](docs/bench-checks.md), checks 1 to
3 and 6).

- [x] Write a FIBER-R2 rev 2.1 with FIBER Setup, with the FIBER software turned off, and log in
      over SSH (FIBER Setup 1.2.0, the image of 2026-10-06)
- [x] Add `dtoverlay=uart3` and `dtoverlay=uart4` to `/boot/firmware/config.txt`, restart, and
      see `/dev/ttyAMA3` and `/dev/ttyAMA4`
- [x] Run `sudo python3 bootloader_probe.py` (from `hil/`). North bridge: ACK, product id
      `0x497`, `nSWBOOT0` = 1. South bridge: ACK, product id `0x453`
- [x] Write down the south bridge's option bytes as a production unit has them. `nBOOT_SEL` = 1
      on a unit whose firmware runs means the CM4 cannot reach that chip's bootloader at all
      (this unit: `0xFEFFFEAA`, `nBOOT_SEL` = 0)
- [ ] If a second unit is at hand, run the probe on it too: the question is what production
      units carry, not what one board does
- [x] `i2cdetect -y 10` (after `dtparam=i2c_vc=on`): 0x18 (DS2482), 0x19 (LIS2DH12) and 0x51
      (PCF85063A) answer. The schematic leaves the bus's pull-up resistors unfitted
- [x] The LCD: add `dtoverlay=spi6-1cs`, see `/dev/spidev6.0`, and get a test pattern onto the
      display with chip select on GPIO18 and reset on GPIO16 (the earlier software used SPI mode
      3 at 400 kHz, with `0xF8` before a command and `0xFA` before data). Nothing may object to
      the overlay taking GPIO19 (2026-11-19: the agent's pages show, sent that way)
- [x] The backlight on PWM channel 1 (`dtoverlay=pwm,pin=13,func=4`): it lights, at the 80 % the
      agent sets, and dims after a minute without a press (the maintainer, 2026-11-19)
- [x] The buttons on GPIO23, 24 and 25 read low while pressed (2026-11-19: they read high when not
      pressed, and the agent's pages follow them)
- [x] The buzzer sounds with GPIO17 low (2026-11-19, heard)
- [x] Listen at power-on too: until `config.txt` sets the line, only the Raspberry Pi's weak
      pull-down holds it (2026-11-19: silent through a power cycle, the maintainer listened)
- [x] With a RAK5146 USB card in the mini-PCIe slot: which level on GPIO11 (pin 22) lets the
      card appear on USB (`0483:5740`). 2026-12-14: none is needed; GPIO11 left an input reading
      low, the card is on USB 13 s after the start, and RAK's datasheet says the USB card does not
      use pin 22 (`fiber-19cb4010`, the cell at 4.0 V, nothing on the USB-B socket)
- [x] Write every result, with the date, into `docs/bench-checks.md`, and correct
      `docs/hardware.md` where the board disagrees with it (2026-12-16: every answer is there
      with its date, check 3 in `hardware.md` too; the page's status line put right, and the
      second unit's south bridge written by the agent noted under check 1). The probe on a
      second unit, above, stays open

Watch out: the probe resets both microcontrollers, and no other program may hold the two serial
ports (stop the earlier FIBER software if the unit has it). After any access over SWD an
STM32C0 keeps BOOT0 low until the next power-on, so do not mix a debug probe into this check.

- Needs: a FIBER-R2 rev 2.1 on the bench, reachable over SSH.
- Done when: every result is in `docs/bench-checks.md`.

### T12. FIBER Setup: the component picker (M1)

State (2026-11-23): "every box ticked" done on a FIBER, three times (FIBER Setup's CLI, Wi-Fi, MQTT
on the network): with 1.0.0's image (no SSH: T32's bug), with the fix built from 1.0.0's files,
and with the published 1.0.1 that FIBER Setup's `ae4b649` names; the last two came up whole (times
in T32). The same evening a second unit with a cell and a RAK5146 card (`fiber-19cb4010`,
10.0.0.198), written with 1.0.1 and `--minipcie rak5146`, every box ticked: the write and check
took 9 min 8 s there (3 min 47 s on the first unit, the same computer and cable), the first start
was done about 4 min 10 s after the boot (the apply 3 min 17 s), every component `ok`, SSH, the
root grown, the cell read. Its card is not on USB yet (T2, check 3), so ChirpStack with the card is
not tried. Left: NTP blocked, the Ethernet cable plugged in only later, the power cut in the
middle, the card itself. What follows is the morning's record: the bench FIBER written from
scratch with `fiber-setup-cli` built from FIBER Setup's `19f2a2c` (the 1.0.0 image), every
component ticked; its first start timed. Not today: a cell for the RAK5146 card, NTP blocked, the
power cut. Then the two Core Modules are paired again (T27). The write (`fiber-setup-cli flash`,
`--components base,mosquitto,agent,node-red,chirpstack --mqtt-lan`, Wi-Fi, over USB from this
computer): 6 min 31 s in all, of it the boot over USB 29 s, the settings 2 min
41 s, the 3.5 GB written in 1 min 40 s and read back in 1 min 40 s; named `fiber-dc9cb4a8`. The
first try found no boot ROM on USB; after the maintainer checked the jumper, the cable and the
port and pressed RESET again, it was there at once. The first start: on the network 23 s after
RESET, the installer at 35 s, done at 4 min 14 s (common 10 s, base 13 s, mosquitto 26 s, agent
51 s, node-red 48 s, chirpstack 65 s), nothing downloaded. **But SSH was refused,** and the root was
not grown: `build.sh` leaves `/etc/machine-id` empty, where Raspberry Pi OS ships `uninitialized`,
and systemd takes an empty one for no first boot, so `regenerate_ssh_host_keys` and `rpi-resize`
(both `ConditionFirstBoot=yes`) never ran. `uninitialized` was tried first, in a container: the
first boot then applies systemd's presets, which enable every unit no preset names, the base's
own as on plain Raspberry Pi OS (`systemd-networkd-wait-online`, `nftables`, both SSH units...)
and seven of the platform's (`mosquitto`, `redis-server`, `chirpstack-sqlite`,
`chirpstack-mqtt-forwarder`, `nodered`, `fiber-agent`, `fiber-restart.path`); a preset file kept
the platform's off, but `systemd-networkd-wait-online` then held the apply back and the image test
failed. So the fix in `build.sh` keeps the machine id empty and adds two drop-ins
(`fiber-image.conf`): the host keys made when there are none, and `rpi-resize` run once (the
partition is grown by the initramfs from `resize` on the kernel command line, first boot or not).
The image test checks both. Built from the 1.0.0 release's own files (so its installer is the one
FIBER Setup pins; 2 min 10 s with the base cached), `just image-test` passed, and the bench FIBER
was written with it again (`--file`, the same settings): 5 min 6 s to write and check. The first
start: SSH open 46 s after RESET, done at 4 min 11 s (the apply 3 min 16 s: common 8 s, base 14 s,
mosquitto 26 s, agent 33 s, node-red 49 s, chirpstack 66 s), "its own installer, without the
network". Then on the FIBER: the login over SSH with the key, 3 host keys, the root grown to 6.6
GB of the 6.8 GB partition (`rpi-resize` ran and turned itself off), `systemd-networkd` and
`nftables` off, no failed unit; every component `on`, `ok`; the agent 1.0.0 online, the north
bridge flashed to 1.0.0's image (`0xb1b22eb2`) by the agent on its own; Node-RED and MQTT on 1884
take the seed's login and refuse a wrong one; ChirpStack answers. Not committed yet; the fixed
image is not published (a 1.0.1 for FIBER Setup to pin is the maintainer's call).
Earlier (2026-11-22): the first release is out, 1.0.0 (T51, D29), and FIBER Setup names it: its
seven commits are pushed (the last `19f2a2c`), CI green on Windows, macOS and Linux (45003563950).
Left: the checks on a FIBER (the last step), which need the bench.
Earlier (2026-11-19): measured on a FIBER with 1 GB, every component ticked, the installer run by
hand from a release served on the FIBER itself (FIBER Setup's first start was not tried): 6 min
23 s over Wi-Fi to the end of the apply (the restart not counted), 147 MB downloaded, 687 MB more
on disk (895 MB before npm's caches were removed, T36), 288 MB of memory in use with everything
running (Node-RED 128 MB, ChirpStack 43 MB). Each component's download and installed size is in
`provision/components.yaml` now, from apt's history and a fresh npm install on the FIBER: Node-RED
115 and 490 MB, ChirpStack 17 and 68 MB, Mosquitto 1 and 2 MB (they add up to what was measured
in all). The time in FIBER Setup's texts stays until its own first start is timed. An apply with
nothing to do takes about 3 minutes. D25 answered 2026-11-21 (at least 8 characters, always;
`hardwario` pre-filled), done in FIBER Setup the same day as its commit `ac0785f`, on top of its
unpushed commit `83d372a` (both on this computer only): `Settings::validate` refuses fewer than 8 characters (counted as characters, not bytes;
a test with seven two-byte letters), the wizard's check mirrors it, the field is pre-filled with
`hardwario`, the hint and the error say "at least 8 characters" in all five languages, the README
too. FIBER Setup's `cargo test` (100), clippy, `npm run check` and `npm test` (26) pass. Here, the
ChirpStack role's comment no longer says FIBER Setup suggests a short password (its message stays,
for a login written by hand). The catalog still waits for the first release (D24: the maintainer
will say when); FIBER Setup's commits are pushed then. Since 2026-11-21 (T32, D28) its catalog
names the installer and the ready-made image of the release workflow's dry run, marked as not
published, in its fourth unpushed commit `6f101b3`.
Earlier (2026-11-18): everything that needs neither the first release nor a FIBER is done, in FIBER
Setup's commit `83d372a`, which is on this computer only: its catalog names the installer built here
from `0257447`, marked as not published. Waits for the bench (T2), as D24 says: the platform runs on a
FIBER from a release built by hand first; then the first release is tagged, FIBER Setup's catalog
takes its version and sha256 and the copy of `components.yaml` from it, and FIBER Setup's commits are
pushed and its CI watched.
Checked: FIBER Setup's `cargo test` (100), clippy, `npm run check`, `npm test` (26), the build; the
views walked in the browser preview with one FIBER and with two, in English and in Czech (the picker,
nothing ticked, each stage of the first start, the links on the last step). Tried in the platform's
systemd container with Avahi, against the release built here (served inside the container):
`fiber-install.sh --start` puts the service in place; a failed download is tried again by the service
after 30 s and then goes through; the installer is checked by its sha256, takes the seed and deletes it,
and brings `mosquitto` up; the script's record goes `failed` (with `error=download`), `install`, then
away, while the platform's goes `running` and `done`; a stand-in installer that exits 10 leaves
`state=restart`, and the next start (another boot id) marks it done; with a clock 3 years behind and no
NTP, the clock is moved forward to the date of the HTTP answer. FIBER Setup's query, built alone for
arm64 Linux, read both records from a second container. Seen on the way: while Avahi registers a
changed record, it answers nothing for a moment, so the app keeps the last state it saw and shows an
end only when it reads it twice. Not tried: cloud-init itself, the Windows and Linux builds, anything
on a FIBER. The two changes here (`557941f`, `0257447`) are pushed, CI green (44248217878,
44249793562).

In `../fiber-setup`. The one place where a user makes the choice.

- [x] `Settings.install_fiber` becomes a list of components, plus the two settings the platform
      has a choice for (`mqtt.lan`, `hardware.minipcie`): `firstboot.rs` (the struct, its checks,
      what it writes), `types.ts`, `wizard.svelte.ts`, `api.ts`, the command line's `FlashArgs`,
      the *Software* card in `Settings.svelte`, and every view that looks at the old switch
      (`Image`, `Write`, `FirstStart`, `Done`). The texts in all five languages
- [x] The list comes from a copy of `components.yaml` at the pinned release: what a component
      requires is ticked with it, and its download size is shown once it is measured. The
      titles and the sentences are translated in FIBER Setup, by component id; a test fails on a
      component without them
- [x] `personalise()` writes `fiber-seed.yaml` beside `fiber-install.sh`: the components, the
      settings, and the user name and password for the services (D16). The file joins the list
      of old files that are cleared from the boot partition. A test here reads a seed with every
      kind of character FIBER Setup escapes, written as FIBER Setup writes it
- [x] D25 (2026-11-21): the password at least 8 characters, always (`firstboot.rs` and the
      wizard's check, with an error in five languages), pre-filled with `hardwario`; its tests
- [x] `catalog.rs`: the installer by its version and sha256, as the system image is, in place
      of an address on a `main` branch. `fiber-install.sh` fetches it and checks it; the test
      that keeps the two in step stays. It names release 1.0.0 (T51, 2026-11-22, FIBER Setup's
      `19f2a2c`), `image/components.yaml` is the release's; FIBER Setup's commits are pushed and
      its CI is green (45003563950)
- [x] The clock: take the date over plain HTTP before anything over HTTPS, and only ever move
      the clock forward
- [x] `fiber-install.service` tries again after a failure without waiting for a restart: written
      by cloud-init, started without blocking it, `Restart=on-failure`. Exit status 10 restarts the
      FIBER; 20 is done for the script, as the platform goes on by itself
- [x] cloud-init sets the final name, `fiber-<last 8 characters of the serial number>`, always
      with `manage_etc_hosts: true`; the line that edits `/etc/hosts` goes
- [x] Here: the Avahi record says nothing a restart makes untrue: no `restart` in it. The
      script publishes its own record (`_fiber-setup._tcp`: waiting for the network, the clock,
      the download, the installation, the restart) and removes it when it is done; after a
      restart it runs once more to say so
- [x] Here: the record is read again by Avahi after every write. Found in a container: Avahi
      0.8 reads a service file again only when its time has changed in whole seconds, so a
      record written twice within a second kept the first (`running` long after `done`). A
      new record now has a time at least one second after the old one's
- [x] *Follow the first start* reads the progress from the platform's Avahi record (a DNS-SD
      query sent straight to the FIBER's address, so nothing on the computer listens on port
      5353). Tried against Avahi in a container. The last step shows a link for every chosen
      component, and says in plain words that these services can be reached from the network
      with the password from the settings
- [x] The choice "set Wi-Fi later from your phone" stays hidden until T29 (`PHONE_SETUP` in
      `wizard.svelte.ts`)
- [x] With nothing ticked no script and no seed are written, as today
- [x] Its README: the FIBER software is this platform, with its components, the one password
      and what was tried. "About 10 minutes" stays until the bench shows the time (the last step)
- [x] With the next copy of `components.yaml` (T59): `Port` in `fiber-setup-core` takes
      `protocol` (`tcp` when it is not there, or `udp`); port 1700 has its own entry in `LINKS`,
      and the last step shows where a gateway is pointed (FIBER Setup's `110e472`, which pins
      1.1.0, 2026-12-06)
- [ ] On a FIBER: every box ticked; the same with NTP blocked; with the Ethernet cable plugged
      in only later; with the power cut in the middle of the installation; with a RAK5146 card
      and with the LTE modem in the slot; and on a module with 1 GB of RAM, with the time, the
      download size and the memory in use written down. Each component's download and installed
      size go into `size` in `provision/components.yaml`, which is empty until then, and the time
      into FIBER Setup's texts in place of "about 10 minutes"

Watch out: today the script tests `https://github.com` before the clock is right. On a network
that blocks NTP, TLS then fails, the script says "no internet", and its clock fallback (also
HTTPS) is never reached. The password field is pre-filled with `fiber`, and from now on that
password also opens services on the network. ChirpStack's user is `admin` (T9), not the login's.

- Needs: T5 to T8; T2 and then the first release (D24). D11: the `base` role alone writes the
  `config.txt` block, so FIBER Setup does not.
- Done when: a FIBER written by the new FIBER Setup comes up with the chosen components, and the
  last step shows a link for each.

### T19. Thermometers (M3)

State (2026-11-21): on the bench (release bench.20, three probes). Seen: the starter flow's
dashboard (`/dashboard/thermometers`, in a headless Chrome with the login) shows the probes on
ports 1, 2 and 5 with their readings. Ports 3 and 4 switched off: their LEDs dark, the six others
green. The probe pulled out of port 5 (about 16:28:50) and left out: `null` at 16:29:18 (3 rounds
without a reading), the LED red, then gone (an empty retained message, `ports/5` without it) at
16:30:38, about 108 s after the pull, and the LED green again. The probes moved 1 to 3, 2 to 4
and the pulled one to 6 (16:32): port 6 had it at once, ports 3 and 4 only after Linux dropped
the probes from ports 1 and 2 (16:33:38, 16:33:48), 10 s later each. Then 3 to 7 and 4 to 8 (on 7
and 8 at 16:36:18 and 16:36:28; the maintainer saw 3 and 4 red, then green), and back to 1, 2
and 5 (16:38:38 to 16:39:08). So every port has had a probe, and master k is port k for all
eight. **Linux lists a probe on one bus only:** the new bus's attach fails with `cannot create
duplicate filename '/bus/w1/devices/28-...'` (`err=-17`) until the old bus drops it, so a moved
probe is red on its old port, then on its new one, 100 to 115 s after the pull. The agent's
comment that assumed both buses list it is put right, and `docs/hardware.md` and
`docs/mqtt-api.md` say it (`d782d57`, CI run 44921498244 green). Left: a shorted port (another day, the maintainer), eight probes at
once (only three at hand). Good to know: this unit's Node-RED login is still `fiber` / `fiber`,
from before `login.json` was changed by hand; `settings.js` is written once.
2026-11-19: three DS18B20 on ports 1, 2 and 5 of the bench's FIBER (the maintainer).
`fiber thermometers` lists each on its port (about 24 °C), and `thermometers/{id}` and `ports/{n}`
carry them. The k-th master is port k, for these three: switching one port off (`fiber ports
cycle`) takes away its probe alone, gone (an empty retained message) within 10 s, back 3 to 7 s
after the power returns. Left: what the port lights show (the maintainer looks), a shorted port,
eight ports with probes, the starter flow on a FIBER.
Earlier: on a FIBER the overlay gives eight 1-Wire masters and `fiber doctor` counts them.
Earlier (2026-11-18): written and tested on the computer: the docs (drafts, like T13's: the maintainer
has not read them), `agent/src/agent/thermometers.rs` (the trait, the kernel's reader on a thread of
its own, what counts as a reading), the topics, the port lights, `fiber thermometers [watch]`,
`fiber power --follow`, the starter flow, `fiber doctor` counting the masters as the agent does.
`just check` and the converge test pass (commit `fc863c3`, CI run 44211968012 green); the converge
test runs the service against a made-up 1-Wire tree (a reading, no reading, gone). What is left
needs a FIBER. The kernel's source was read for this (rpi-6.12.y and v6.12): nothing in sysfs ties a
1-Wire bus master to the DS2482 or to its channel, so the masters are taken by their order. The
schematic says port k is DS2482 channel k - 1, and no part reports a shorted port.

The first thing most users will plug in: a DS18B20 on one of the eight ports.

- [x] `docs/` first: what the kernel gives (`docs/hardware.md`, "The 1-Wire ports in Linux"),
      the topics and the port lights (`docs/mqtt-api.md`), `fiber thermometers` (`docs/cli.md`)
- [x] Thermometers behind a trait. The first implementation reads the kernel's 1-Wire tree. The
      bus masters are `/sys/devices/w1_bus_masterN`, with nothing that names their chip or
      channel; the DS2482 registers its eight one after another, channel 0 first, so: exactly
      eight masters, sorted by number, the k-th is port k (more or fewer is said, and nothing is
      read). The eight ports read side by side (each master has its own lock), the probes of a
      port one after another (a read blocks for about 750 ms); off the main task
- [x] What is not a reading: an empty read (every error in the kernel's driver reads empty); the
      85 °C a probe reports right after power-on; a probe that is gone (the kernel keeps it for
      10 missed searches, about 100 s)
- [x] The port lights: what green, red and off mean for a port, written in `docs/mqtt-api.md`
      first
- [x] `thermometers/{id}` (retained; an empty message when a probe is gone) and the probes of
      each port in `ports/{n}`; `fiber thermometers` and `fiber thermometers watch`
      (`fiber ports cycle` came with T17), and with the same loop `fiber power --follow`, which
      `docs/cli.md` has had since T13 and T17 did not build
- [x] Tests against a made-up 1-Wire tree under a root that the tests set (and in the converge
      test, through the service)
- [x] The Node-RED starter flow shows the thermometers
- [x] On a FIBER: a probe shows up on its port; the k-th master is port k, by switching a port off
      (ports 1, 2 and 5, 2026-11-19); a probe that loses its power is gone within 10 s and back
      within 7 s
- [x] On a FIBER: the port lights (green, dark with the power off, red for a probe without
      readings); the starter flow's dashboard; a probe on each of the eight ports in turn, and
      a probe moved (2026-11-21)
- [ ] On a FIBER: a shorted port; eight probes at once

Watch out: if plugging in feels slow (the kernel searches a bus only every ten seconds), the
other implementation is a driver of our own for the DS2482 over `i2c-dev`, about 700 lines. The
trait is there so that this is a swap (D17). `therm_bulk_read` (all probes converted at once)
cannot be used: the driver puts it on one master only, the master of the first DS18B20 it saw.

- Needs: T7, T17.
- Done when: a DS18B20 shows up on `fiber/thermometers/...` and in the starter flow; plugging a
  probe in and out, and a shorted port, behave.

### T52. The Bluetooth profile in HARDWARIO Manager: a merge request (M6)

State (2026-12-30): the app's developer went on from it in `apps/manager!555` (2026-12-21): this commit, and
on top the errors by code, the bond kept, and FIBER Platform as the only FIBER in the HARDWARIO app. That is
the one to build for T29's bench. Seen in git only; the merge requests' pages and pipelines were not.
State (2026-11-22): the merge request is open, `apps/manager!515`
(`https://gitlab.hardwario.com/apps/manager/-/merge_requests/515`), from the branch
`feat/fiber-platform-ble` (one commit, `2acc7e4a`, off `dev`) into `dev`. Its title says "not yet
tried on hardware"; its text (the commit's body) links the FIBER Platform and `docs/ble.md` at
`d1efc1b`, says the FIBER's side (T29) is not built and nothing has talked to a FIBER, and lists
the open questions. The same is in the app's new `docs/fiber-platform-ble.md`, and a notice on
the screen says so to a tester. The maintainer sent it to the app's developers by email the same
day, with the links to FIBER Setup and the FIBER Platform. What is in it: the profile's domain, the link over
`flutter_blue_plus`, a mock with three made-up FIBERs, the controller, a screen behind a tile on
the HARDWARIO FIBER home page (the app's FIBER feature, held back from release builds), the words
in English and Czech, 5 test files. `tool/verify.sh` green on this computer (the whole suite, line
coverage 87.20 % against the gate's 70 %). Not checked: the merge request's pipeline and that
GitLab took the commit's body as the description; there is no GitLab API token here and the
project is private, so the maintainer looks at the page. Writing the tests found that the example
in `docs/ble.md` counted 205 pieces for 4 KB at the smallest MTU; with the header byte it is 216
(corrected here, not committed). Questions for the bench that the app's page lists: the phone
keeps a bond the FIBER forgets (Android can remove it, iOS cannot), whether pairing needs a
reconnect on some Android phones as CHESTER does, whether 1 s holds for the short answers.

- [x] Read the app: its layers (`docs/architecture.md`), its wording rule (no sentence in code,
      brand words through `{product}`), its gate (`tool/verify.sh`), branches off `dev`,
      Conventional Commits
- [x] Domain: the profile's UUIDs, the pieces (cut and join), the five requests and their
      answers, the failures
- [x] Data: the link over `flutter_blue_plus` (scan by the service, read `info`, connect,
      notifications on `rpc_tx`, requests in pieces), and a mock link
- [x] Application: the controller of the screen
- [x] The HARDWARIO screen: the FIBERs around, the one picked (setup state, network), Wi-Fi;
      the words in English and Czech
- [x] Tests; `tool/verify.sh` green
- [x] A page in the app's `docs/` that names the FIBER Platform and `docs/ble.md` and says it
      is not tried on a FIBER
- [x] Pushed as a branch off `dev`, the merge request opened; its link here

- Needs: T28 (the draft). T29 builds the FIBER's side; until then nothing is tried end to end.
- Done when: the merge request is open, its pipeline green, and its text names the FIBER
  Platform and says it is not tried on a FIBER. T28's last step (agreed with the app) is its
  review.

### T22. The radio spike (M5)

State (2026-11-19): what needs no TOWER Core Module is done, on the FIBER of T2; the rest waits for
a Core Module at the pinned revision. The north bridge's flash was read out first through its
bootloader (256 KB, sha256 `1690ce2d...`, in `north-backup.bin` in the home directory of `fiber`
on the unit and in `target/bench/` on the maintainer's computer); `sudo python3 north_flash.py
write north-backup.bin` puts the earlier firmware back. The spike (`hil/radio-spike/`) runs on
the north bridge now and only listens. It is plain registers, not Embassy: `embassy-stm32` wants
a section of shared memory to start on the dual-core WL55, and the spike needs nothing of the
HAL. Results in `docs/bench-checks.md`, check 4: the radio up without a device error, the noise
floor at -114 to -118 dBm, no sync word heard on any of TOWER's three channels (about 5 minutes
of listening, after the survey). Then a Core Module r1 on the maintainer's computer, running
TOWER's `radio_beacon` at the pinned revision as the node (a 16-byte frame every second on channel
0, `[seq:4 LE][0xA5 x 12]`), flashed with TOWER's own `just fw flash` (the `tower` repository is
only built, not changed). **The north bridge receives it**, and 56 captures settled the air format
(`docs/bench-checks.md`, check 4): the sync word goes on air byte-reversed (`15 47 62 DB`); the
whitening is PN9 from all ones, least significant bit first, over the length byte, the payload and
the CRC; the CRC is CRC-16/CCITT-FALSE (`0x1021`, from `0xFFFF`) over the length byte and the
payload. The captures are test vectors in `crates/tower-air`. Watch out: the beacon was built
without `core-module-r1`, so it has no USB console (the r1's console is the STM32's own USB); to
flash it again the module must be put into DFU by hand (hold BOOT, press RESET); it keeps
sending its beacon (it is unplugged since). A second Core Module, an r2 with its FTDI bridge,
runs `radio_beacon` as the sniffer (flashed over its UART bootloader, no buttons), and **it
receives the frames the north bridge builds and sends** (spike in its send mode): through its
CRC, SQI 32, AFC -4 to 0, at -88 dBm from +14 dBm, -91 from +10, about -105 from -3. So T22's
"Done when" holds: frames go both ways and the captures are in the repository. Left: the error
rates at four levels (attenuators), several Core Modules, `docs/firmware/radio.md`. The FIBER's
antenna was disconnected through every radio measurement (the maintainer); the distance was not
measured. Each level is to be measured again with it on. Pushed so far
(`a3ea469..2bdc6fd`), CI run 44516902698 green; the antenna's records with `00cedd0..9d0167b`, CI
run 44577573971 green.

TOWER nodes use a SPIRIT1 radio; the north bridge has another one. Whether the two understand
each other is the biggest unknown of the plan, so it is answered before anything is built on it
([`docs/bench-checks.md`](docs/bench-checks.md), check 4). About two days.

- [x] A small firmware for the STM32WL55's M4 core (the M0+ core is never started), written to
      the chip through its bootloader (`hil/north_flash.py`). Plain registers through the PAC,
      not Embassy (State says why); the radio's SPI and busy line polled, no interrupt
- [x] The radio up: the TCXO switched on (1.7 V, 1 ms to settle); the calibration for 863 to
      870 MHz; the RF switch on PC3, PC4 and PC5 to receive (all high). The core runs on MSI,
      not on the TCXO; transmit is not used yet
- [x] GFSK as TOWER sends it: 19 216.6 bit/s (the rate a SPIRIT1 really produces, not the round
      19 200), 19.8 kHz deviation, BT 1, sync word `0xDB624715`, a preamble detector of 16 bits,
      117, 156 and 187 kHz receive bandwidth. Set, and the radio receives; not proven against a
      node
- [x] Receive raw: fixed length, the radio's own whitening and CRC off. Capture the bytes from a
      Core Module that runs TOWER's `radio_beacon` at the pinned revision. Without a sync word
      (the radio takes the bytes after the preamble), as the sync word in TOWER's register order
      matched nothing: on air it is byte-reversed. The IRQ is polled, not taken
- [x] From the captures settle the whitening (a 9-bit sequence that starts with all ones; in
      which order its bits fall into a byte) and the CRC-16 (polynomial `0x1021`; its start
      value; what it covers). Keep the captures as test vectors: PN9 from all ones, least
      significant bit first, from the length byte to the CRC; CRC-16/CCITT-FALSE over the
      length byte and the payload (56 of 56 frames)
- [ ] Try the shorter way too: the radio's own variable length and whitening, with a correction
      in software. It loses the two CRC bytes; every frame still carries an 8-byte tag
- [x] Send frames built in software to the Core Module, and read the frequency offset it
      reports: received through its CRC, `AFC_CORR` -4 to 0 (one module, an r2, 2026-11-19)
- [ ] The same on several modules
- [ ] The error rate at -60, -90, -100 and -105 dBm, for 117, 156 and 187 kHz bandwidth
- [x] The noise floor, with the linear regulator and with the switching one, with and without
      the boosted receive gain: -114 to -118 dBm, the regulator makes no difference. With the
      antenna disconnected: the receiver's own floor; with it on, still to be measured
- [x] The two-way levels again with the FIBER's antenna on (2026-11-19: an external antenna on
      the north bridge, its tip 15 cm from the Core Module r2): +14 dBm arrives at -81 dBm, the
      Core Module at -73 dBm; with another 868 MHz antenna 8 to 9 dB more both ways (-71 to -74
      dBm, -64 to -68 dBm), so the antenna is in the path. The spike's
      settings match ST's code for the module (the RF switch, the switching regulator, now in the
      spike; the regulator measured the same as the linear one, both ways), and the board matches
      the module's datasheet. `docs/bench-checks.md`, check 4
- [x] A reference (2026-11-19): a second Core Module, 10 cm from the first, both about 20 cm from
      the antenna. The receiver is fine (the same frames 17 to 19 dB below a Core Module at half
      the distance); the RF switch is right, tried in all 8 states (only PC4 high with PC5 low
      sends); sending is 10 dB short of receiving on the same pair (95 against 85 dB).
      `docs/bench-checks.md`, check 4. The antenna-off runs earlier had no measured distance (an
      "about a metre" in the documents was a guess, taken out)
- [ ] The north bridge's transmit power with a calibrated receiver (a spectrum analyser or a
      power meter on its jack through an attenuator): whether the 10 dB are the PA's or the
      SPIRIT1's RSSI scale. 2026-12-18 (T76), another antenna, the same pair both ways at 5 cm:
      7 to 8 dB; and the FIBER about 20 dB short of a Core Module both ways, which points at
      what is plugged into the jack first (`docs/bench-checks.md`, check 4)
- [ ] The receiver's sensitivity against a known signal (the earlier firmware measured a weak
      receiver)
- [x] The results into `docs/bench-checks.md` and `docs/firmware/radio.md` (2026-11-19)

Watch out: by the documents the radio's own whitening has the right polynomial and seed and the
wrong bit order, so it cannot be used as it is. That is read from documents and from a capture
of a related chip, not seen on a SPIRIT1. This radio has no automatic frequency correction, so
the receive filter has to be wide enough for both crystals' error.

- Needs: T2 (the bootloader answers, to write the test firmware); a TOWER Core Module.
- Done when: frames go both ways, and the captures are in the repository.

### T26. The agent's radio service (M5)

State (2026-11-19): started, without hardware, after T25's firmware (built, not run).
`docs/mqtt-api.md` has the radio now ("The radio", a draft): TOWER's own gateway topics and
payloads (its `docs/cli/mqtt-api.md`) under `fiber/radio/`, so a client of TOWER's bridge changes
only its prefix; the node's `stack` (`tower`); the gateway's address chosen once at random and
kept; the nodes in `/var/lib/fiber/radio/nodes.json`, written to a new file and renamed; one
queued value per property in the agent behind the north bridge's one message per node. Found on
the way: the north link has no way to send at once to a node that listens (TOWER's `control`
kind); written down as not yet. The radio service's logic is written and tested
(`agent/src/agent/radio/`: `store` for the nodes file, `values` for TOWER's property values with
`tower-protocol`'s own parse and fixed-point writing, `service` turning each north message,
request and client `set` into effects: publish, send north, save, say; 14 tests). The north link's
task is written too (`agent/src/agent/north.rs`: the port, opened again every 5 s; one message at
a time, sent again after 200 ms, given up after 3 tries; lost after 30 s of silence; a `Hello`
drops what was on its way), with a simulated north bridge (`north::simulate`) and 3 tests. Both are
wired into the agent: the loop takes the north link's events, the `radio.*` requests and the
clients' sets (`radio/nodes/+/set/#`; a retained one cleared and not run), the tick saves the
counters; `fiber agent` makes the radio from `/var/lib/fiber/radio/nodes.json` (a new gateway
address from `/dev/urandom` the first time; a file it cannot read left alone, and no radio),
locks `/dev/ttyAMA3` beside the south bridge's port, and the unit got `fiber/radio` as a state
directory (`ProtectSystem=strict` would refuse it otherwise). A test runs the loop, the service,
the link and the simulated north bridge together. **On the bench:** the agent now holds
`/dev/ttyAMA3`, so `hil/north_flash.py` and the agent fight over it; stop the agent first.
`fiber radio status | config | nodes | pair | watch` is written (`docs/cli.md` first; what each
prints tested). The north bridge's image is built into the program (`just build-fiber` builds
`firmware/north` and passes `FIBER_NORTH_IMAGE`; the three workflows that build the program got
`thumbv7em`), and the agent writes it as it writes the south bridge's: on another image, another
schema, or silence (30 s of the link's), three tries an hour, `firmware.flash` with `north` too.
The north link's task does the writing: it closes the port, runs the flasher off the loop, says
`Flashing`/`Flashed`, and opens the port again; `firmware/north` is published from the north
bridge's `Hello`. **On the bench:** the next release installed writes this firmware over the radio
spike at once (the spike says no `Hello`); the spike's backup is `~/north-backup.bin` and
`target/bench/`. The front panel has the radio (`docs/front-panel.md` first): a fifth page
(the north bridge, the channel, the nodes, the node heard last), "Pair a node" first in the menu,
a pairing window over the pages with its seconds (any press closes it), and a node that paired
with its code in big digits, lit, until a press or 60 s; tested with stored pictures and through
the simulated north bridge. Left on the computer: nothing but the simulator as a command of its
own for the container tests (optional: the tests run it in-process). Left on the bench: all of
"Done when", with one Core Module. Pushed with T25's firmware (`b063459` to `5f863ea`); CI run
44680585087 green in every job (the host workspace, the audit, the arm64 containers, both
firmwares).
At the bench (2026-11-20): release `0.1.0-bench.16` (commit `59d1e49`) goes onto the FIBER, which
ran `0.1.0-bench.15` (no radio service; the north bridge holding the spike's receive image). Its
agent should find the north bridge silent and write the carried firmware within about 30 s, and
write the south bridge's image once more (`0xb79f9cb6`, moved by T25's messages). What happened: the agent
found the spike silent and wrote the north bridge's firmware (24 s), then heard nothing for 30 s
and wrote it again, three times (its limit for an hour). The firmware itself was fine: after a
reset (NRST) it sends its `Hello` at once and a `Status` every 10 s (read in hex on
`/dev/ttyAMA3`), and the agent, restarted, took them (`fiber radio`: channel 0, gateway
`0x122d2543`). Started by the bootloader's `Go` alone (no write), as the agent's flasher starts it,
it sent nothing in 15 s: the bootloader leaves the vector table register at its own table, and the
firmware hung at its first interrupt. Fixed with `cortex-m-rt`'s `set-vtor` in `firmware/north`
(written by hand with `north_flash.py`, then started by `Go` alone: its `Hello` at 0.1 s, a
`Status` at 10.1 s). The south bridge's write failed (`0x00` in place of the bootloader's answer):
the CM4 cannot reach its bootloader again, as after the J-Link's SWD access of 2026-11-19 (T2),
though nothing touched SWD since the last power cycle; a power cycle cleared it then. Then
release `0.1.0-bench.17` (the north bridge's firmware with `set-vtor`, image `0xa18214cc`): the
agent took its `Hello` (`fiber firmware`: running, the one carried), and `fiber firmware flash
north` wrote it in 22 s and had it answering 2 s later. **A TOWER node on a FIBER:** Core Module A
flashed with TOWER's `radio_button` at the pin; `fiber radio pair` and `node pair` on its console
paired it in seconds (`0xdf438142`, code 296641; the node now names the FIBER's gateway
`0x122d2543`), its `Info` named it `button:0`, and its clicks (`button simulate 100`) arrive on
`fiber/radio/nodes/0xdf438142/event/button` with their count and frame counter, at -65 to -68 dBm
(5 of 5 clicks 4 s apart, about 1 s after each press). The node says "time not synced", rightly:
a button never asks for the time (TOWER's `wants_time`). Seen and not yet understood: right after
pairing three clicks did not arrive, and after the node's restart the first click did not; the
north bridge did not hear those frames at all (its `Status`: taken in and passed over unchanged),
and the node sent the held events with its next uplink. A run of 20 clicks, 5 s apart (the agent
running, nothing restarted): all 20 on MQTT, the counts 2 to 21 without a gap, 19 of them 0.33 s
after the press and one 0.63 s after (a second try: 200 ms of waiting for the acknowledgement and
the backoff). So 19 of 20 at the first try, short of M5's 99 %. A suspect in the north bridge: a
frame still arriving when a 100 ms receive slice ends is dropped (the receive is cut off at the
deadline and the radio starts listening again), about 17 ms of every 100 for a frame this long.
The north bridge's `Status` also says 43 frames passed over in 584 s, not yet explained. The
front panel on a FIBER: the node removed (`radio.node_remove`) and paired again, code 000898; the
maintainer saw the code in big digits on the display. A power cycle (09:19): the north bridge's firmware
started from power-on and answered, the radio came up with the node kept; the south bridge's
bootloader answered again (`fiber firmware chip south`: 0x453, option bytes `0xfefffeaa`,
protection off), and the agent, its three tries for the image cleared by hand, wrote
`0xb79f9cb6`. Both bridges then ran the images the agent carries. With T25's fix for frames cut off at a
slice's end (release `0.1.0-bench.18`): 40 of 40 clicks at the first try, and a click right after
each of three restarts of the node arrived too (T25). A `set`: `false` on
`fiber/radio/nodes/0xdf438142/set/led` showed `queued: 1`; at the node's next click the north
bridge sent it 0.1 s after the uplink (`queued: 0`), and 1.2 s later the node reported its
settings with `state/led` `false` (its console: `led = off`). The node's counter across a restart
of the north bridge: after the power cycle the agent handed it back (`NodeAdd`) and the node's
frames went on being taken in. A second node: Core Module B (the maintainer agreed to reflash it)
with `radio_button` at the pin, paired as `0xc58d0464`, named `button:1`, code 607653. 30 clicks
alternating the two nodes, 5 s apart: 15 of 15 from each at the first try (0.33 to 0.35 s after
the press), the counts of each without a gap. Left on the bench for T26: a replay sent on air (no
radio on the bench can, T27).
2026-11-21, without the bench: the north bridge's counts on MQTT, with frames passed over split by
why (the 43 passed over in 584 s on the bench are not explained; a repeated frame also tells of an
acknowledgement the node missed). The link's `Status` changes, so its schema tag does too, and the
agent will write the north bridge at the next bench. Done the same day: the docs first
(`north-link.md`: `Status` carries `frames`, six counts; `mqtt-api.md`: `radio/status` gets `north`
with the uptime, the duty cycle left and the frames; `cli.md`: a `Frames` line); the gateway counts
each frame by what became of it (`Frames`: taken in, repeated, replayed, not authentic, from an
unknown node, not for us; a keyed join in none), its tests check each reason; the link's tag moved
from `0xa5bc` to `0xeef8` (pinned by its test); the firmware fills it (image 64 152 bytes,
`0xf4eb0176`; the south bridge's image did not move, `0xb79f9cb6`); the agent keeps the last
`Status` and publishes `radio/status` again when the frames or `can_send` change (not for the
uptime alone), clears it on a `Hello` and when the north bridge is lost; `fiber radio status` prints
`Frames      21 taken in, 1 repeated, 42 not for us, in 9 min`. `just check` passes. On the FIBER
(2026-11-21, bench.20): after 20 clicks of the two nodes, `radio/status` said 21 taken in and none
passed over of any kind in 80 s, and `fiber radio status` printed the `Frames` line. The 43 passed
over on 2026-11-19 were most likely Core Module B's frames to the gateway its own application was
paired to then (now it is the FIBER's node): not shown, as nothing on the bench sends a foreign
frame now.

- [x] `docs/mqtt-api.md` first: `radio/status` (the personality, the band, the channel, the
      pinned TOWER revision and its schema tag), `radio/pairing`, `radio/nodes/{addr}` with
      `state/{prop}`, `event/{prop}` and `set/{prop}`, and the methods `radio.config`,
      `radio.node_add`, `radio.node_remove`, `radio.node_rename`, `radio.pairing_open`,
      `radio.pairing_cancel`. Every node says which stack it belongs to, so that LoRa later adds
      nodes and not a second tree
- [x] The nodes in `/var/lib/fiber/radio/`: the gateway's address, and for each node its
      address, key, name, kind and the last counter seen. Written so that a power cut cannot
      tear it (a new file, synced, renamed)
- [x] The agent's own transmit-counter watermark; the counter starts from the higher of this and
      the north bridge's own, so that a FIBER restored from a copy of its disk cannot use an
      encryption nonce twice (D8)
- [x] Node messages read with `tower-protocol` (its schema tag checked first) and turned into
      topics by its property tables
- [x] Pairing: opened from the command line, from MQTT or from the menu, for 60 s; the six-digit
      code on the LCD and in `radio/pairing`
- [x] The north bridge's image built into the program, and flashed by the agent as the south
      bridge's is (T17)
- [x] `fiber radio status | config | nodes | pair | watch`
- [x] The north bridge as a simulator, as the south bridge's (`agent/src/agent/simulator.rs`),
      speaking `docs/firmware/north-link.md` (moved here from T25): `north::simulate`, run
      in-process by the tests (a pseudo-terminal command for the containers, as the south's, is
      not needed so far)
- [x] Tests against the north bridge simulator
- [x] The north bridge's counts on MQTT, a frame passed over by why (2026-11-21): `docs/` first
      (`north-link.md` `Status`, `mqtt-api.md` `radio/status`, `cli.md`); the gateway counts
      frames not for it, from unknown nodes, not authentic, repeated (the node missed the
      acknowledgement) and replayed; the link's `Status` carries them; `radio/status` gets a
      `north` object when they change, and `fiber radio status` a line; tests

- Needs: T17, T25, T47; T21 for the code on the LCD.
- Done when: the lines under "M5" hold with one Core Module.

### T27. Keeping the two radio stacks together (M5)

State (2026-11-20): started, without hardware (the maintainer at home), after T31's flow. The pin
(`cb3b25c`) is TOWER's newest commit on `main` today, so there is no drift to report yet; what can
be done now is the procedure, the tool that makes the report, and a check that keeps its list
true. The list of TOWER files written again here, read from our code's own references: the
frame (`firmware/src/radio/frame.rs`), the net and pairing (`firmware/src/radio/net/mod.rs`,
`pairing.rs`), the gateway app's delivery (`firmware/apps/radio_gateway.rs`), the radio's
settings (`firmware/src/radio/config.rs`), the captured frames (`firmware/examples/
net_confirmed.rs`), TOWER's radio guide (`docs/firmware/radio.md`), and the bridge's MQTT API
that the agent mirrors (`docs/cli/mqtt-api.md`, `cli/src/gateway/topics.rs`, `payload.rs`).
Not written here, so only their size of change is shown: AFA, FHSS and bulk (`net/afa.rs`,
`fhss.rs`, `bulk.rs`; off unless an app turns them on, and no app does), the four pinned crates
(compiled in; the tests hold them), the toolchain. Cargo's checkout of the pin holds TOWER's whole
tree, so `just check` can look at it with nothing more to fetch.
Done the same day, on the computer: `docs/firmware/radio-compat.md` (the table of what is written
again and where, moving the pin in 7 steps, the report, the bench run); `just tower-drift <rev>`,
run against TOWER's `main` (the pin itself: every file unchanged, each section says so) and
against an older revision (the diffs in full, a file not there yet flagged as gone, the commits
in between, the crates by size), and a revision TOWER does not have refused; `just check-north`
now fails, with its own message, when a watched file is not at the pin, when the page does not
name one, and when our radio code names a TOWER file the list leaves out (each made to fail once
on purpose). AGENTS.md, `docs/architecture.md`, the docs index and the pin's comment point at the
page. Found on the way: a TOWER node repeats a frame whose acknowledgement it missed byte for
byte and counts none of its tries, so the share acknowledged at the first try is counted on air,
by a second Core Module listening (`radio_beacon` as the gateway, as in T22): the bench's two
Core Modules do it as one node and one listener; and no TOWER example sends a captured frame
again, so a replay on air is not part of the bench run (the refusal is tested on the computer;
the bench shows each node's counter going on across each restart). The agent never sends
`ListNodes`, so the north bridge's counters are not seen from outside. Left: the bench run's
script in `hil/` and the bench run itself (two Core Modules flashed from the pin; flashing Core
Module B, which runs the maintainer's own app, needs the maintainer's yes), the 24-hour run, and
the first real move of the pin.
2026-11-20, at the bench: the bench run done by hand (T25, T26): two Core Modules at the pin
paired, 40 of 40 and then 15 and 15 clicks at the first try, a `set`, counters across restarts and
a power cycle. Measured without a listener: on the bench every event came 0.33 to 0.35 s after its
press (the `tower exec` and the radio), and the one second try seen came 0.63 s after, so the delay
tells a second try apart; both Core Modules are nodes. Next: that run as a script in `hil/`, which
the 24-hour run then uses; the maintainer will say when the bench is free for a day.
Done the same day: `hil/tower_bench.py` (Python's standard library; `tower exec` for the nodes,
`ssh` for the FIBER's MQTT; the FIBER's clock against the computer's measured over SSH, the
reply with the shortest round trip). Its self-test caught the first draft taking the median
delay as the usual one (with few clicks, or many second tries, it falls between the two); it
takes the shortest. A click is timed by the node's answer to the command, not the start of
`tower`, whose start-up varies by tenths of a second (that once made a first try look like a
second): the delay from the click to its event on the FIBER is then 0.08 s. On the FIBER: 20
clicks of the two nodes in turn, all at the first try; `set` (`led` false and back, each
reported); two restarts of a node, each next click at the first try (the count starting again at
1 is a restart, not a gap); `soak` for 3 minutes, 17 and 17 at the first try, with its progress
lines. Commit `805d151`, CI run 44893781912 green. Left: the 24-hour run (`soak --hours 24
--every 60`), when the bench is free for a day, and a replay on air.

TOWER promises nothing about its radio between two revisions, and its nodes cannot be updated
over the air. So a FIBER works with TOWER nodes built from the pinned revision, and this task
makes moving the pin a procedure and not an adventure.

- [x] `docs/firmware/radio-compat.md`: what is written again here and from which TOWER file,
      moving the pin step by step (AGENTS.md, "The TOWER pin"), the drift report, and the bench
      run: what is done, what is measured, what passes
- [x] `just tower-drift <rev>`: the drift report between the pin and a revision of TOWER, for a
      person to read: the commits, the watched files in full, the rest by size. Needs the
      internet; not part of `just check`
- [x] The list kept true by `just check-north`: every watched file exists at the pin, every TOWER
      file our radio code names is watched, and the document lists each
- [x] The bench run by hand (2026-11-20, see T25 and T26): two Core Modules flashed from the pin;
      pairing; their clicks on MQTT; a `set`; the first try; the counters across restarts
- [x] The bench run as a script, `hil/tower_bench.py`, run from the computer the Core Modules
      are plugged into: clicks through each node's console (`tower exec`), what arrives read on
      the FIBER's MQTT over SSH; the share at the first try from each event's delay after its
      press (a second try comes 200 ms or more later), the counts without a gap, a `set`, a
      restart of each side; its arithmetic in a `--self-test` that `just check-hil` runs
- [x] The bench run with the script (2026-11-20): `clicks`, `set`, `restarts`, a short `soak`
- [x] A pairing while the other node clicks: its events held up by the handshake arrive late,
      none lost (T48's fix 1). Tried 2026-11-23 on the FIBER written with the fixed 1.0.0 image
      (gateway `0x04b900c5`): node A clicked 40 times, one every 2 s, while node B paired
      (15:17:05 to 15:17:11, code 244682): 38 events, counts 12 and 13 never came, one a second
      try (0.65 s). The agent's link held (it logged only the pairing), so T48's fix 1 holds; the
      two were lost on the air: the north bridge serves one handshake at a time, up to 5 s (its
      `WATCHDOG_US` comment), and a node repeats an unacknowledged frame only a few times, a few
      hundred ms apart. D30: fixed in the firmware (T53), then tried again. 2026-12-16: T53 found
      the loss was the whole window, not the handshake alone, and its fix is written (not on a
      FIBER yet). Then both nodes, 20 clicks: all at the first try (0.07
      and 0.08 s); a `set` to node B both ways. 2026-12-18 with T53's firmware (T76): 18
      pairings, nothing lost in a window or a handshake; 3 of 360 clicks at one a second lost
      in the new node's first uplinks right after it pairs, which is the air (T53)
- [ ] A replay sent on air, if a radio that can send a captured frame turns up
- [x] The 24-hour run, with what it found. 18 hours at the maintainer's word (2026-11-23: "should
      be enough instead of 24 h"). Started 2026-11-23 at 22:25 on `fiber-dc9cb4a8` (1.0.1,
      gateway `0x11398c09`): `hil/tower_bench.py soak fiber@10.0.0.108 /dev/cu.usbserial-1120
      /dev/cu.usbserial-1140 --hours 18 --every 60`, under `caffeinate -i`, its log in
      `target/bench/soak-2026-11-23.log` on the maintainer's computer. Before it, with the antenna
      put back on: 20 of 20 at the first try, node A at -66 dBm and node B at -83 dBm. The second
      unit (`fiber-19cb4010`) stayed on the network, no node paired with it. **Its count was lost:**
      the script read the events through one long SSH session, which was reset from the computer's
      side at 22:51 (the FIBER logged "Connection reset by peer"), and it never reconnected; it
      clicked on for 10 hours and counted nothing after 11 of 11 (A) and 9 of 10 (B). The FIBER
      ran the whole night without a restart, both nodes still heard in the morning. Fixed in the
      script (2026-11-24): the events kept in a file on the FIBER (`mosquitto_sub` under `nohup`)
      and fetched as it grows, SSH with keepalives and tries again, a hung `tower` call not counted
      as a click; its self-test covers a line cut between two fetches; on the FIBER: 10 of 10 events
      (one second try), `set` both ways, nothing left behind. Then 9 hours at the maintainer's word
      (2026-11-24, in place of 18): started 2026-11-24 at 08:54 (a start at 08:34 was stopped after
      20 minutes: its first fetch failed, "No route to host", and the script's last fetch tried
      once and then removed the FIBER's file, so a blip at the end would have lost it all; now the
      last fetch tries for up to 10 minutes and the file stays if it fails), the same nodes and FIBER,
      `--hours 9 --every 60 --events target/bench/soak-2026-11-24-events.log`, its progress in
      `target/bench/soak-2026-11-24.log`, the events on the FIBER in `/tmp/tower-bench-*.log`.
      On the way: from 09:24 to 10:55 every fetch failed (the first SSH after 10 quiet minutes;
      the progress line's next SSH, 5 s later, got through: D31), and at 11:05 the fetch took up
      every event of those 90 minutes. Both Core Modules unplugged by the maintainer for a moment
      at about 11:51: each node's count started again at 1, its counter moved on, and its first
      click after it was taken at once. At 11:46: 85 clicks and 85 events of each node.
      **The result (ended 17:54):** no event lost. Node B (`0xc58d0464`): 268 clicks, 268 events,
      266 at the first try (99.3 %), usually 0.06 s after the click, two second tries (0.43 and
      0.37 s). Node A (`0xdf438142`): 268 clicks, 268 events, 259 at the first try (96.6 %),
      usually 0.04 s, nine second tries (0.19 to 0.45 s), most of them in the afternoon. No gap
      in either count; the only restarts were the unplugging. The script says FAILED, by M5's
      99 % at the first try, for node A alone, though A had the stronger signal (-57 to -67 dBm,
      B -68 to -83 dBm). 12 fetches failed (Wi-Fi), every event taken up later; no click unsent;
      the recorder and its file gone from the FIBER at the end. The FIBER up since 2026-11-23
      22:16, the agent never restarted (`NRestarts=0`), the north bridge on 1.0.1's image
      throughout. Left for M5: why node A needs a second try about 3 times in 100 (its own
      receiver, the acknowledgement's timing, or the air), and its 99 %
- [ ] The procedure used once, for real, on the next move of the pin

- Needs: T26.
- Done when: the bench run and the 24 hours pass, and their results are written down.

### T77. Where the FIBER's radio loses 20 dB against a Core Module (M5)

State (2026-12-27): **`JP16` is soldered turned by 180 degrees, by both of its marks**, the notch
and the slit; not measured yet, and not yet shown to be the 20 dB. The maintainer's first photo of
the jack against Molex's drawing SD-73412-011: Molex moved the notch without a new part number. Up
to revision C18 (2021-04-06) the notch is on the signal's side and the other three corners are
square; from revision D (2022-07-20, "updated for new mold", PCN 511407) it is on the side away from
the signal and the other three are round (R 0.2 mm). The photo shows round corners, so the new mold,
and the notch on R63's side: the signal's tab is then on the ground pad, and R63 on the shell. The
second photo shows the slit in the gold ring, which is on the signal's side in both molds: it is on
the side away from R63. In the tape both molds lie the same way (the signal to the sprocket holes),
so a machine that goes by the tape puts both right; a hand, or a check, that goes by the notch drawn
in the EAGLE library (the old one) turns the new one. The maintainer remembers the same from
CHESTER-U1. Next: a quick look with the meter, the jack turned, and T76's levels measured again.
The maintainer on 2026-12-30: no radio tests on this unit before the jack is turned.

2026-12-18, 11:50: started. The maintainer has put a completely different antenna on
the north bridge's jack (the "Antenna" answer, 11:45). The FIBER's side with it: A (20 cm) -56 to
-57 dBm, B (5 cm) -57 dBm, 9 uplinks each: about 7 dB better than the antenna of T76, still
about 12 dB under the -45 dBm a Core Module gets from the other. Both ways with node B as
TOWER's sniffer (30 clicks of A, all 35 of A's uplinks and their acknowledgements heard; B back
on `radio_button` after, paired, both nodes -56 to -57 dBm at the FIBER): the FIBER's +14 dBm at
B's place -63 to -64 dBm (was -69), A's uplinks there -42 dBm (was -45: something on the bench
moved with the swap). So the new antenna gives 5 to 7 dB both ways, and the FIBER stays about 15
dB short receiving (-57 against -42) and over 20 dB sending, 9 dB short of its receiving. Two
quite different antennas leave a large fixed loss: what they share comes next (the lead from
JP16, the jack, the module). The maintainer: the lead was changed with the antenna ("New pigtail
and antenna"), so neither lead nor antenna is shared. Left: the jack, the board, the module, or
the comparison itself: the two Core Modules lie side by side, their antennas parallel, and the
FIBER's antenna may stand across them; crossed antennas alone can cost 10 to 20 dB. Next: the
FIBER's antenna laid parallel to the Core Modules', the FIBER's side read again (no flash); the
maintainer could not move it then (2026-12-18), so it waits for the bench.

2026-12-23: the radio's settings read again against ST's sources, at the desk (the maintainer
asked; no hardware at hand). **Nothing in the firmware explains the loss.** ST's own truth table
for the module's switch (UM3127, table 8) and ST's HAL are what `firmware/north/src/radio.rs`
drives; the low-power PA's values are RM0453's table 35 for +14 dBm; the PA's supply and bias are
wired as DS14084's low output power configuration (figure 13). The bench agrees: of the 8 switch
states only this one sends, the PA's steps come out right, and receiving loses 9 dB less than
sending, so its path is not the wrong one either (the receive state itself was never swept).
Four things ST asks for are missing, none of them a matter of level: T78. The jack: `JP16`'s pads
are Molex's (the signal faces R63; which side the notch belongs on depends on the mold, see the
state above), but the signal's pad and the ground pad
across from it are the same size, so a jack soldered turned by 180 degrees looks right, puts the
antenna's pin on ground and the radio's line on the shell, and would lose about the same both
ways with any antenna. Not known whether it is so on this unit. The same day, the whole path in the
FIBER-R2 rev 2.1 schematic and board files: no RF switch and no part but R63 (0 Ω, fitted in every
variant) outside the module; PC3 and PC5 have no pad and `SW_CTL` (PC4) is on no net, so nothing on
the board can move the switch; the supply is a regulator of its own (U28, 3.3 V). The line is 6 mm
long over ground, and its impedance costs about 0.1 dB at worst (calculated). So the design does
not lose the 20 dB; a fault of this unit can. Next: the look at `JP16` below.

T76 (2026-12-18) measured, with a sub-GHz antenna on the north bridge's jack: a Core Module 5 cm
from it heard at -63 to -64 dBm and hearing the FIBER's +14 dBm at -69 dBm, while a Core Module
hears another, several times farther away, at -45 dBm. About 19 dB short receiving and 26 dB
sending. Unplugging the antenna costs only 10 to 14 dB, and 5 cm and 20 cm read the same. The
board's path is short and plain (the module's `ANT` through R63, 0 Ω, to JP16; C56 and C57 not
fitted), so what is plugged into JP16 comes first. Nothing is lost on the bench for it (over 50
dB in hand there), but in a building 20 dB is several times less range than a Core Module or the
Radio Dongle gets.

- [ ] What is plugged into JP16, looked at (the maintainer's hands): the lead's and the
      antenna's connectors (SMA against RP-SMA: a pin must meet a socket, or nothing but the
      shield connects), the antenna's band (868 MHz), the micro-coax plug pressed fully on
- [x] Another antenna on the same jack, and the levels both ways again as in T76 (node B as
      TOWER's sniffer at 5 cm, node A clicking): 2026-12-18, the maintainer's "completely
      different antenna": 5 to 7 dB better both ways, still about 15 dB short receiving and over
      20 dB sending against a Core Module (the state above)
- [x] The lead between JP16 and the antenna: which one, and another tried (2026-12-18: changed
      with the antenna; the loss stays, so it is not the lead)
- [x] The firmware's radio settings and the module's wiring read again against ST's sources (the
      desk, no hardware; asked for on 2026-12-23): they match (the state above); what ST asks for
      besides is T78
- [x] The notch's side, from Molex's drawing in three revisions (C14, C18 and D, the Wayback
      Machine) and the maintainer's photo (2026-12-27): the state above
- [ ] `JP16` with a meter, the FIBER off and the antenna unplugged: the centre pin to the shell.
      Open: the jack is right, and the loss is elsewhere. About 0 Ω: turned, or the module's own
      filter has a path to ground; R63 off, and measured again: still about 0 Ω is turned, open is
      right. The centre pin to R63 says nothing: a turned jack reads 0 Ω there too, through ground
- [x] The slit in the gold ring, on the signal's side in both molds, so it belongs on R63's side:
      it is on the other side (the maintainer's second photo, 2026-12-27)
- [ ] The jack turned (the new mold's notch away from R63) or a new one, R63 back,
      and T76's levels measured again both ways
- [ ] Every FIBER built so far looked at, by the slit and not by the notch (the maintainer asked a
      colleague for it on 2026-12-27): how many are turned, written here
- [ ] The PA's supply with an oscilloscope, no RF equipment needed: TP87 (`VDDPA`, `VDDRF1V55`)
      about 1.55 V while the radio works, TP91 (`VR_PA`, `BIAS_LP`) up to 1.35 V while it sends
      (RM0453, "Transmitter low output power")
- [ ] The antennas' orientation: the FIBER's antenna parallel to the Core Modules' against
      across them, before anything on the board is suspected
- [ ] If the 20 dB stay: the module's `ANT` pad and R63 looked at under a microscope, and a
      second FIBER measured the same way
- [ ] T22's calibrated measurement on the jack: the north bridge's power at +14 dBm, and its
      receiver against a known signal (the 7 to 8 dB between sending and receiving)
- [ ] The result in `docs/bench-checks.md` (check 4) and, if it is the board's, in
      `docs/hardware.md`

- Needs: the bench, the maintainer's hands; for the calibrated step, a spectrum analyser or a
  power meter.
- Done when: the FIBER's link to a Core Module is about as good as a Core Module's at the same
  distance, or where the 20 dB go is known and written down.

### T79. The components' versions of 2026-12-24, and a review of the roles that install them (M1)

State (2026-12-24): started at the maintainer's word ("review the code and update components").
Written: the three versions, the role, the converge test's checks, the rollback's
text, the documents. Every part of `just check`, `just lint-ansible` and `just check-converge` pass.
Tried in a container (below). Committed and pushed on 2026-12-24 at the maintainer's word (`3fe713d`),
CI green (51559340495). Waits for a FIBER with the card.

What is newest on 2026-12-24, beside what `provision/ansible/versions.yml` pins:

- **Node-RED:** 5.0.10 pinned, 5.0.12 newest (2026-12-18). 5.0.11 closes many holes (prototype
  pollution, symlinks out of a project, the login's rate limit, the editor's origin check).
- **The dashboard:** 1.34.1 pinned, 1.41.0 newest (2026-12-18). By the rule it was picked with (the
  newest that is at least 14 days old): 1.39.0 (2026-12-07).
- **The concentrator daemon:** 4.7.1 pinned, 4.7.2 newest (2026-12-11): it now counts the preamble
  in a downlink's time on the air. Its build changed too: is the program still static?
- **Nothing to move:** Node.js 24 (still an LTS; the package source gives 24.24.0), ChirpStack 4
  (4.20.2) and the Gateway Bridge (4.1.2): only the major is pinned; Mosquitto and Ansible are
  Debian's.

Found in the review: when the daemon's version or settings change, nothing restarts a daemon that
runs, so a FIBER with a RAK5146 card stays on the old one until its next start. And the converge
test's update goes between two releases with the same versions, so a component moved by an update
was never tried. The pins have not moved since 1.0.0, so the next release is the first that moves a
component on a FIBER. A rollback said that packages from other sources are not put back, but the
roles install the version their release pins, so Node-RED and its dashboard do go back.

Tried on 2026-12-24 in the converge test's image, by hand, with the published 1.2.1 (Mosquitto,
Node-RED, ChirpStack), the examples' flows deployed into it, and a made-up card (udev on a `tty9`,
stand-ins for the daemon and the forwarder):

- **The update** (`fiber platform update`): "node-red: up, 5 changes", "chirpstack: up, 4 changes".
  Node-RED 5.0.12 and the dashboard 1.39.0 run, with the same 41 nodes, `settings.js` and login;
  ChirpStack's key and secret the same. A second apply changes nothing, also after the new Node-RED
  wrote `flows.json` itself (0600 now, 0644 before).
- **The daemon:** the old one stopped, the new one started 1 s later, the forwarder 3 s after that,
  when the socket was there; no early start. With the new task taken out, the unit changed and the
  old daemon ran on.
- **The rollback** to 1.2.1: Node-RED 5.0.10 and the dashboard 1.34.1 again; forward again: the new
  ones. With the network gone the rollback ends with 20 ("node-red: failed: non-zero return code",
  which does not say why), Node-RED runs on as 5.0.12, and the apply tries again by
  itself: with the network back it ended with 5.0.10.
- **Left as it is:** the roles of 1.2.1 do not have the fix, so after a rollback to 1.2.1 the newer
  daemon runs until the next start.

- [x] The three versions in `versions.yml`, the dashboard's integrity and the daemon's sha256 from
      the files themselves (2026-12-24; both daemons are static and run in a bare Debian)
- [x] The `chirpstack` role: a daemon that runs is stopped and started again when its version or its
      settings change, the forwarder after it as at the start (T72) (2026-12-24, with a made-up card)
- [x] The converge test reads the versions from `versions.yml` in place of a copy of its own, and
      checks Node-RED's too
- [x] `just lint-ansible` and `just check-converge` (2026-12-24, every step; run before the
      rollback's text and the size in `components.yaml` changed, which the host's tests cover)
- [x] By hand in the converge test's container: the published 1.2.1 with Mosquitto, Node-RED and
      ChirpStack, then an update to this one: the new versions run, the flows and the login stay, a
      second apply changes nothing; the daemon's restart with a made-up card
- [x] In the same container a rollback, and what `fiber platform rollback`, `docs/cli.md` and
      `docs/provisioning.md` say about it
- [x] `docs/provisioning.md` ("Sources"); the size in `components.yaml`: Node-RED 5.0.12 takes
      132 MB installed, 5.0.10 took 123 (a clean install of each in a container; 123 also on a FIBER
      in T12), so the component goes from 490 to 499 MB; the dashboard and the downloads as before
- [x] On a FIBER with a RAK5146 card (2026-12-29, T81's session): the update from 1.2.1, everything kept,
      the card's gateway back on the daemon 4.7.2, frames of devices nearby heard, one test frame sent
- [ ] An uplink and a downlink of a LoRaWAN device of ours (none was at hand; 1.3.0 does not wait for it, the
      maintainer on 2026-12-30)

- Needs: a FIBER with the card for the last step.
- Done when: a FIBER on 1.2.1 updated to these versions has every component up, its flows and its
  login as before, and the card's gateway running on the new daemon.

### T84. An update whose download is slow or cut (M1)

State (2026-12-30): started; the maintainer wants the cut install put right before 1.3.0, the display and
the time limit in a later release. The first form (a mark, `fiber-installed`) is written; the converge test,
`just check` and the first start of an image with it passed. On the FIBER, over Ethernet: back to 1.2.1 from
GitHub in 3 min 56 s, the update to `1.3.0-bench.2` in 4 min 3 s, everything kept, a second apply changed
nothing, and the RAK5146's daemon was started again on its new version by the update itself (T79's fix; 1.2.1
leaves the old one running until a restart). Then an install cut off on purpose
(`target/t81/session/cut.sh`: an immediate restart, without a sync, once `package.json` says 5.0.12 and the
mark is not there): the apply went on by itself and put Node-RED right in 4 minutes, but the test showed two
more gaps (below). Written for them: the role, its cases in the converge test, the documents. The bench
build `1.3.0-bench.3` and its image are made (`target/t81/bench3/`), and that image's first start passed.
On the FIBER the update from 1.2.1 to `bench.3` was cut off while the dashboard installed: 245 files empty
and 263 missing or wrong after it; the apply went on by itself, and all 8,090 files were as before, a node
of the owner's too (`left.sh` and `whole.sh` in `target/t81/session/`, what they said in `23-` and `24-`).
The FIBER is tidied (since the release it runs the published 1.3.0). The converge test (12 min 19 s) and `just check` passed with it; two
runs of the converge test before that failed at the new case, as they ran the release in `dist/` from before
the change (`just --no-deps check-converge` does not make it again), so the test finds the gap the first
form left. Committed on 2026-12-30 (`42741a4`), out with 1.3.0. The maintainer
the same day, after the release: the two steps still open come now, before FIBER Setup names a release; they go
out with the next version. Found first, in a container with a throttled registry (`target/t84/`): npm takes
the old version away before it downloads the new one; on SIGTERM it does not end within 60 s, as it waits for
its downloads; killed, it leaves Node-RED without its command. So a time limit alone would do harm. The plan:
everything is downloaded and unpacked beside the version in use, and swapped only when it is whole; the limit
is on that. A killed
download goes on at the next try from npm's cache (tried: 197 packages in the first 40 s, 282 after the
second try). Written: the documents, the program (`agent/src/platform/ansible.rs` reads
Ansible's output as it comes; the display's page *Applying*, `status`, `apply`), the role. `just check`, an
image from the bench build and its first start passed. On the FIBER with bench builds from this Mac
(`target/t84/releases/`; the FIBER's internet held back with `slow.sh` in `target/t81/session/`, off again): the
steps below. It runs the published 1.3.1 now, tidied; 6 of 6 clicks came from each node after it. Two mistakes the
tests found, put right: a command killed at its limit ends with -9 for Ansible, not 137; and the daemon's
archive, there already, was called a download because its check took over 2 s. The converge test with
the new cases passed. The maintainer the same day: commit and
push, and the release is 1.3.1 (T85, published that day); it does not wait for a look at the display. Nobody has looked at the page
on the FIBER's display yet, only at its picture in the tests: that is all that is left here.

Found in T81's session on 2026-12-29. 1.3.0 is the first release that moves Node-RED on a FIBER in use, so
the first where this can happen after the first start.

- **A cut install can pass for a whole one.** The `node_red` role looks at the version in `package.json`
  alone. npm killed at the moment that file appeared (a container, 5.0.10 to 5.0.12): the file says
  5.0.12, 61 packages are missing or wrong, there is no `node-red` command. The role would then skip the
  install at every apply, and Node-RED stays down until somebody repairs it by hand. A power cut or a
  `RESET` is enough. On the FIBER the cut came earlier, before `package.json`, and the role put it right.
- **A power cut also empties files.** What npm wrote in its last seconds is not on the disk yet: after the cut
  on the FIBER 2,958 of Node-RED's 3,991 files had 0 bytes, `package.json` too. For Node-RED npm unpacks
  every package again: the result was the same as a clean install, 10,594 files, and so in three tries with
  emptied files. For the dashboard it looks at the versions only and leaves the empty files; the mark would
  then call it whole. The concentrator daemon's program has the same gap: a file that is there counts as
  unpacked. `install.sh` has not: it syncs before a release gets its name.
- **A slow download looks like a FIBER that hangs.** At a few KB/s, step 5 of 6 stood on the display for
  almost 3 hours; nothing says that it is the download, and the address is not to be seen. Node-RED is
  down from the moment npm starts to unpack.

- [x] The role takes Node-RED for installed only when npm has finished: a mark of ours in the package's
      directory, `fiber-installed` with the version, written after npm and a `sync`; the same for the
      dashboard. npm was cut at 15 moments of its run for Node-RED: 7 left the new version in
      `package.json` with packages missing, from 78 % of the run on; at 10 for the dashboard: 4 left the
      new version, 3 of them with files missing. The mark was gone in each of these, and running npm
      again repaired all 25, the same as a clean install file by file (2026-12-30)
- [x] A test of it in the converge test: `node-red` and a package taken away, `package.json` left, an apply
      repairs it, the dashboard too, and the next one changes nothing (2026-12-30)
- [x] On a FIBER: the update from 1.2.1, and Node-RED's install cut off on purpose put right by the next apply
      (2026-12-30, `1.3.0-bench.2`)
- [x] Emptied files: after a cut everything npm installed in `/var/lib/node-red` is taken away and installed
      again (tried in a copy on the FIBER: 0 of 8,079 files differ, a node of the owner's comes back too), but
      not after a download that only failed (tried there too, twice: npm put back every file); the daemon's
      program compared with its archive; both in the converge test (2026-12-30)
- [x] On a FIBER: the update from 1.2.1 cut off while the dashboard installs, put right by the next apply
      (2026-12-30, `1.3.0-bench.3`)
- [x] Node-RED and the dashboard downloaded beside the version in use, which runs on meanwhile; that download
      limited in time, so that an apply ends, says which download failed, and tries again with what it has
      (2026-12-30). On the FIBER at 1 Mbit/s: Node-RED 9 min 30 s, the dashboard after it, the whole apply
      20 min 20 s, and Node-RED did not answer for the 3 s of its restart only (asked every second, 1,112
      answers). At 4 Mbit/s with the limit cut from 1 hour to 90 s: `stopped after 1 min, before it was
      done`, Node-RED untouched; the service's next try had Node-RED in 38 s from the cache and ended `ok`
- [x] The display and `fiber platform status` while a component downloads: that it does, and since when;
      written in `docs/front-panel.md` and `docs/cli.md` first (2026-12-30; on the FIBER `status` and `apply`
      named each download, and the minutes went up)
- [x] The converge test with the new cases: no network, npm stopped in the middle, the next try (2026-12-30;
      all of it passed)
- [ ] The page *Applying* looked at on the FIBER's display during a download

- Done when: an update cut at any moment is put right by the next apply, and a person at the FIBER sees
  that it waits for a download.


### T32. A ready-made image (M7)

State (2026-11-23): every step done. Left for the "Done when": a first start on a network without
the internet, on a FIBER. The bench FIBER's Wi-Fi had the internet; its first start took the
image's way without the network and downloaded nothing, but only the containers ran with no
network at all. (With T12's "NTP blocked".)
Earlier (2026-11-21): started at the maintainer's word ("now I like it"), after weighing it: a first
start without the internet and in about a minute (today 147 MB downloaded and about 6.5 minutes of
installing, on the bench), the bits that were tested on every FIBER (today each installs from the
live package sources at its first start), and room for flashing many; against a file of about
1 GB per release, a build in CI, and an image that ages between releases. Found before any code:
the roles' install steps are not yet image-clean. Node-RED's install writes `settings.js` with the
login (and fails without one), ChirpStack's makes the API's secret (every FIBER of one image would
share it), and Mosquitto's, Node-RED's and the agent's enable their services; and the seed names
only what is on, so on an image a component it leaves out would start as the image left it (Node-RED
without a login). The choices made (written into `docs/provisioning.md` first): the base is the
Raspberry Pi OS Lite that FIBER Setup pins; built natively in a chroot on CI's arm64 runner; the
release unpacked into it and every component's install step run, nothing turned on, nothing of one
FIBER's in it; FIBER Setup's first start finds the platform there and downloads nothing; published
beside the release's archive.
Done the same day: `docs/provisioning.md` ("The ready-made image", and the role rules: nothing of
one FIBER's in an install step); `docs/cli.md` (`fiber platform image`); the roles image-clean
(Node-RED's `login.yml`, Mosquitto's network login and ChirpStack's API secret with the settings
that hold it moved to the bootstrap steps; the converge test running on them); `fiber platform
image` (`Wanted::Image`; `site.yml` runs a role's install step and then its disable step, the base
its install step only; refused where systemd runs; `SYSTEMD_OFFLINE=1` for Ansible; the mark and
nothing of one FIBER's; three tests). Tried first in a Debian trixie container without systemd,
with `SYSTEMD_OFFLINE=1`: Ansible's systemd module enables, stops and disables a unit, installs
Mosquitto without starting it and turns it off, and runs a restart handler, all without an error
(a warning that the target is offline); no unit is left enabled. Docker Desktop was started on the
maintainer's computer for this. The converge test passed in full with the moved tasks.
`provision/image/build.sh` (with `base.env`, the pin; each partition through a loop device at its
offset, so that it runs the same in a container) and `provision/image/rootfs.sh` (a built image's
root as a tar) are written and pass `shellcheck`; `provision/tests/image-test.sh` checks the first
start in the image's root without a network; `just check-image` runs it all in containers on an
arm64 machine. Its first run, on this computer: the release unpacked and Ansible installed in the
image's chroot, then `fiber platform image`: common, base 5 changes, mosquitto 3, agent 8,
node-red 14, chirpstack 18, the mark written; emptied, shrunk to 3.5 GB uncompressed; the first-start
test next. Split since: `just image RELEASE OUT` and `just image-test DIR`, which `check-image` and
the release workflow's new `image` job both use (the image built from the very files the build job
tried; `publish` waits for it and adds it to `SHA256SUMS`); `docs/release.md` says so. FIBER
Setup's `fiber-install.sh` (not committed there): on the image of the release it names, with
`/opt/fiber/install.sh` of the sha256 it pins, it runs that one and skips the network, the clock and
the download. Its catalog waits for the image's URL, sha256 and size from the first release (D24).
Then: the image built (625 MB compressed, 3.5 GB uncompressed); its first test run stopped at
`docker import -q` (no such flag), and the next found three things a container needs taken away,
each seen one at a time: the image's `/etc/fstab` (its FIBER partitions fail to mount and systemd
stops in its emergency target, "maintenance"), the zram swap (made by `rpi-swap-generator`; its
device never comes, and masking the generated units does not help: the generators are bound to
`/dev/null`), and the first-boot units that wait (`userconfig`, which wants a user made on the
console, and cloud-init's, masked through systemd's arguments as process 1 of a container). Also
the test now waits for systemd before it begins (started too early, its first checks passed on
empty answers, and a file it wrote to `/tmp` vanished under the tmpfs mounted there). With that,
`just image-test` passes: nothing enabled and nothing of one FIBER's in the image, then without a
network the image's installer takes the seed (its release unpacked already, Ansible installed
already) and the apply brings every component up in about 30 s, base and common with nothing to
change (no restart), the seed's login opening Node-RED and Mosquitto's listener for the network
and a wrong one not, ChirpStack's secret and key made. FIBER Setup's first-start script, stamped
with release 0.1.0 and the installer's sha256 and run in a fresh container of the image: it took
the image's way ("its own installer, without the network") and the components came up;
ChirpStack, left out of the seed, stayed installed and off. Commit `1adc23e`, CI run 44912813511
green; FIBER Setup's script as its commit `92f01f5`, on its two unpushed ones. The release
workflow's first dry run (44912834051) built and tried the release but skipped the image job: with
no condition of its own, a job runs only when everything before it succeeded, and on a dry run the
tag gate is skipped (the build job had the guard, the image job not). Given it (`a005aff`); the
second dry run (44913866458) built the image from the very release its build job tried (623 MB
compressed) and its first-start test passed, in 7 minutes; the publish job was skipped, as on every
dry run. D28 answered the same day: FIBER Setup always writes the ready-made image. The documents
say so (`7d5e53d`). Then FIBER Setup's catalog and texts (its values marked as not published until
the first release). Found on the way: about 12 of its texts in each of the five languages speak of
the first start downloading and installing (about 10 minutes, the internet, a restart), the image
step offers Raspberry Pi Imager's cached copy (it never holds this image), and the done page names
Raspberry Pi OS Lite; the first start's times with the image are not measured on a FIBER, so the
texts take `docs/provisioning.md`'s "about a minute" until the bench measures them.
Done that evening in FIBER Setup, as its commit `6f101b3` (local, its fourth unpushed one, pushed
with the first release as T12 says): `FIBER_IMAGE` in place of `RASPIOS_LITE`, with the dry run's
image (sha256 `e13658b3...`, 652 539 084 bytes) and a test that it names `FIBER_PLATFORM`'s
release; `FIBER_PLATFORM` moved to the same dry run's installer (`8852632b...`), since the
first-start script runs the image's own installer only with the sha256 it pins; the copy of
`components.yaml` from a005aff; Raspberry Pi Imager's cache no longer looked at (it never holds this
image); the texts in five languages without the download, the 10 minutes and "a plain Raspberry Pi
OS"; the picker's download sizes gone; the image step's second card with a power icon in place of
the download one; the command line's help; the README. Checked: `cargo test` (105), clippy, `npm
run check`, `npm test` (26); the views in the browser preview (Chrome headless through
`playwright-core`) in English and Czech: the welcome, the image step with components and with none,
the settings with none ticked. With the dry run's image put into a cache of its own,
`fiber-setup-cli image` took it as the official image without a download and unpacked it (3.69 GB);
`flash --to-file` with the agent and Node-RED wrote it, and its boot partition holds the seed and
`fiber-install.sh` pinning `8852632b...`; the kernel command line keeps Raspberry Pi OS's `resize`,
so the root file system still grows to the eMMC at the first start. That written image's root was
imported into Docker as `fiber-setup-trial`, then Docker Desktop stopped, with the disk of this
computer at 99 % (13 GB free). Later that evening Docker ran again and still held the image, and
its first start was tried in a container as `just image-test` starts one (systemd, no network,
cloud-init masked), with what cloud-init's `runcmd` runs, `fiber-install.sh --start`: the image's
`/opt/fiber/install.sh` is `8852632b...`; the script took "the ready-made image of the FIBER
platform 0.1.0: its own installer, without the network"; the installer found its release unpacked
and Ansible there, took the seed and removed it from the boot partition; the apply took 19 s
(common and base nothing changed, Mosquitto 2 changes, the agent 5, Node-RED 4), "fiber-install
result: OK"; the three services active and enabled, ChirpStack (not ticked) left alone; Node-RED
takes the password typed into FIBER Setup (`/auth/token`, 200) and refuses another (403); `fiber
status` shows the agent online. The container, the Docker image and the scratch copies removed
since. Next: nothing more here before the first release (D24) and a FIBER.

- [x] `docs/provisioning.md` first: "The ready-made image": what is in it and what is not, how it
      is built, the first start on it, where it is published, its size
- [x] The roles image-clean: what is a FIBER's own (Node-RED's login, ChirpStack's API secret) in
      the bootstrap step; the converge test as before (passed on this computer, 2026-11-21)
- [x] `fiber platform image`, run in the image's chroot: the install step of every component, every
      service it brings turned off, a mark that this is the image (`/etc/fiber/image.json`), and
      nothing of one FIBER's (`/etc/fiber/secrets`, `platform.yaml`, results, log) left; tests
- [x] The first start on the image: nothing to change in the seed, as a component it leaves out
      stays installed and off (no service of it enabled); the installer already runs offline when
      its release is unpacked and Ansible installed. That the apply needs no network is the CI
      test's to show
- [x] `provision/image/build.sh`: the pinned base downloaded and checked, grown, mounted, the
      release unpacked and `fiber platform image` run in the chroot, emptied, shrunk, compressed,
      its sha256; `shellcheck`
- [x] CI: the image in the release workflow and its dry run; a test that starts the image's root
      as a container with systemd and no network, seeds it and applies it, every component up
      (dry run 44913866458, 2026-11-21)
- [x] The first release: the image published beside the archive, in `SHA256SUMS` (1.0.0 on
      2026-11-22; 1.0.1, with the fix below, on 2026-11-23)
- [x] FIBER Setup's first-start script, finding the platform in the image, seeds and applies
      without a download (FIBER Setup's `92f01f5`)
- [x] D28 in the documents: the README, `docs/provisioning.md` (FIBER Setup's side, the image's
      first start) and `../docs/fiber/installation.md` (not committed there, T30): with nothing
      ticked, every component installed and none on; the installation page's times are T30's to
      measure
- [x] FIBER Setup writes the ready-made image in place of Raspberry Pi OS Lite, always (D28): its
      catalog (the address from the release's version; sha256 and size from the dry run, marked
      as not published, as the installer is), the image step, its texts in five languages where
      they say "a plain Raspberry Pi OS", its README; its tests and checks (FIBER Setup's
      `6f101b3`)
- [x] The image FIBER Setup wrote, started in a container without a network: its first-start
      script takes the image's installer and the components come up (2026-11-21: in 19 s, the
      login from FIBER Setup opening Node-RED)
- [x] FIBER Setup's catalog takes the image's sha256 and size from the first release (D24): 1.0.0,
      FIBER Setup's `19f2a2c` (T51, 2026-11-22)
- [x] On a FIBER: written by FIBER Setup, the first start without the internet; its time and the
      write's (3.69 GB, where FIBER Setup's texts still say 5 minutes); the root file system grown
      to the eMMC (`df -h /`). 2026-11-23, the published 1.0.1 by FIBER Setup's CLI from its main
      (`ae4b649`): written and checked in 3 min 47 s, the first start done about 3 min 45 s after
      `RESET` (the apply 3 min 16 s), "its own installer, without the network", SSH, the root 6.6
      GB. 1.0.0's image that morning: no SSH and the root not grown (fixed in `8accd35`). FIBER
      Setup's texts now say the measured times (`ae4b649`)

- Needs: T11 (done).
- Done when: a FIBER written with the image comes up with its components without the internet, and
  the image is built and tested in CI.

## Tasks ahead

In the order of the plan. Every task has its steps already; when a task starts, they are read
again and brought up to date before the first one is ticked.

### M0. Foundations and bench checks

Its tasks, T1 to T3, T80 and T82, are in progress or done; T74 is ahead.

#### T74. Renovate keeps the locks current (D33) (M0)

D33 (2026-12-12): Renovate or something like it, over the coming weeks; until then CI's
`cargo audit` catches a known vulnerability at the next push. Written in the night of 2026-12-16
from Renovate's documentation (through Context7, not tried): its `cargo` manager keeps
`Cargo.lock` and has lock file maintenance; one dependency's update in several package files is
one branch by default (D33's complaint was `postcard` moved for the agent and not the
firmwares); the `github-actions` manager updates a commit pinned with its version in a comment
(`helpers:pinGitHubActionDigests`), which is how AGENTS.md pins every action; and it takes the
version in the nearest `rust-toolchain.toml` as the Rust limit for its `cargo` updates, so no
update needs a newer Rust than the TOWER pin allows, but only with its `rust-toolchain` manager
on.

- [x] Where it runs and where the shared configuration lives: D37, answered 2026-12-16 (`5d6e70b`): on the
      private GitLab's CI, a job for each platform, the preset in a repository of its own
- [ ] `renovate.json` here, extending the shared one: the five locks (the root, `firmware/south`,
      `firmware/north`, `examples/rust`, `hil/radio-spike`), lock file maintenance weekly, every
      cargo call `--locked` in CI as before
- [ ] Never by the bot: the four TOWER crates (git, one `rev`; AGENTS.md, "The TOWER pin") and
      `rust-toolchain.toml` with the workflows' `RUST_TOOLCHAIN` (D21): the `rust-toolchain`
      manager left on for the limit, its updates turned off. Checked on a dry run (the
      `--dry-run` log names what it would update), not assumed
- [ ] The actions: their digests and version comments kept as AGENTS.md has them; `canary.yml`
      and `release.yml` keep their rights (D22): a Renovate pull request changes a workflow, so
      its review is the maintainer's
- [ ] A dependency of a `crates/*` crate moves in the firmware locks too (a path user keeps its
      own lock); CI fails a lock left behind (`--locked`), so the first such pull request shows
      whether Renovate updates both or needs a step of its own
- [ ] The first pull requests read and merged by the maintainer; `just check` and CI green on
      each; nothing merges by itself unless the maintainer says so

- Needs: D37 (answered 2026-12-16).
- Done when: Renovate's pull requests come for this repository's five locks and its actions,
  none for TOWER or the toolchain, and the first ones are merged with CI green.

### M1. Provisioning

Done when: a FIBER written with every box ticked reaches `state=ok` by itself, also on a network
that blocks NTP; a second `apply` changes nothing; no service ever answers with a default
password; update and rollback work.

Its tasks, T4 to T12 and T84, are in progress or done; T83 is ahead.

#### T83. Debian's updates install themselves (D39) (M1)

D39 (2026-12-29), choice 1, its second step. Today a FIBER keeps the packages of its image until
somebody runs `apt`; from 1.3.0 that step is documented. This task lets the FIBER do it at night.
`unattended-upgrades` is Debian's own tool for it (2.12 in trixie, 7 packages with what it needs). Its
default takes Debian and Debian's security source only, and so misses glibc and `wpasupplicant`, which
come from Raspberry Pi's archive.

- [ ] The setting written in `docs/provisioning.md` and `docs/cli.md` first: its name (proposed:
      `updates.security`), on to begin with, one line in `platform.yaml` turns it off
- [ ] The `base` role: the package, one drop-in of ours in `/etc/apt/apt.conf.d/` (on the footprint
      list) with the sources (Debian's security source and Raspberry Pi's archive), what stays out (the
      kernel, the boot firmware and the bootloader, Node.js, ChirpStack), the hour, and no restart of
      the FIBER by itself. Turned off, `disable` and `uninstall` take it back
- [ ] What restarts by itself is measured: how long Wi-Fi, MQTT and SSH are away, on Wi-Fi and on
      Ethernet; the programs that keep an old library until they restart
- [ ] `fiber doctor` says when a restart is due (`/run/reboot-required`) and when the last upgrade
      failed
- [ ] A power cut in the middle of an upgrade, tried on the bench: what is left, and what puts it right
- [ ] Without the internet it stays quiet, and it never holds up an apply (both take `apt`'s lock)
- [ ] The packages are in the ready-made image; the converge test turns it on and off; an upgrade of
      an older image in a container
- [ ] FIBER Setup and the docs site told

- Needs: T81 (the documented step).
- Done when: a FIBER with an older image has its security updates the next morning with every
  component up, and one line turns it off.

### M2. The agent's core and the south bridge

Done when: a unit with the earlier south bridge firmware is flashed by the agent on its own; a
power cut in the middle of flashing recovers; stopping the agent shows the fallback LED pattern.

Its tasks, T13 to T18 and T86, are done; T75 is in progress, T68 is ahead.

#### T68. The next embassy release in both firmwares (M2, M5)

Both firmwares are on embassy-stm32 0.6.0 (2026-03-20), with stm32-metapac 21.0.0,
embassy-executor 0.10.0, embassy-time 0.5.1 and embassy-sync 0.8.0: the newest release on
crates.io on 2026-12-12. Upstream `main` is far ahead (its ADC driver written again in 2026-09),
but it takes stm32-metapac from git; we stay on releases. Moving is a task of its own, as the
TOWER pin is, never part of another change. What 0.6.0 gets wrong for us, fixed upstream:
`VREFEN` written 8 bytes past `ADC_CCR` on the C0 (T66: the firmware sets it itself,
`firmware/south/src/main.rs`; fixed in stm32-data's pull request 793, in no release yet), `CCRDY`
"cleared" by writing 0, so the driver waits for a channel change only once, and the C0's
calibration factor not raised by 1 (about one count). TOWER's own firmware is on 0.6.0 too. The
TOWER crates we take do not depend on embassy, so the pin does not hold this back.

- [ ] The release out on crates.io (embassy-stm32 0.7 or later); its changelog read for what the
      two firmwares use: the ADC, the USART, the radio's SPI, GPIO, the watchdog, flash and the
      time driver, on the C0 and the WL
- [ ] Every embassy crate of both firmwares moved together, with the stm32-metapac the release
      names; `rust-toolchain.toml` and the workflows only if it needs a newer Rust
- [ ] The south bridge: the `VREFEN` workaround gone if the release has stm32-data's fix, kept
      otherwise; its image still under 24 KB
- [ ] `just check` (both firmwares' fmt, clippy, rustdoc and size)
- [ ] On the bench: the south bridge's LEDs, ports and voltages (the reference about 1510, on PoE
      and on battery); both Core Modules pair and their events arrive; a long run without a fault
      (as in T27)

- Needs: the release. Best together with or after TOWER's own firmware moving to it, where the
  radio's timing is tried.
- Done when: both firmwares build on the new release and the bench checks above hold on a FIBER.

### M3. Thermometers

Its one task, T19, is in progress.

### M4. The front panel

Done when: the LCD shows the name and the address after the start, and the buttons move through
the pages. Held on a FIBER (2026-11-19); its tasks, T20 and T21, are done.

### M5. The north bridge

Done when: two TOWER Core Modules at the pinned revision pair with the FIBER, their events arrive
on MQTT and a `set` reaches them; at least 99 % of frames are acknowledged at the first try;
replays are refused after a restart of either side; 24 hours pass without a fault. Its tasks, T22
to T27, T47, T53, T76 and T77, are in progress or done; T68 and T78 are ahead.

#### T78. The north bridge's radio set as ST's errata ask (M5)

Found on 2026-12-23, reading the radio's settings again for T77. None of it moves the levels T77
is about; the first may cost range. ST's errata for the chip (ES0500 Rev 6), the reference manual
(RM0453 Rev 6) and ST's radio driver ask for these, and the firmware does not do them:

- **The system clock is not to come from the HSE** when the radio listens in the 868 MHz band
  (ES0500, 2.2.8: "Sensitivity affected by HSE activation"; ST's way round: MSI or HSI, with or
  without the PLL). The firmware's 48 MHz are the HSE through the PLL. The spike that measured the
  noise floor (-114 to -118 dBm, T22) ran from the MSI, so the firmware's own floor was never
  measured. How many dB it costs, ST does not say.
- **Register `0x0889`, bit 2, set to 1** before a GFSK packet is sent (ES0500, 2.2.19; the reset
  value is 0, the setting for LoRa at 500 kHz): the quality of what is sent.
- **`SUBGHZ_HSEINTRIMR` (`0x0911`) at `0x00`** with a TCXO (RM0453, figures 28 and 29; the reset
  value is `0x12`): the load on the TCXO's output.
- **`SUBGHZ_REGDRVCR` (`0x091F`) at `0x0E`:** ST's driver writes it on every board, as a
  "workaround" without an erratum.

- [ ] The firmware's noise floor as it is (HSE through the PLL), on a FIBER, with the antenna off,
      so that there is something to compare with
- [ ] The system clock from the MSI (held by the module's 32.768 kHz crystal) or from the HSI
      through the PLL, the HSE left to the radio; the serial link, the random numbers and the
      receiver's byte times checked with it
- [ ] The three registers in `crates/subghz` and `firmware/north/src/radio.rs`, their bytes in the
      crate's tests
- [ ] The noise floor again, the first try over 100 clicks of each node, a pairing
- [ ] `docs/firmware/radio.md` and `docs/firmware/north.md` (the clock)

- Needs: a FIBER on the bench; a new north bridge image.
- Done when: the four are set, or left out with a measured reason, and the noise floor of the
  shipped firmware is written down.

### M6. Bluetooth

Done when: a phone with the updated HARDWARIO Manager puts a FIBER on Wi-Fi, and a wrong passkey
is refused.

Its tasks: T28 is done, T29 is in progress.

### M7. Documentation and polish

Done when: a new user gets from the box to a thermometer in a Node-RED flow with the
documentation alone.

### Not planned

Later, perhaps: US 915 with frequency hopping; the STICKER LoRa personality (D4); a component for
the LTE modem (with it, the levels its PERST# and DTR need on GPIO11 and 10, from T17, tried with
a modem on the bench); the accelerometer; dimmed LEDs; InfluxDB and Grafana (D13); the remote shell and
bulk transfer of the TOWER radio.

Not at all: what the earlier agent did for another product (its web portal, alarms, beacons,
clusters, signed commands); Yocto images; firmware updates over the air for radio nodes; FIBER
revision 1.3 (D9); TLS or a broker inside the agent (D19); a full-screen terminal interface.

## Tasks done

### T87. A smaller `fiber` program (M2)

Done 2026-12-30, at the maintainer's word. With T29 the program grew from 6.6 MB to 11.7 MB and
the release archive from 2.6 MB to 4.3 MB. The release build used Cargo's defaults: there was no
`[profile.release]` in the root `Cargo.toml`. Of the 11.7 MB, 3.7 MB are the symbol tables (`.symtab`,
`.strtab`), 5.7 MB the code, 1.5 MB what unwinding a panic needs. Measured on the maintainer's Mac, each a
clean build of the same code (the times with 5 or 8 jobs, so only roughly comparable):

| `strip` | `codegen-units` | `lto` | `opt-level` | The program | With `gzip -9` | Build |
|---|---|---|---|---|---|---|
| no | 16 | no | 3 | 11.7 MB | 4.2 MB | 33 s |
| yes | 16 | no | 3 | 8.0 MB | 3.6 MB | 33 s |
| yes | 1 | no | 3 | 6.0 MB | 2.9 MB | 62 s |
| yes | 1 | thin | 3 | 6.1 MB | 3.0 MB | 65 s |
| yes | 1 | fat | 3 | 5.7 MB | 2.8 MB | 75 s |
| yes | 1 | fat | 2 | 5.4 MB | 2.7 MB | 72 s |
| yes | 1 | no | `s` | 5.3 MB | 2.4 MB | 53 s |
| yes | 1 | fat | `s` | 4.4 MB | 2.2 MB | 64 s |

The code by crate (`cargo bloat`, a guess by its own words): `std` 1.2 MB, `zbus` 1.1 MB and `zvariant` 0.2 MB,
the agent 0.9 MB, YAML (`serde-saphyr` and what it needs) 0.8 MB, `tokio` 0.4 MB, `clap` 0.3 MB.

On `fiber-19cb4010`, each as the agent for 60 s (through a drop-in in `/run`, taken away again):

| Build | Memory (`VmRSS`) | Processor in 60 s |
|---|---|---|
| 1.3.1, as published, without T29 | 3.3 MB | 138 ms |
| Cargo's defaults | 4.8 MB | 137 ms (0.23 % of one core) |
| `lto = "fat"`, `opt-level = 3` | 4.0 MB | 135 ms |
| `lto = "fat"`, `opt-level = "s"` | 3.6 MB | 171 ms (0.29 % of one core) |

Chosen: the last one. It costs 34 ms a minute, and the archive is 2.27 MB, smaller than 1.3.1's 2.62 MB with
T29 in it. `just check` passes with it (64 s, 54 s before). So do `just check-container` and
`just check-install`; `just check-converge` was not run with it here, CI does on the push.

- [x] Measured: the program, the archive and the build time with the symbols left out, link-time optimisation,
      1 codegen unit and `opt-level` 3, 2, `s`; and which crates the code is from
- [x] The setting chosen and written in the root `Cargo.toml`, with the reason; a panic still unwinds, so that
      a task of the agent that panics does not take the agent with it
- [x] `just check`; the release archive still the same in every build
- [x] On a FIBER: the agent runs, its memory and its share of the processor against a build with the defaults

- Needs: T29's code (committed 2026-12-30).
- Done when: the archive is smaller, the numbers are written here, and the agent with it ran on a FIBER.

### T86. An error while the south bridge is silent (D40) (M2)

Done 2026-12-30: the tests, `just check` and `just check-converge` hold it, and `fiber-19cb4010` answered the
error with its south bridge held in reset. In no release yet (the newest is 1.3.1).

Until then `ports.power`, `leds.set` and `leds.auto` answered `ok` while the south bridge did not answer, and
the agent sent what was asked when it did again. D40 (2026-12-30): they answer `south_bridge_silent`, and
nothing of the request is kept.

- [x] `docs/mqtt-api.md` first: the code in the table again, when it is answered, and what a client that sets
      its ports and LEDs as `status` comes back `online` may count on: the south bridge's first `Hello`
      comes after that, so the agent answers `ok` in the first 3 s after its start
- [x] The agent: a request refused once the south bridge has been silent for longer than that; the state
      as it was before. A cycle that finds it silent when the port should go on again answers the error,
      and the port is still wanted on
- [x] What `ports/{n}` and the LEDs show stays what was asked while the south bridge answered
- [x] Tests: refused while silent, taken in the first seconds, taken again after its `Hello`, the cycle; the
      table's test holds the code
- [x] `firmware/south` right again after a silence. Found while trying this on `fiber-19cb4010` with the
      published 1.3.1 (2026-12-30): held in reset for 5 s and let go, the south bridge answers again (its
      voltages come), and `firmware/south` stays `silent` until the agent starts again, because its one
      `Hello` was lost. The agent asks for it every second while the state is `silent`; with that the
      same reset shows `running` after 1 s
- [x] `just check-converge` and `just check` (2026-12-30)
- [x] On a FIBER: the south bridge held in reset (GPIO7 low), `ports.power`, `leds.set` and `leds.auto`
      through `mosquitto_pub` and `fiber ports off 8` answered `south_bridge_silent`; after it was let go
      the same request answered `ok`, all ports still on (`fiber-19cb4010`, 2026-12-30)

- Needs: T75's codes, D40 (2026-12-30).
- Done when: the tests hold it and a FIBER with a silent south bridge answers the error.

### T28. The Bluetooth profile, written first (M6)

Done 2026-12-30: the app's side said yes on issue 4 (2026-12-16, 12:29 UTC: "Agreed, app is ready for this
version."); it was read here only on 2026-12-30. The FIBER's side is T29.

State (2026-12-16, night): **the app's review is in,** as GitHub issue 4 (2026-12-09, from the
HARDWARIO Manager side; not seen here until now). It accepts the profile provided three findings
go in: BlueZ's own GATT client off (an iPhone is asked for the passkey as soon as it connects),
the name in the scan response (the UUID and the name do not fit in 31 bytes), and bonds (an
iPhone cannot forget one the FIBER dropped). Three proposals besides: the window counted from the
last request, error codes beside the sentences, one entry per network in `wifi.scan`. Taken up in
the night without the maintainer ("feel free to work on the product while I am afk"): each claim
checked against BlueZ 5.82, the version Raspberry Pi OS trixie has (`5.82-1.1+rpt2` from
Raspberry Pi's archive, 2026-12-16); findings 1 and 2 go in as they are; finding 3 and the three
proposals are choices for the maintainer. No answer on the issue yet: that is the maintainer's.
Done in the night: the checks, findings 1 and 2 and proposal C in `docs/ble.md` and T29, D34 to
D36 written. The maintainer answered D34 to D36 on 2026-12-16, each with choice 1 (the bond of
the last phone kept; 5 minutes without a request, 30 minutes at most; a `code` beside `error` on
MQTT and Bluetooth). Written the same day: `docs/ble.md` after them, the codes in
`docs/mqtt-api.md` (the agent's side is T75), *Forget the phone* in `docs/front-panel.md`. Next:
none on our side: committed as `493c2d5`, CI green (run 49749562282), and the answer is on issue 4 (posted
2026-12-16, read by the maintainer first). Next: the app's side says on the issue whether it agrees.
State (2026-11-22): the draft of `docs/ble.md` is written. The maintainer had a merge request
made to HARDWARIO Manager that speaks it (T52, `apps/manager!515`); its review is the app's
answer. The FIBER's side (T29) is not built before they agree. Settled for the draft: the requests and answers are the same JSON as on MQTT; a message
goes in pieces of one header byte each (first, last, a number modulo 64), at most 4 KB; `info`
can be read without pairing, so the app can list FIBERs; bonds are not kept.

A new, small profile (D3), agreed with the people who make the app before any code.

- [x] `docs/ble.md`: one service with three characteristics, `info` (read), `rpc_rx` (write)
      and `rpc_tx` (notify). They carry the agent's requests, and only these: `device.info`,
      `setup.state`, `wifi.scan`, `wifi.connect`, `net.status`
- [x] Who may talk: pairing with a passkey that the FIBER shows on its LCD; the two request
      characteristics only on a link paired that way; advertising and pairing open only after a
      button on the FIBER was pressed
- [x] What happens if phones pair unreliably: the same code used in a key exchange of our own,
      above Bluetooth's (the plan only; designed if the bench needs it)
- [x] The review (issue 4): each claim checked in BlueZ 5.82's source (the tag `5.82`) and in
      Raspberry Pi's package (2026-12-16). Finding 1 holds: `gatt_client_init` in `src/device.c`
      skips the client for a connection the phone opened when `[GATT] Client` is false (also
      when `ReverseServiceDiscovery` is), as the review says of 5.86. Finding 2 holds: 3 + 18 + 16
      bytes, and `LocalName` goes into the scan response (`generate_scan_rsp` in
      `src/advertising.c`) unless a secondary PHY is set. Found on the way: `bluetoothd -f FILE`
      reads FILE in place of `main.conf`, and Raspberry Pi's `bluetooth.service` starts
      `/usr/libexec/bluetooth/bluetoothd` with no drop-in from any of its packages
- [x] Finding 1, BlueZ's GATT client off: into T29's checklist (a file of ours passed with `-f`
      by a drop-in, the package's `main.conf` left alone) and into `docs/ble.md`
- [x] Finding 2: `docs/ble.md` says the advertisement carries the UUID, the scan response the
      name; T29's checklist names the two properties
- [x] Proposal C (one entry per network in `wifi.scan`, hidden ones left out) taken in
      `docs/ble.md` and T29, as plainly right; the maintainer may still say no
- [x] Finding 3 and proposals A and B as decisions D34, D35 and D36, each with the choice
      recommended; `docs/ble.md` lists them under "Not decided here"
- [x] `docs/ble.md` and T29 after the answers (2026-12-16): the bond of the last phone, the
      window from the last request with 30 minutes at most, `code` beside `error` (T75 for MQTT)
- [x] An answer on issue 4, read by the maintainer and posted (2026-12-16,
      `issuecomment-7763947790`): every finding and proposal, and what the profile says now
- [x] Agreed with the HARDWARIO Manager app (issue 4, 2026-12-16)

- Done when: the app's side has said yes to the document.

### T85. Release 1.3.1: updates on a slow connection (M1)

Done 2026-12-30: release 1.3.1 published (`7a52cd7`, tag `v1.3.1`, run 52770468809; immutable, latest), on the
same base as 1.3.0 (Raspberry Pi OS Lite of 2026-12-24, the newest that day). New since `v1.3.0`: T84's second
part. It went out without a look at the new page on the display, at the maintainer's word (T84). FIBER Setup still
names 1.2.1; what it needs is below.

- [x] The version number: 1.3.1 (the maintainer, 2026-12-30)
- [x] T84's second part committed and pushed; CI green on it (`10c8c9e`, 52762285333)
- [x] The version commit; CI green on it (`7a52cd7`, 52766113933)
- [x] The dry run of the release workflow on it, green (52766114432)
- [x] The tag `v1.3.1`; published 2026-12-30 14:44 UTC, the files match `SHA256SUMS`, GitHub's digests and their
      attestations (`target/t84/verify.sh`)
- [x] The bench FIBER updated from `1.3.1-bench.2` to it from GitHub in 3 min 16 s: every component `ok`,
      Node-RED not touched, flows, settings and secrets as on 1.3.0. Node A 6 of 6 clicks; node B none of 12 in
      the first 3 minutes after it, then 9 of 9, at -101 dBm. The radio's code and both firmware images are those
      of 1.3.0, and the FIBER refused no frame, so most likely the weak signal (jack JP16, T77); not proven
- [x] For FIBER Setup: archive `def205a581d6c6ad1233db6a6a70634494933453daa8d8f09abe746629e81a94`,
      `install.sh` `e23a915fccf3831c6d4e91a2ce87a2dad00de1935d9f8eeffdd434ffde4991e1`, image
      `269ea38e6009f48688515208b276e9ed4db24ec15c2526dd14af0fef7a6b9001` (661,456,312 bytes; unpacked
      3,611,295,744 bytes, sha256 `1766a1f328dc33ec46c48413826153b88c3d7912d9da8719cc24ac3b87bf08f1`);
      `provision/components.yaml` as in 1.3.0, so against 1.2.1 only Node-RED's size moved (499 MB installed, 490
      before); no new account or group

### T1. Foundations (M0)

Done 2026-11-17, commit `b440fe2`. Checked: `just check` passes on the maintainer's computer,
and the first CI run on GitHub is green (run 44175588049). Not checked, because it needs a
board: nothing here has run on a FIBER (T2).

- [x] The rules: `AGENTS.md`, this file, `LICENSE`, the pinned toolchain (1.99.1, the one the
      pinned TOWER crates need), `rustfmt.toml`, the workspace lints
- [x] The host workspace and the TOWER pin (`Cargo.toml`, revision `cb3b25c`): `tower-net` and
      `tower-radio` build for the computer and for `thumbv7em-none-eabi` through
      `fiber-tower-air`; `tower-protocol` and `tower-hmi` build into the `fiber` program and its
      tests
- [x] `fiber version` (what FIBER Setup's first-start script records) and `fiber version --all`
      (the pinned TOWER revision, read from `Cargo.lock`, and the radio schema tag)
- [x] Tests that hold the pin: the nonce layout, a frame's time on air, the LCD's frame type
- [x] `just check`: fmt, clippy, tests, the `thumbv7em` build, rustdoc, the bench scripts'
      self-test, no long dashes, `cargo audit`
- [x] CI (`.github/workflows/ci.yml`) and Dependabot, every action pinned by its commit
- [x] `docs/`: the hardware map, the architecture, the provisioning design, the bench checks
- [x] `hil/bootloader_probe.py`: the first bench check as one command; its protocol code tested
      against a simulated bootloader, not yet run on a FIBER
- [x] InfluxDB, Grafana and sinqtt taken out of the plan and the documents (D13)
- [x] This file in its five sections, with the whole plan as numbered tasks
- [x] The writing style taken from FIBER Setup; `README.md` and `AGENTS.md` written to it
- [x] The whole plan carried into this file: every task with its steps, what to watch out for,
      what it needs and when it is done; the plan's decisions that were not written down yet
      (D14 to D19), and one new question (D20)
- [x] The first CI run on GitHub is green

### T3. Does the south bridge firmware fit? (M0)

Done 2026-11-17, commit `586569c`. Checked: the skeleton builds at the release profile and
takes 15348 bytes of flash (15.0 KB) of the 24 KB budget; `cargo bloat` and the disassembly say
what weighs most; `just check` passes. Not checked, because it needs a board: the skeleton was
never flashed (T16 runs the real firmware on a FIBER).

The STM32C031C6 has 32 KB of flash. A skeleton with everything the real firmware will link
answers whether Rust with Embassy fits, before T16 builds on it
([`docs/bench-checks.md`](docs/bench-checks.md), check 5). Needs no board. The estimate was
14 to 20 KB; the measure is 15.0 KB.

- [x] A throw-away crate for `thumbv6m-none-eabi`: `embassy-stm32` 0.6.0 with `stm32c031c6`,
      `memory-x`, `time-driver-any`, `unstable-pac`; `embassy-executor` 0.10.0; `embassy-time`
      0.5.1 with `tick-hz-1_000`; the `flip-link` linker (the versions TOWER's firmware uses)
- [x] In it: USART1 on PA9/PA10 at 115200; a COBS frame with a CRC-32 and a postcard message
      each way; the ADC on PA11, PA12 and the internal reference; 18 LED outputs and 8 port
      outputs; a 50 Hz tick; the watchdog
- [x] The release profile: `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`
- [x] Measure it with `cargo size`, and see which parts weigh most
- [x] Write the result into `docs/bench-checks.md`, with what to leave out if it is close

Watch out: what makes such a firmware big is formatting code (`{:?}`, `unwrap` on a `Result`),
floats, 64-bit division at run time, and `defmt` left in a release build.

- Done when: the size is written down. The budget is 24 KB.

### T4. The platform file and its commands (M1)

Done 2026-11-17, commits `2fe8334` and `bf69fda`. Checked: the CI run of `bf69fda`
(44182504508) is green: 41 unit tests and 11 tests that run the program against a temporary
root; the static arm64 build (`file`: "statically linked"); and every command run in a bare
Debian arm64 container with no broker, no hardware and no settings (job `container`). Not
checked, because it needs a board: nothing of it has run on a FIBER. Settled on the way:
`serde-saphyr` reads the YAML; `components.yaml` is compiled into the program; `enable` and
`disable` change only the lines under `components:`; `--root` (hidden) is for the tests;
`status` reads `/var/lib/fiber/platform/results.json`, which T6 writes. `just check-container`
passes on the maintainer's computer too (2026-11-17).

The file that holds the choice, and the first commands that read and change it. No Ansible yet.

- [x] `provision/components.yaml` (`schema: 1`): for each component its title, what it brings,
      its roles, what it requires and suggests, its services and its ports. The components:
      `base`; `mosquitto`; `agent` (requires `base`, `mosquitto`); `node-red` (requires
      `mosquitto`); `chirpstack` (requires `mosquitto`). Its sizes have a place in the file but
      stay empty until they are measured on a FIBER (T12)
- [x] The program reads `components.yaml` compiled into it; the archive carries the same file
      for FIBER Setup (T5, T12)
- [x] `/etc/fiber/platform.yaml` (`schema: 1`): `components` as a map of `true` (bring it up),
      `false` (stop and disable it, keep its data) or absent (leave it alone), and `settings`
      (`mqtt.lan`, `lorawan.region`, `hardware.minipcie`), each with a default. Reading it gives
      plain messages with the line: an unknown component is named, a wrong value says what is
      allowed. No file, or a file with nothing in it, means nothing is chosen
- [x] Requirements are worked out in the `fiber` program, from `components.yaml`: a component
      that is on brings up what it requires; one that is on while something it requires is
      `false` is an error that names both
- [x] One module for the paths (`/etc/fiber`, `/var/lib/fiber`, `/run/fiber`, `/opt/fiber`),
      with a root directory in front of them for the tests (`--root`, hidden)
- [x] The program finds its release from its own path (the directory above its `bin/`, when it
      has a `provision/`), so it never runs another release's roles
- [x] `fiber platform list`: every component, on, off or left alone, and what it requires
- [x] `fiber platform status`: the release, whether an apply is waiting, and the last result of
      each component, from `/var/lib/fiber/platform/results.json` (written by T6). Exit status
      0 when every component that is on or off has been brought there with `ok` and no apply is
      waiting, 3 when not
- [x] `fiber platform enable <component>...` and `disable <component>...` change the file:
      `enable` turns on what is required too; `disable` is refused while a component that is on
      needs it, with its name. Only the lines under `components:` change; the rest, comments
      too, stays. The new text is read back before it is written, and written by a rename. A
      new file starts with a line that says so, and with the settings at their defaults
- [x] The static build for the FIBER (`aarch64-unknown-linux-musl`), built in CI
- [x] `docs/cli.md`: the `fiber platform` commands and their exit statuses
- [x] Tests: reading, checking and resolving the file; the line editor; every command against a
      temporary root
- [x] The static build runs every command in a bare Debian arm64 container (CI, run
      44182158761, job `container`)

- Done when: the commands run in a bare container, with no broker, no hardware and no settings.

### T5. The release archive and the installer (M1)

Done 2026-11-17, commit `4430086`. Checked: the CI run of `4430086` (44186517138) is green: the
four installer tests in a container like Raspberry Pi OS, on the arm64 runner (an install piped
into `bash` with a seed; a second run that changes nothing; a hard stop while unpacking, then a
clean run; a wrong checksum refused; also an unstamped installer and a user who is not root are
refused); the archive built twice is the same; `shellcheck`. Not checked: the installer's apply
step (it needs `fiber platform apply`; now a step of T6), and nothing has run on a FIBER.

How the platform gets onto a FIBER, and how two releases live side by side (D2).

- [x] `fiber platform seed <file>`: the seed's components and settings become
      `/etc/fiber/platform.yaml` (only when there is none), its login goes to
      `/etc/fiber/secrets/login.json` (root only, set once); checked like `platform.yaml`
- [x] The archive `fiber-platform-<version>-linux-arm64.tar.gz`, built the same byte for byte
      every time (sorted, fixed dates, owned by root): `bin/fiber`, `provision/` (what exists of
      it), and `manifest.json` (version, commit, the sha256 of every file, the Ansible version it
      works with). `provision/release.py`, `just release`
- [x] `provision/install.sh`, stamped at release time with its version and the archive's sha256.
      It checks that it runs as root on an arm64 Raspberry Pi OS trixie; downloads the archive
      and checks the sha256; unpacks into `/opt/fiber/releases/<version>.partial`, checks every
      file against the manifest, syncs, renames, and writes `.complete` last
- [x] The switch: `current` moves by renaming a temporary link, `previous` points at the release
      before, `/usr/local/bin/fiber` points into `current`. Two releases are kept
- [x] Ansible: `apt-get install --no-install-recommends ansible-core python3-debian`, with a
      lock timeout of ten minutes and `dpkg --configure -a` first
- [x] The seed: `/boot/firmware/fiber-seed.yaml` goes through `fiber platform seed`, and the copy
      on the boot partition is overwritten and then deleted. Without a seed, `--components
      a,b,c` turns those components on
- [x] It then starts the apply (T6), unless `FIBER_NO_APPLY=1`. `FIBER_NO_REBOOT=1` is
      honoured. Exit status 0: done; 10: done, restart needed; 20: partly done, the platform
      tries again by itself; anything else: failed. Written; tested in T6, which makes the apply
- [x] Settings for the tests: where the release comes from (`FIBER_RELEASE_URL`), a root
      directory to install into (`FIBER_ROOT`)
- [x] `shellcheck` on every shell script in `just check`
- [x] Tests in a container like Raspberry Pi OS (Debian trixie arm64 with what the image has):
      install from a local server; run it again (nothing changes); stop it hard in the middle of
      unpacking and run it again; a wrong checksum is refused. `just check-install`, and a CI job
- [x] `docs/provisioning.md`: the seed, the installer's settings and exit statuses; `docs/cli.md`:
      `fiber platform seed`

Watch out: `ansible-core` recommends the `ansible` bundle, 205 MB, which apt installs unless
told not to. The stock image has no `python3-debian`, which the module for package sources
needs. The checksum in a script fetched with `curl` proves the download is whole, not who made
it: the documentation has to say so. A script piped into `bash` is read as it runs: a command in
it that reads the standard input eats the rest of the script.

- Needs: T4.
- Done when: the four container tests pass.

### T6. `fiber platform apply` (M1)

Done 2026-11-17, commit `9f9dc19`. Checked: the CI run of `9f9dc19` (44190793281) is green: the
converge test in a container with systemd on the arm64 runner (install and apply through the
installer; a second apply with nothing changed; an apply without network; a role failing on
purpose, with the others ending ok and the service trying again until it ends ok; the installer
ending with 20 and with 10; Mosquitto turned off), the role lint, the installer tests, and the
unit tests of the plan, the skips and Ansible's output. Settled on the way: one `ansible-playbook`
run per step, the result being its exit status; the `mosquitto` role's first part as the
example role; `python3-apt` installed with Ansible; the lint in a Debian container. Not checked:
the installer's exit 10 without `FIBER_NO_REBOOT=1` (it restarts the machine), and nothing has
run on a FIBER.

The one way the system is brought to what the file says, whoever asks for it.

- [x] `fiber platform apply --foreground` does the work: it reads the file, turns off what is
      `false` (in the reverse order of `components.yaml`), then brings up what is on (in its
      order), each with one `ansible-playbook` run on the playbook of the program's own release,
      with what it worked out as variables (the component, its roles, on or off, the settings).
      A component whose requirement failed in this run is skipped. One apply at a time
- [x] `provision/ansible/ansible.cfg`: facts gathered only when asked for, one fork, temporary
      files under `/run`, the collections path pointed at an empty directory in the release, and
      a lock timeout of ten minutes as the default of every `apt` task
- [x] `site.yml`: a first task checks the Ansible version and what the program handed over, then
      the component's roles run, their `main` (install, then bootstrap) or their `disable`
- [x] The `common` role: the directories, `/etc/fiber/secrets` (root only); the rule that a
      password is set once and never set again, written down
- [x] The shape every role has, shown by the `mosquitto` role's first part and written into
      `docs/provisioning.md`: `install` (packages, files, enabling; it must work in a chroot, so
      that T32 can build an image from it), `bootstrap` (what needs the running service: tokens,
      passwords) and `disable`; a drop-in file where the service takes one, never an edit of the
      package's own settings; every version pin in one file. The other roles fail with "not
      written yet" until their tasks
- [x] `fiber-platform-apply.service`: a oneshot that runs only while
      `/var/lib/fiber/platform/pending` exists, tries again after a failure with growing pauses,
      and sets `LC_ALL=C.UTF-8` and `HOME=/root`. The program writes it from its release
- [x] `fiber platform apply` writes `pending`, starts the unit and follows it: one line per
      component, and at the end whether a restart is needed. Exit status 0, 10 or 20 as in T5
- [x] `/run/fiber/platform/status.json` (state, step n of m, the result of each component,
      restart needed) and `/var/log/fiber/platform.log`; both are copied to the boot partition
      at the end
- [x] `/var/lib/fiber/platform/results.json`, written as each component finishes, in the form
      `fiber platform status` already reads (`agent/src/platform/results.rs`,
      `docs/provisioning.md`): what it was brought to, `ok`, `failed` or `skipped`, when, why
- [x] An Avahi service file (`_fiber._tcp`) whose TXT records carry the state, the step, the
      component and the release, so that FIBER Setup can follow the first start without a login
- [x] `fiber platform enable` and `disable` end with the line that says to run
      `fiber platform apply`
- [x] The installer's last step, without `FIBER_NO_APPLY` (in the converge test): exit status 0,
      10 with `FIBER_NO_REBOOT=1`, and 20. Without `FIBER_NO_REBOOT=1` it restarts the machine,
      which the test does not do
- [x] The converge test (`provision/tests/`): an arm64 Debian trixie container with systemd. It
      applies twice (the second run reports no change), applies with the network taken away
      (passes when nothing needs installing), and applies with a role made to fail (the others
      end `ok`, the unit tries again)
- [x] `yamllint` and `ansible-lint` with its `only-builtins` rule (`just lint-ansible`, in a
      Debian container) and in CI

Watch out: Ansible refuses to run without a UTF-8 locale, which neither systemd nor cloud-init
gives it. Roles have no `meta` dependencies: the program resolves what a component requires.
Every `command` task has `creates` or a real `changed_when`, or the second run is never clean.

- Needs: T5.
- Done when: the three converge tests pass in CI.

### T7. The `base` role and `fiber doctor` (M1)

Done 2026-11-19, on a FIBER: the role wrote the block into the
stock `config.txt`, byte for byte the fixture's expected file; after the restart `i2cdetect -y 10`
shows 18 and 51 in use, both serial ports, `/dev/spidev6.0`, `/dev/rtc0` and eight 1-Wire masters
are there, and `fiber doctor` finds nothing wrong. The stock file has `otg_mode=1` under `[cm4]`;
the kernel sets the clock from the RTC 19 s into the start, with no `fake-hwclock`; a kernel
package installed again leaves `fiber-ds2482.dtbo` in place. The questions under "Watch out": with
`dtparam=audio=on` left in the stock file the backlight works on PWM channel 1, and with
`camera_auto_detect=1` and `display_auto_detect=1` the board's three chips answer on their bus.
And the time held across a power cycle with NTP off: the kernel set it from the RTC 6.7 s into
the start, within a second of the computer's clock.
Earlier (2026-11-17): everything that needs no board is done, commit `81f5cf4`, and its CI run (44192840178) is green: the fixture test on a real FAT
filesystem in the converge test, `fiber doctor`, the board module and its check against the
block. Settled: the stock `config.txt` is `pi-gen`'s at the tag of the pinned image
(`provision/tests/fixtures/`), not one taken out of the image; the role uses `blockinfile`;
`release.py` compiles the overlay, so `just check` and CI need `dtc`; turning `base` off with no
`config.txt` is not an error.

What makes the board's hardware work under plain Raspberry Pi OS. After `base` alone the clock,
both serial links, the 1-Wire ports and the display's bus are there for anyone who knows Linux.

- [x] `provision/boot/config-fiber.txt`: the block as `docs/provisioning.md` has it, under
      `[cm4]`, comments on their own lines. Its GPIO numbers are checked against
      `agent/src/board.rs` by a test, so that the two places cannot drift apart
- [x] `provision/boot/fiber-ds2482.dts`: the DS2482 on the `i2c_csi_dsi` bus (`i2c0if` and
      `i2c0mux` enabled, then `ds2482@18` with `compatible = "maxim,ds2482"`, as the kernel's
      `i2c-rtc` overlay does it), compiled with `dtc -@` by `provision/release.py`, shipped in
      the archive
- [x] The role writes the block between `# BEGIN FIBER PLATFORM` and `# END FIBER PLATFORM`
      only when it differs, keeps a copy of the file as it was before the first change, and
      syncs. It copies the overlay to `/boot/firmware/overlays/` without owner or mode (the
      partition is FAT). It writes `/etc/modules-load.d/fiber.conf` with `i2c-dev`, and makes
      the groups. A changed `config.txt` or overlay ends the apply with "restart needed".
      Turning `base` off takes the block, the overlay and the module file away again
- [x] `settings.hardware.minipcie` (`none`, `lte`, `rak5146`): nothing drives GPIO10 and 11 at
      start; the agent later sets them for the card that is fitted
- [x] `fiber doctor`: fails on a line that breaks this board (`dtparam=spi=on`,
      `dtoverlay=w1-gpio`, `ctsrts`, a bare `dtoverlay=pwm`), and checks what should be there
      (the block, `/dev/ttyAMA3`, `/dev/ttyAMA4`, `/dev/spidev6.0`, `/dev/rtc0`, 0x18 and 0x51
      taken by their drivers and 0x19 answering on bus 10, eight 1-Wire masters). Each finding
      says what to do. Tested against a temporary root
- [x] The fixture test, in the converge test: the stock `config.txt` becomes the expected file,
      byte for byte; a second run changes nothing; a file edited by hand gets the block back
- [x] On a FIBER: the list under "Done when" (but the power cycle); that the stock file already
      has `otg_mode=1` under `[cm4]`; that the clock is set from the RTC at start without
      `fake-hwclock`; that a kernel update leaves `fiber-ds2482.dtbo` in place (2026-11-19)
- [x] On a FIBER: the time survives a power cycle, with no network (2026-11-19: NTP off, the
      power off for about a minute; the kernel set the clock from the RTC 6.7 s into the start,
      within a second of the computer's)

Watch out: `dtparam=spi=on` turns on SPI0, which takes GPIO7 to 11: the south bridge's reset,
its serial link and the card's lines. A bare `dtoverlay=pwm` takes GPIO18, the LCD's chip
select. The firmware applies `gpio=` lines a few seconds after power-on, not at once. The stock
file has `dtparam=audio=on`: whether the CM4's analogue audio takes PWM channel 1 from the
backlight is for the bench (T2), and so are `camera_auto_detect=1` and `display_auto_detect=1`,
which probe the same I2C bus as the board's own chips.

- Needs: T6; T2 for the part on a FIBER.
- Done when: the fixture test passes in CI; on a FIBER `i2cdetect -y 10` shows 18 and 51 in use,
  both serial ports and `/dev/spidev6.0` exist, eight 1-Wire masters exist, and the time
  survives a power cycle.

### T8. The `mosquitto` and `node-red` roles (M1)

Done 2026-11-19, on a FIBER: Mosquitto and Node-RED installed by the installer with the rest;
`mosquitto_sub` works on the FIBER; from another computer only port 1884 answers, and refuses
without the login and serves `fiber/#` with it (1883 and Redis's 6379 do not answer); Node-RED's
editor and its dashboard answer 401 without the login and 200 with it, and a wrong password gets
403. The dashboard has still not been looked at in a browser. Found there: npm kept 217 MB of
downloads in two caches; they go now (T36).
Earlier (2026-11-18): the dashboard (D20) is in (commit `71321b0`, CI run 44241706037 green).
Everything else that needs no FIBER is done, commit `14e348f`, and its CI run
(44194596621) is green: the network listener with the seed's login; a password the owner changes
stays; Node-RED behind the login, with the flow to start from; a second apply with nothing changed;
only ports 1880, 1883 on loopback and 1884 listening. Settled: the password file is
`/etc/mosquitto/fiber-passwd`, made once by `mosquitto_passwd` (the file is its own stamp);
Node-RED's `settings.js` is written once, when there is none, with the login's bcrypt hash made by
the `bcryptjs` Node-RED brings; the NodeSource key is vendored in the role (fingerprint checked
2026-11-17). Found on the way: the converge test's network test took the default route away with the
link; it puts it back now.

The broker everything else talks through, and the first thing a user sees working.

Mosquitto:

- [x] Debian's `mosquitto` and `mosquitto-clients`. The package's `mosquitto.conf` stays as it
      is; ours is one file, `/etc/mosquitto/conf.d/fiber.conf` (done in T6, as its example role)
- [x] `mqtt.lan: false`: no listener is written. The broker then serves port 1883 on loopback
      only, without a login, which is what is wanted (T6; the converge test checks it)
- [x] `mqtt.lan: true`: `per_listener_settings true` first; port 1883 on loopback without a
      login; port 1884 for the network with a login, its password file owned by `mosquitto` and
      readable by nobody else. The password is made with `mosquitto_passwd`, once, behind a
      stamp file (its output differs every time)
- [x] Turning it off: the service stopped and disabled, the settings and data kept (T6)

Node-RED:

- [x] Node.js 24 from NodeSource (source, key and its fingerprint in `docs/provisioning.md`),
      with an apt preference that keeps `nodejs` on NodeSource
- [x] `npm install -g --omit=dev node-red@<pinned>`, run only when that version is not there
- [x] A system user `nodered` in the groups for the serial ports, GPIO, I2C and SPI; its
      directory `/var/lib/node-red`; our own `nodered.service`, with Node's memory capped at
      256 MB
- [x] The login (`adminAuth`, a bcrypt hash made with the bcrypt that Node-RED brings) written
      before the first start
- [x] The starter flow, copied only when there is none: a broker node on `localhost:1883` and a
      debug node on `fiber/#`
- [x] The dashboard nodes (D20): `@flowfuse/node-red-dashboard`, pinned, and a page with the
      thermometers in the starter flow. Version 1.34.1, behind the same login as the editor
      (`httpNodeAuth`); the converge test checks the version, the page in the flow, and the
      login. Not looked at in a browser yet
- [x] In CI: after a converge only the expected ports listen; the editor asks for the login; a
      second apply changes nothing

Watch out: the installer script the old FIBER documentation names is gone (its address returns
404), and its successor installs again on every run. Debian's own Node.js 20 is too old for
Node-RED 5. What npm pulls in below Node-RED is not pinned, and the install takes minutes on
eMMC.

- Needs: T6.
- Done when: `mosquitto_sub -t '#'` works on the FIBER; with the LAN listener only port 1884
  answers from outside and asks for the password; Node-RED's editor asks for the login.

### T10. Update, rollback, uninstall (M1)

Done 2026-11-18, commits `a054cde` and `256b9e4`. Checked: the CI run of `256b9e4` (44200429368) is
green with the converge test: the footprint accounts for every new path of a converge with every
component; an update to a test release, a rollback and an update to the current release; after
an uninstall only what packages own, and data, is left. The weekly canary ran it against the live
sources too (44200466387). Settled on the way: `update` fetches with `curl`; releases are found
where GitHub serves their files, `FIBER_RELEASES_URL` for the tests; a test release comes from
`release.py --version`; the footprint check knows what packages' scripts and services make. Found
on the way: Debian trixie mounts a new `/tmp` while systemd starts; the installer test copied the
update test's releases too, which it no longer does. Not run on a FIBER yet.

What a package manager would do for us, done by hand and tested.

- [x] `provision/footprint.yaml`: every file the platform writes outside `/opt/fiber`,
      `/etc/fiber` and `/var/lib/fiber`, with the component that writes it, data marked as data
- [x] The footprint test, in the converge test: the filesystem before the install and after a
      converge with every component; anything new that neither a Debian package owns nor the
      footprint lists fails the test
- [x] `fiber platform update [--to version]`: finds the release, fetches its `install.sh`,
      checks it against the release's checksums and runs it. There is one installer
- [x] `fiber platform rollback`: `current` goes back to `previous`, then an apply. It brings
      back our program, roles and units; it does not put third-party packages or data back, and
      says so
- [x] `fiber platform uninstall`: every component off, each role's `disable` run, the footprint
      and `/opt/fiber` removed; the commands that would purge the third-party packages and their
      data are printed, not run. It asks for `--yes`
- [x] `docs/cli.md` and `docs/provisioning.md`
- [x] In the converge test: an update to a test release and back; after an uninstall only files
      that a Debian package owns, and data, are left

- Needs: T6.
- Done when: an update to a test release and back works in the container; after an uninstall
  only files that a Debian package owns, and data, are left.

### T11. Releases and the weekly canary (M1)

Done 2026-11-18, commits `a303713` and the earlier ones of T11. Checked: a dry run of `release.yml`
passed (44200461354); the canary ran once and passed (44200466387); the publish and report jobs pass
`actionlint` and CI (44241706037); immutable releases are on. Not run yet: the publish job (nothing
is tagged) and the report job (the canary has not failed). The first tag will run the publishing for
the first time; run the workflow by hand on `main` before it.

- [x] `.github/workflows/release.yml`: on a tag `vX.Y.Z` that matches the version, on a commit
      of `main` with green CI. It builds the static `fiber`, the archive, the stamped
      `install.sh`, `SHA256SUMS` and a provenance attestation, tries the archive in a container,
      and publishes a release that cannot be changed afterwards (everything is uploaded to a
      draft first). The `publish` job (D22) checks the files against `SHA256SUMS`, attests them
      with `actions/attest`, and publishes; not run yet, as nothing is tagged
- [x] The repository's *immutable releases* setting turned on (2026-11-18, with `gh api`; read
      back as enabled)
- [x] The same workflow run by hand builds everything and publishes nothing
- [x] `.github/workflows/canary.yml`, weekly: converge every component against the live package
      sources, open an issue when one breaks (one job with `issues: write`, D22), and warn when
      a key we carry is about to expire. The `report` job has not run yet: it runs only when a
      Monday's run fails
- [x] `docs/release.md`: the steps of a release

Watch out: a tag cannot be moved, so a release whose build fails uses up its version. Run the
workflow by hand first after any change to the build.

### T18. The `agent` role (M2)

Done 2026-11-19, on a FIBER: the installer's seed turned the agent on, the role installed it, and
after the restart `fiber/status` came up online, with the south bridge flashed by the agent. An
update to the next release restarted it on the new program (and it flashed the new firmware).
Earlier (2026-11-18): everything that needs no board is done and checked (commit `94dea9b`, CI run
44210054395 green): `just check`, and the converge test with the service in it (the agent runs as
`fiber-agent` without capabilities, holds the port, feeds a watchdog of 3 s, is restarted on the new
program by an update and a rollback, and goes offline when turned off). On the way the converge test
found that the agent served nothing on MQTT without the south bridge's port; fixed
(`run_without_link`). The port lock is taken read-only when its file is there (another user's file
in the sticky `/run/lock`). Waits for a FIBER (T2) for the last step.

- [x] `docs/provisioning.md` first: the agent role (the user, its groups, the unit, the settings
      file), and the unit's lines in `docs/architecture.md`
- [x] `fiber-agent.service`: the user `fiber-agent`; `Type=notify` with a watchdog that the agent's
      loop feeds (also while the port is missing and while it flashes); the system read-only
      but for `/var/lib/fiber/agent` and `/run/lock`; only the device classes it needs; no
      capabilities
- [x] The role: the user and its groups, the unit, `/etc/fiber/agent.toml` written once with the
      defaults in comments, enabled and started; restarted when the program changed (an update
      or a rollback)
- [x] Turning it off stops and disables the service; both microcontrollers keep their firmware
- [x] In the converge test: the service against the south bridge simulator; it runs as
      `fiber-agent`, holds the port (`fiber firmware chip` refuses), its watchdog does not fire, an
      update restarts it on the new program, and turning it off takes `fiber/status` offline
- [x] On a FIBER: `fiber platform enable agent` brings up `fiber/status` (2026-11-19, through the
      installer's seed)

- Needs: T6, T17.
- Done when: `fiber platform enable agent` on a FIBER brings up `fiber/status`.

### T20. LCD, backlight, buttons, buzzer (M4)

Done 2026-11-19, on a FIBER, seen and heard by the maintainer: the LCD shows the agent's pages,
upright; the backlight lights; the buttons work; the buzzer sounds (a hold of *enter* through the
example flow, then `fiber buzzer beep`); `fiber display` answers. The panel is mounted upside
down, so the driver turns the picture by 180 degrees, as the earlier software did; the first look
("the lcd module view is flipped") said so and was misread, and for one build (`20bdbb2`) the turn
was out. The driver (`agent/src/agent/lcd.rs`): ST7920 packets over `/dev/spidev6.0` in mode 3 at
400 kHz, reset on GPIO16, only the rows that changed, set up again after an error. The backlight
dims after 60 s without a press, as it should. Not run: `fiber buttons watch` itself (the flow
read the same `buttons/event`). Commits `f68b657`, `20bdbb2`, `7cb8657`, pushed with the rest of the bench's
commits; CI run 44516902698 green.
Earlier (2026-11-18): all but the display driver is written and tested on the computer: the docs
(drafts), the buttons (`agent/src/agent/buttons.rs`, `tower-hmi`'s recognizer on a thread that waits
for the lines' edges), the buzzer's patterns, the backlight through sysfs PWM with its dimming, the
`display` topic, a message drawn into a `Frame<16, 64>` and compared with stored pictures, `fiber
display`, `fiber buzzer beep`, `fiber buttons watch` (commit `a59cf8c`, CI run 44213917356 green).
The unit no longer has `ProtectKernelTunables=yes`: the backlight is written through
`/sys/class/pwm`. `just check` and the converge test pass (it asks for a message, the backlight and
a beep through the service). The display driver waits for T2 (the LCD's bus); nothing of this has
run on a FIBER.

- [x] `docs/mqtt-api.md` and `docs/cli.md` first: `buttons/event`, `display`, and the methods
      `buzzer.beep`, `display.message`, `display.backlight`
- [x] The display driver over `/dev/spidev6.0`, with what T2 found (the mode, the speed, the
      bytes before a command and before data), reset on GPIO16. Seen on the LCD (2026-11-19);
      the picture turned by 180 degrees, as the panel is mounted upside down
- [x] The picture is a `tower_hmi::Frame<16, 64>`; only the rows that changed are sent
- [x] The backlight on PWM channel 1, with a brightness and a time after which it dims; the unit
      leaves `/sys` writable as its permissions have it
- [x] The buttons on GPIO23, 24 and 25 through `gpiocdev`, with the pull-ups and the kernel's
      debounce; click, hold and repeat from `tower-hmi`
- [x] The buzzer on GPIO17 (low = sound): a beep, and a few patterns
- [x] Tests: the frames a drawing produces, compared with stored ones; made-up button presses

- Needs: T2 (the LCD's bus), T17.
- Done when: `fiber display`, `fiber buzzer beep` and `fiber buttons watch` work on a FIBER.

### T21. Pages and the menu (M4)

Done 2026-11-19, on a FIBER: the pages show on the LCD and the buttons move through them (the
maintainer). The stored pictures match in the tests.
Earlier (2026-11-18): written and tested on the computer: `docs/front-panel.md` (a draft),
`agent/src/agent/screen.rs` (the four pages, the menu with About, the apply's progress and a
client's message over the pages, the addresses from `/proc/net/fib_trie`), the agent drawing the
picture every second and on every gesture, the first press after the backlight dimmed only lighting
it; a stored picture of every page. The picture goes nowhere until T20's driver. The menu's
"Restart" is written as D23 says: a confirmation, then `/run/fiber-agent/restart`, which
`fiber-restart.path` hands to `fiber-restart.service`; the converge test checks the chain, with the
restart made a mark, and passes (commit `b9c9bbb`, CI run 44241706037 green). `just check` and the
converge test pass on the computer (commit `ab9671d`). Its CI run 44215459393 failed in the converge
test's cleanup, not in the agent: `rm -r /run/fiber-test` raced with `socat` taking its links away
as it ended. The next run, on `5d3fbad` with the same code (44215720443), is green. The test now
waits for `socat` first; pushed with T34's fixes (`2a04dff`, CI run 44219055224 green).

- [x] `docs/front-panel.md` first: the pages, what the buttons do, the menu, what covers the pages
- [x] The pages: the name, the addresses and the time; the components and their state; the power
      source and the voltages; the thermometers. The radio's page comes with T26
- [x] The menu, with `tower-hmi`'s menus: about (the versions); restart (D23:
      `fiber-restart.path` and `.service` in the agent role). Pairing comes with T26, setup from
      the phone with T29
- [x] While an apply runs, its progress (from `/run/fiber/platform/status.json`); a client's
      message over the pages
- [x] A stored picture of every page, compared in the tests
- [x] On a FIBER, with T20's driver: the buttons move through the pages (2026-11-19)

- Needs: T20.
- Done when: the pictures match, and on a FIBER the buttons move through the pages.

### T31. Examples (M7)

Done 2026-11-20 (`877ce39`, the TOWER flow `ef888b3`, `b79eb8d`; CI runs 44262065157 and
44682874771 green, the converge test with every example in it).
Checked: in CI, step 10c of the converge test runs each example against the agent (the shell, the
Python, the Rust and the three flows, what the flows ask for read on `fiber/cmd`). On the FIBER of
T2: `request.sh` and `request.py` answered `ok` (a message on the display); `thermometers.py` and
the Rust example print the three probes on ports 1, 2 and 5 (22.8 to 22.9 °C, 2026-11-20); the
button flow beeped on a hold of *enter* and the alarm flow fired from a probe warmed by hand to
30.75 °C (2026-11-19, the maintainer heard and saw both); the TOWER flow put "button:0 / clicked"
on the display for a real node's click (2026-11-20). Found on the way: Node-RED gives every
function node a `node` of its own, so a flow is now run in a real Node-RED before it is pushed;
the alarm's message could not be taken off the display, which became D26 and T42. Not run on a
FIBER: the Rust example's alarm (the converge test runs it).

- [x] `docs/examples.md` first: each example, what it shows, how to run it on a FIBER
- [x] The command line: `mosquitto_sub` and `mosquitto_pub`, and a request with its answer
      (`examples/shell/request.sh`)
- [x] Python, with Debian's `python3-paho-mqtt`: the thermometers as they change, and a request
      with its answer (`examples/python/`)
- [x] Rust, with `rumqttc` as the agent has it: a project of its own (`examples/rust/`, its own
      lock file), built, linted and audited by `just check`, built for the FIBER and run in the
      converge test
- [x] Node-RED flows to import: a thermometer above a limit puts a message on the display and
      sounds the buzzer; the *enter* button sounds a beep. Each with its own broker node, so it
      imports into any Node-RED. In the converge test they are deployed through Node-RED's API,
      and what they ask the agent for is checked on `fiber/cmd`
- [x] Node-RED: what a TOWER node sends (`tower-nodes.json`): a click shows the node's name and
      beeps twice; the thermometers by name; a node's LED set. In the converge test, a click
      published as the agent would is checked on `fiber/cmd` and on the display
- [x] On a FIBER: each example once (with T2)

- Needs: T17 to T21 (the topics they use); T26 for the TOWER node's flow.
- Done when: every example runs in CI, and once on a FIBER.

### T34. Review of the night's code (M2 to M4)

Done 2026-11-18, commit `2a04dff`. Checked: `just check`, the roles' lint and the converge test
on the computer, and its CI run (44219055224) is green. An independent review read the code of
T17 to T21 (`54cb19e..ab9671d`) for defects that show at run time. It found nine; all are fixed:

- [x] **The agent role took over the owner's login.** FIBER Setup suggests the login user name
      `fiber`, and the role's user task would have given that account `nologin` and another
      home, and the uninstall would have said `userdel fiber`. The agent's user is
      `fiber-agent` now; the converge test makes a login `fiber` first and checks it is left
      alone
- [x] **The command line reused request ids** within one command (`fiber leds red`,
      `fiber ports off 1 2`), and the agent dropped the repeats: each request has its own id
      now; the converge test switches two ports with one command
- [x] **A long broker outage could leave the agent without its subscription to `cmd`:**
      rumqttc queued the publishes made while the broker was down, and a full queue kept the
      subscription from going out. Publishes while disconnected are dropped now, as the comments
      said they were
- [x] **A probe unplugged while the agent was not running stayed retained:** the agent reads
      the retained `thermometers/+` back and clears those no round finds
- [x] **A failed backlight write was not tried again** (udev may give the PWM's files to the
      group `gpio` only after the export): it is tried every second
- [x] **A probe moved to a lower port was reported on its old one** for about 100 s: it counts
      on the port where it reads
- [x] **The apply's status named the next component with the number of the finished steps:**
      it names the step that runs, from 1, as its doc comment says; a `running` status older
      than 2 hours (an apply that was killed) no longer covers the display
- [x] **Requests wait while a chip is flashed,** which `docs/mqtt-api.md` did not say: it says
      so now
- [x] **`firmware/north` was listed but is never sent:** the docs say it comes with T26
- [x] The converge test and CI pass with the fixes

### T35. The Rust toolchain off Dependabot's list (D21) (M0)

Done 2026-11-18, commit `1998121`. Checked: its CI run (44239942412) is green, and Dependabot ran
twice under the new settings, green (44239953437, 44239953577), with no run for the toolchain.
Pull request #1 is closed with a comment that names D21, and its branch deleted.

The toolchain moves with the TOWER pin and nothing else (D21).

- [x] `.github/dependabot.yml`: the `rust-toolchain` entry taken out, and its comment says why
- [x] Pull request #1 (1.99.1 to 1.100.0) closed, with a comment that names D21

### T36. What the first bench run found (M1, M2)

Done 2026-11-19: all five fixes, found on the FIBER of T2 and tried there with releases built by
hand (`0.1.0-bench.2` and `.3`). Checked: `just check`, the roles' lint and the converge test on the
computer, the FIBER, and CI run 44516902698, green. Commit `cee666c`, with the averaging and the
apply's hand-over in it; pushed with the rest of the bench's commits (`a3ea469..2bdc6fd`).

- [x] **The south bridge read the wrong calibration word** for its voltages: `VREFINT_CAL` is at
      0x1FFF 756A; 0x1FFF 7568 is the temperature sensor's `TS_CAL1` (1662 and 1048 on the
      chip, read through its bootloader). Every voltage was 1.59 times too low (T16). On the
      FIBER since: input 13.6 V, the source `poe`
- [x] **ChirpStack refuses a password shorter than 8 characters,** and FIBER Setup suggests
      `fiber`: the component failed at every try with "non-zero return code". The role now fails
      before it sets anything, saying what is wrong and what to do; the converge test tries it
      with `fiber` first (T9). What FIBER Setup should do: D25
- [x] **npm kept everything it downloaded:** 127 MB in `/root/.npm` and 90 MB in
      `/var/lib/node-red/.npm`, on 8 GB of eMMC. Each npm call gets a cache of its own, removed
      after it; the converge test checks that none is left (T8)
- [x] **After an update, a waiting apply ran the old release's roles:** the apply service's
      process, started by release 0.1.0 and waiting to try again, served the request of the
      next release's installer with its own roles. It now hands the process over to the current
      release's program (`exec`) before it runs again for a new request; a test for which release
      takes over (T6, T10)
- [x] **A single voltage reading is too noisy for the 0.05 V rule:** `power` went out 38 times
      in 2 minutes. The agent averages the last 8 readings (T17)
- [x] The converge test passes with them, on the computer (2026-11-19)
- [x] CI passes with them (44516902698)
- [x] On the FIBER (`0.1.0-bench.3`): 3 messages on `power` in 2 minutes (the retained one, then
      once a minute), where there were 38; the apply with the new npm tasks changes nothing. That
      a fresh install leaves no npm cache is for the converge test to show

- Done when: the converge test and CI pass, and the step before is seen on the FIBER.

### T37. No battery: `power` says `null` (M2)

Done 2026-11-19, commit `4c1a735`, with T38; CI run 44532823673 green. On the FIBER, with no cell fitted, the battery read
1.7 V and was shown as a voltage; a Li-Ion cell that works never reads under 2.5 V, so below 2 V
there is none. On the FIBER since (`0.1.0-bench.7`): `"battery": null` on `power`, "no battery"
from `fiber power`. On the way: whether `power` moved compared the input exactly once the battery
was `null`, which would have published every 0.01 V; it compares each voltage by 0.05 V now.

- [x] The agent: a battery below 2 V is `null` on `power` (the topic already allows it), the
      source not changed by it (`Volts::cell`)
- [x] `fiber power`, `fiber status` and the power page say "no battery"
- [x] `docs/mqtt-api.md` and `docs/cli.md` say so; tests

- Done when: the tests pass, and on the FIBER `power` has `"battery": null`.

### T38. The front panel: faster to answer, and drawn with symbols (M4)

Done 2026-11-19, commit `4c1a735`, with T37 (CI run 44532823673 green): the maintainer looked at the pages on the FIBER
(`0.1.0-bench.7`) and pressed the buttons, and said good. Measured first: a full redraw takes 91 ms
the agent's way (a write per 3-byte packet at 400 kHz), where the ST7920's datasheet allows no less
than about 83 ms (72 us an instruction, 1152 of them); a write per row took 79 ms and a whole
picture at 1 MHz 40 ms, both by packing packets closer than 72 us, so they were not taken. The
slowness was mostly that a click is recognized on the release: the page turns on the press now.
`just check` passes.

- [x] *Up* and *down* turn the page on the press (and on the repeats of a hold), not on the
      click; *enter* stays on the click, to tell it from a hold. The first press after the
      backlight dimmed still only lights it, and nothing else of that press acts
- [x] The LCD driver sends only the 16-pixel words of a row that changed
- [x] The pages drawn again: icons of our own (`tower_hmi::Image`), page dots in the title bar,
      the clock and the readings in bigger fonts, a mark for each component's result, the
      battery's level, a progress bar for an apply; stored pictures for each, looked at as PNGs
      on the computer before they went on the FIBER
- [x] `docs/front-panel.md` as it is now
- [x] On the FIBER: the maintainer looks, and presses (2026-11-19: good)

- Done when: the pictures match, and on the FIBER the pages look right and turn as the button
  goes down.

### T39. The front panel shows local time (M4)

Done 2026-11-19, commit `4e513a2`, CI run 44538912753 green: on the FIBER (`0.1.0-bench.8`) the maintainer looked and
asked for it to be pushed. The FIBER page showed the time in UTC; FIBER Setup sets a time zone (Europe/Prague on the
bench), in `/etc/localtime`, which the agent's user can read. Read with `tz-rs` 0.7 (pure Rust, no
`unsafe`, no dependencies), which also follows the TZif file's closing rule
(`CET-1CEST,M3.5.0,M10.5.0/3`). `just check` passes. Seen on the way, not from this change: four
"unsound" advisories against `heapless` 0.9.3 (2026-11-18), through `cobs`, `postcard` and
TOWER's crates; allowed as warnings by the audit; 0.9.4 is out.

- [x] The agent reads the zone from `/etc/localtime` (TZif, with its rule for the years after its
      last transition), again when the link or its file changes; UTC when there is none
- [x] The FIBER page: the local time and the zone's abbreviation (`CET`, `CEST`); the day too
- [x] Tests (the FIBER's own Europe/Prague file: winter, summer, 2040 from the rule, a link to
      nothing), the stored picture, `docs/front-panel.md`
- [x] On the FIBER: the local time (the maintainer, 2026-11-19)

- Done when: the tests pass, and the FIBER shows its local time.

### T40. `heapless` 0.9.4: the advisories of 2026-11-18 (M0)

State (2026-11-19): started, on the maintainer's word. RustSec published four "unsound" advisories
against `heapless` 0.9.3 on 2026-11-18 (RUSTSEC-2026-0576, -0578, -0579, -0581: `IndexMap::truncate`,
`SortedLinkedList::zeroize`, `Deque` from `TryFrom`, `Deque::make_contiguous`). It comes in through
`cobs`, `postcard` and TOWER's crates; the audit lets such warnings pass, and 0.9.4 is out.
Done 2026-11-19, commit `0dec9af`, CI run 44541931261 green. The south bridge's image changed with it
(`0x66695049` to `0x71f9caeb`, still 16224 bytes): a FIBER that gets this agent writes it to its
south bridge. Not installed on the bench's FIBER, whose south bridge the CM4 cannot reach until
its power cycle (T2): install it there after that.

- [x] Every lock file that has `heapless` 0.9.3 moved to 0.9.4, and nothing else moved (the
      host workspace's and the south bridge's; the examples and the radio spike have none)
- [x] `cargo audit` names it no more; `just check` passes, with the south bridge's size
- [x] CI (44541931261)

- Done when: the audit is clean of these four, and CI passes.

### T23. The radio's command layer and the packet codec (M5)

Done 2026-11-19: the packet codec in `crates/tower-air` (`packet`), the radio's commands in a new
crate, `crates/subghz` (`fiber-subghz`, `no_std`, no dependencies, over a bus trait the firmware
fills with the SUBGHZSPI), the `Radio` trait for T24, and the spike on the two crates as the test
firmware, with T23's receive flow. Checked: `just check` (the codec against every capture, the
commands' bytes against the spike's, the thumbv7em builds), and on the bench frames both ways with
a Core Module r2 through the crates. Commits `082a451`, `91ef7db`, `c43abf4`; CI run
44550531048 green. Found on the way: the bit rate's word is 53 287, not the spike's 53 286.

- [x] The packet codec in `fiber-tower-air`, as pure functions tested against the captures of
      T22. To send: length, frame and CRC, whitened. To receive: the length byte as soon as it
      is in (how many bytes follow), then the rest, de-whitened and checked (`packet::encode`,
      `packet_len`, `decode`; every capture passes, and the encoder makes a captured packet byte
      for byte)
- [x] `crates/subghz`: the radio inside the STM32WL over a bus trait: standby, the regulator,
      the TCXO, the calibrations, packet type, frequency, GFSK modulation and packet settings,
      the sync word, the buffer, interrupts, signal strength of a packet and of the channel, the
      low-power PA (+14 dBm at most, the limit of the 25 mW band), receive and send; the RF
      switch as a trait of its own. Laid out so that LoRa is another packet type and not a
      rewrite (D4). Tests: the bytes of each command, against the spike's, which the bench
      proved. One difference found: the bit rate's word is 53 287 (32 x 32 MHz / 19 216.6,
      rounded); the spike sent 53 286, a slip of 0.002 % in its comment's arithmetic
- [x] The spike on the two crates: the receive flow (the sync word, the length byte two byte
      times later, the rest when it is in, read, receive again), and sending; frames both ways
      with the Core Module r2 (`radio_beacon` as node, then as sniffer, flashed over its FTDI):
      every frame of the node passed the codec (20 in 20 s, none missed, -75 to -77 dBm), and the
      sniffer took every frame sent (14 of 14: -100, -87 and -83 dBm from -3, +10 and +14 dBm),
      the FIBER's antenna still off
- [x] The `Radio` trait the gateway is written against: send a frame, receive one with its
      signal strength, set the channel (`fiber_tower_air::radio`, async; its first user is T24)
- [x] `docs/firmware/radio.md` and `docs/architecture.md` (the new crate) as it is then

Watch out: this radio gives a signal strength and nothing like the SPIRIT1's link quality
numbers, so our messages carry the strength alone.

- Needs: T22.
- Done when: the codec passes every capture, and the test firmware exchanges frames with a Core
  Module through it.

### T41. A click on every press of a button (M4)

Done 2026-11-19, commit `a3acab3`, CI run 44577573971 green. Checked: `just check`, and on the FIBER (bench release
`0.1.0-bench.9`, after the power cycle) the maintainer hears a click on each press.

- [x] A short click of the buzzer as a button goes down, the press that only lights the backlight
      too; never over a pattern that sounds (a press must not cut an alarm short): 25 ms,
      `Pattern::Click`, not one a client can ask for
- [x] Tests; `docs/front-panel.md`
- [x] On the FIBER: heard (the maintainer, 2026-11-19)

- Done when: the tests pass, and on the FIBER each press clicks.

### T42. A press sends a client's message away (D26) (M4)

Done 2026-11-20 (`1fc485b`; CI run 44577573971 green).
Checked: the tests (the buzzer's silence, the agent's press), `just check`. On the FIBER of T2: a
message sent away with the second press of *up* on a dimmed display (2026-11-19, the first only lit
it), again with one press of *enter* on a simulated alarm; and on release `0.1.0-bench.18` an alarm
("Alarm test / Press any button" for 600 s with the buzzer's `alarm`) sent away by one click of
*enter* 4 s after it began: `display` said `"message": null` at once, and the maintainer heard the
alarm stop at the press.

- [x] `docs/front-panel.md`, `docs/mqtt-api.md` (`display.message`, `display`, `buzzer.beep`),
      `docs/examples.md` first
- [x] A press while a client's message shows or a client's pattern sounds: the message goes,
      the pattern stops (`Pattern::Silence`, the agent's own), `display` says `"message": null`
      at once, and nothing else of that press acts (its click still sounds). On a dimmed display
      the press only lights it, as before, and stops a pattern that sounds; the message goes
      with the next press
- [x] Tests (the buzzer's silence, the agent's press); the alarm example's text
- [x] On the FIBER: a message sent away with a press (2026-11-19; again at 19:36:24 with the
      simulated alarm, one press of *enter*)
- [x] On the FIBER: an alarm stopped by a press (2026-11-20)

- Done when: the tests pass, and on the FIBER a press takes a message away and stops the alarm.

### T43. The address with its network size on the first page (M4)

Done 2026-11-19, commit `d9d44a6`, CI run 44577573971 green. Checked: `just check`, and on the bench's FIBER (release
`0.1.0-bench.11`) the maintainer saw `10.0.0.108/24` on page 1. The size comes from the same
`/proc/net/fib_trie`: the longest `link UNICAST` route that holds the address.

- [x] `docs/front-panel.md` first
- [x] Each local address with the size of the network it is in; an address in no such network
      stays bare. `+N` only when it fits the line (19 characters after the icon)
- [x] Tests: the FIBER's own `fib_trie` as a vector (`agent/src/agent/fib-trie-2026-11-19.txt`),
      two networks of other sizes, the `+N` rule, the stored picture
- [x] On the FIBER: seen on the display (the maintainer)

- Done when: the tests pass, and the FIBER's first page shows `10.0.0.108/24`.

### T44. A press acts at once, also on a dimmed display (D27) (M4)

Done 2026-11-19, commit `0d543dd`, CI run 44577573971 green. Checked: `just check`, and on the bench's FIBER (release
`0.1.0-bench.12`): dimmed, the backlight's PWM reads 20 % (200 000 of 1 000 000 ns, 1 kHz); a
message lit it to 80 % at once, and one press of *enter* sent it away; the first press on a
dimmed display acts ("it works well", the maintainer).

- [x] `docs/front-panel.md`, `docs/mqtt-api.md` first
- [x] The backlight dims to 20 % (or stays at its brightness, when that is lower)
- [x] A press acts at once, dimmed or not, and lights the backlight; a client's message lights it
      as it arrives; a press sends a message away, dimmed or not
- [x] Tests: the agent's front panel and press tests, the display's duty
- [x] On the FIBER: a press on a dimmed display acts; a message lights the backlight

- Done when: the tests pass, and on the FIBER the first press on a dimmed display acts.

### T45. An LED test at the south bridge's start (M2)

Done 2026-11-20 (`a836f50`, `3e60968`; CI run 44590725201 green).
Checked: the tests of `crates/south-core`, `just check`. On the FIBER of T2: the agent wrote the
image; the animation shown at 19:46:23 and 19:49:39 on 2026-11-19, and on 2026-11-20 after the
agent wrote the south bridge's image `0xb79f9cb6` and once more after a 50 ms pulse on its reset
(12:34:39, `"reset":"pin"`): the maintainer saw every port light red, green and amber in order and
go dark from port 8 back to 1. The power LED keeps its own pattern.

- [x] The first form: docs, `crates/south-core`, tests, `just check`, written on the FIBER
- [x] The animation: the docs first, then `crates/south-core` and its tests, `just check`
- [x] On the FIBER: the agent writes the new image (2026-11-19, 19:27:53)
- [x] On the FIBER: the maintainer sees the animation (2026-11-20)

- Done when: the tests pass, and on the FIBER the maintainer sees red, dark, green after a start.

### T46. A client's message shows at once (M4)

Done 2026-11-19, commit `a62cbbd`, CI run 44590725201 green. Checked: `just check` (a test that fails without the fix), and
on the FIBER (release `0.1.0-bench.15`) the alarm's message comes with its beep (the maintainer,
19:41:49). The cause: the agent drew the display on its tick, once a second, and on a press, but
not after a request, so a message waited up to 1 s (and about 90 ms more to reach the LCD) while
the buzzer started at once.

- [x] The agent draws after every request, as after a press
- [x] A test: the picture shows the message as soon as the request is handled, between two ticks
      (it fails without the fix)
- [x] `just check`
- [x] On the FIBER: the alarm's message and its beep together

- Done when: the test passes, and on the FIBER the message comes with the beep.

### T24. The frame codec and the gateway's flow (M5)

Done 2026-11-19 (the frame codec `8ec3c7b`, `17ca877`; the flow `7338409`, CI run 44615462418
green).
Checked: `just check`, the 11 flow tests and the 32 frames of a real Core Module through the
gateway (each message taken in once, each copy answered). Not run on a FIBER: that needs the
north bridge's firmware (T25). Pairing over the air is T47. Settled on the way: `recv` receives
until its deadline and passes over what it does not take in (TOWER's takes one frame a call); a
`Clock` trait beside `Radio`, a receive with a deadline being a race of the two; the watermark
behind a `Watermark` trait (T25 keeps it in flash); the counter locked until the agent gives the
floor the firmware last reported (no other record is kept on the north bridge, so a lost
watermark looks like a first start); the agent adds each node with its key and last counter
(D8).

What TOWER's own gateway does inside its firmware, written again over our radio. Every decision
about security stays TOWER's code (D1).

- [x] The frame, as TOWER's `firmware/src/radio/frame.rs` has it: `fmt_type | flags | src(4) |
      dest(4) | counter(4) | [bulk_idx(3)] | payload | tag(8)`; the clear header is
      authenticated, the payload encrypted; the nonce from `tower-net`; AES-128-CCM from
      `tower-radio`, over an AES in software (`fiber_tower_air::frame`, `SoftAes` over `aes` 0.9;
      RFC 3610's packet vector 1 passes through it; the 74-byte MTU checked against
      `tower_protocol` at compile time)
- [x] The vectors: frames of `net_confirmed` from a real Core Module, captured, opened with its
      known key (32 frames, 2026-11-19, `crates/tower-air/tests/net-confirmed-2026-11-19.txt`):
      each opens, `msg NNN\0`, the counters one after another from 0xB801, each message sent 3
      times as the same frame (no acknowledgement); none opens under another key
- [x] `docs/firmware/radio.md`: the gateway's flow, before its code
- [x] The gateway's flow over `tower-net` (`fiber_tower_air::gateway`): only nodes it knows; the
      replay rule; confirmed delivery with an acknowledgement (the counter it answers, the signal
      strength, the "more waiting" flag); the transmit counter with its reserve, locked until the
      agent's floor; one waiting message for each sleeping node, sent when the node next speaks
- [x] The duty-cycle budget for EU 868 from `tower-radio`; the channel as a setting (the band is
      EU 868 only: US 915 needs hopping, not planned)
- [x] Messages to nodes (`Set`, `Time`, `Describe`) and from them (`Info`, `Report`, `Event`)
      pass through untouched: the agent reads them, the firmware does not
- [x] Tests on the computer (`crates/tower-air/tests/gateway.rs`, 11): the flow against a made-up
      radio and clock sharing one time (a lost acknowledgement, a replay, a node the agent keys
      again, unknown and forged frames, a waiting downlink heard and not heard, the watermark,
      the duty cycle), and the 32 captured `net_confirmed` frames through it

Watch out: the parts copied in spirit from TOWER (`radio/frame.rs`, `radio/net/mod.rs`,
`radio/net/pairing.rs`) are what the drift report of T27 watches. Left for later: frequency
hopping (US 915), the remote shell, bulk transfer.

- Needs: T23.
- Done when: the vectors pass, and the flow tests cover the three cases above.

### T25. The north bridge firmware and its link (M5)

Done 2026-11-20 (the link `55771c8`, `8b6ebb8`; the firmware `69adb72`; on a FIBER, `Go` and the
slice's end `671a605`; CI run 44710914519 green in every job).
Checked: `just check` (the north job: fmt, clippy, rustdoc, the TOWER pin and the drift report's
list); on the FIBER of T2, release `0.1.0-bench.18`: the agent writes the firmware through the
bootloader and has it answering 2 s later; its `Hello`, its `Status` every 10 s, the agent's
`Settings` and nodes taken; two TOWER Core Modules at the pin paired, their clicks passed on (40 of
40, then 15 and 15 alternating, all at the first try), a `set` delivered after a node's uplink,
the node's counters kept across a power cycle. Found on the FIBER and fixed: started by the
bootloader's `Go` it hung at its first interrupt (`set-vtor`); a packet still arriving when a
100 ms slice ended was cut off (19 of 20 at the first try before; the radio trait now takes the
deadline). The north bridge's `Status` counts 43 frames passed over in 584 s, not looked into
(they may be other networks' frames). The 24-hour run and a replay on air are T27's.

- [x] `docs/firmware/north-link.md` first: `Hello` (who it is, its image's CRC, the
      personalities it has and the one that is active, why it reset), `SetPersonality`, the
      settings (the gateway's address, the band, the channel), nodes added, removed and listed,
      the block of transmit counters, a message queued for a node or dropped, pairing opened and
      cancelled, what a node sent (its address, counter, signal strength, bytes), how a
      transmission ended, the radio's numbers. A schema tag of its own
- [x] `firmware/north`: a workspace of its own for `thumbv7em-none-eabi`; the M4 core only; the
      clock from the TCXO; USART1 at 115200; the random number generator for pairing; the
      watchdog; the stale "empty" flag cleared at start (built, not run)
- [x] It keeps no list of nodes: after every `Hello` the agent sends the settings, the counters
      and the nodes. It passes each uplink on before it takes the next frame in, so it never
      acknowledges what it could not pass on
- [x] The one thing it keeps: the transmit-counter watermark, in two pages of flash, each value
      written with its complement
- [x] The personality switch, with `TowerFsk` as the only one for now (D4)
- [x] A CI job (build, clippy, rustdoc), and a check that its TOWER revision is the root
      `Cargo.toml`'s (`just check-north`)
- [x] On a FIBER: written through the bootloader (by the agent, and by `hil/north_flash.py`), it
      says `Hello`, takes `Settings` and a node from the agent, and passes on a Core Module's
      frames (2026-11-20, see T26)
- [x] Started by the bootloader's `Go` as well as by a reset: `cortex-m-rt`'s `set-vtor`
- [x] A frame that begins before a receive's deadline is received to its end, not cut off: the
      radio trait takes the deadline, and the firmware stops at it only while no sync word was
      heard; a test in the made-up air with a frame across a slice's end; on a FIBER, the share
      at the first try measured again (19 of 20 before)

- Needs: T14, T15, T24.
- Done when: the firmware runs on a FIBER, says `Hello`, and takes its settings from a test
  program.

### T47. Pairing over the air (M5)

Done 2026-11-19, commit `ddf6d39`, CI run 44618074937 green. Checked: `just check`, and 7 tests against a
joining node made up from `tower_net::handshake` (as a TOWER node runs it): the whole handshake
(the same link key and code at both ends, the answers 20 ms after each frame), a wrong
confirmation, a lost nonce (a fresh key pair for the next try), who may join (a known node, a
reserved address, the gateway's own, another handshake version), the window, nothing answered
before the agent's floor, and the keyed join (answered, a replay refused, switched off, an
unknown node). Not run with a real Core Module: that is T26's check (M5: TOWER nodes pair with
the FIBER). In `crates/tower-air`, `gateway::pairing`: the agent opens a window
(`Gateway::open_window`), the firmware calls `Gateway::pair` in slices, and adds the node it
returns; the random numbers through an `Entropy` trait (the STM32WL's generator in T25); the
refusals for the agent to tell (`take_join_refusal`), as TOWER logs them. The test air moved to
`crates/tower-air/tests/common/`. `zeroize` is a direct dependency now (to wipe the window's key
pair slot, as TOWER does; already in the lock through `tower-net`); the spike's lock followed.

Split off from T24 (2026-11-19). TOWER's `firmware/src/radio/net/pairing.rs` written again over
the gateway of T24: the window the agent opens, the X25519 key agreement, the commitment round,
the six-digit code, and the keyed join of a known node. Every decision stays `tower-net`'s
(`pairing`, `handshake`).

- [x] Read `pairing.rs` and `tower-net`'s `pairing` and `handshake`; write the flow into
      `docs/firmware/radio.md` first ("Pairing a node")
- [x] The pairing host over the T24 gateway, and the keyed join inside `recv`; the random numbers
      from the STM32WL's generator through a trait
- [x] Tests: a node joins against a made-up radio; a wrong confirmation tag pairs nobody;
      pairing again (removed first, a new key, the lane started again)

- Needs: T24.
- Done when: the tests pass; a real Core Module pairing with a FIBER is T26's check (M5).

### T49. `fiber radio remove` and `fiber radio rename` (M5)

Done 2026-11-21 (`4ea31f1`; CI run 44901139253 green in every job).
Checked: `docs/cli.md` first; the lookup of a node by its address (any case, with or without
`0x`) or its exact name in the retained node topics, and what the commands print, in tests; clippy,
`just check`, and the commit alone (without T48's changes beside it) built and tested in a worktree
of its own. On the FIBER (2026-11-21, bench.20): `fiber radio rename button:0 door` and back; `fiber
radio remove 0xc58d0464`, then the node paired again through its console (code 540160) and named
`button:1` again by its `Info`; an address the FIBER does not have ends with 1 and says so.

- [x] `docs/cli.md` first: `fiber radio remove NODE` and `fiber radio rename NODE NAME` (NODE its
      address or its name), what they print, their exit statuses
- [x] The two commands, through the requests the agent has (`radio.node_remove`,
      `radio.node_rename`); tests of the lookup (an address in any case, with or without `0x`, a
      name exact, an unnamed node not found by the empty name) and of what they print

- Done when: both are documented, built and tested, and `just check` passes.

### T15. `fiber-flasher` (M2)

Done 2026-11-21. Checked on a FIBER: `fiber firmware chip` reads both chips (`0x453` and
`0x497`) and refuses while the agent holds the port; the agent wrote and verified the south bridge
three times (about 6 s each); a flash stopped hard at page 22 of 64 (the agent killed) left the
chip in its bootloader, and the next start flashed it again by itself (2026-11-19). The power cut
(2026-11-21, bench.20): `fiber firmware flash north` (22 s), the FIBER's power cut at about block
8 of 252 (15:50:44). After power-on the agent started at 15:51:28, found the north bridge silent
at 15:51:57 (its 30 s), wrote it again (vector table at 15:52:19) and started it; `fiber firmware`
then showed the north bridge running `0xc3703756`, the image carried, and `fiber radio` both
nodes, with sending no longer held back. Tried on the north bridge, whose write is long enough to
cut by hand; the south bridge's 6 s write goes through the same flasher, and its hard stop was
recovered the same way. No code changed: the record only (`1de01d5`, CI run 44921498244 green).
Earlier (2026-11-18): `crates/flasher` is built and its 11 tests pass against the simulated chip: the image written and started; another chip, readout
protection and a bad image refused before anything is erased; three attempts with BOOT0 held
longer; a write cut short by a power cut leaves the chip waiting in its bootloader, and the next
write puts it right; a reset after a first write lands in the bootloader again (why it leaves
through `Go`); a byte that reads back wrong stops it before the vector table; the port lock.
Settled: the crate is the engine, behind two traits (the serial port and the two lines); the
adapters to the real serial port and GPIO lines come with the agent (T17), which owns them.

Writing a microcontroller's firmware from the CM4, in a way that cannot leave it dead.

- [x] The chips: product id `0x453` (STM32C031, 16 pages of 2 KB) and `0x497` (STM32WL55, 128
      pages of 2 KB). Any other id is refused before anything is erased
- [x] The reset lines behind a trait: NRST is pulled low or let go, never driven high; BOOT0 is
      driven. Entering the bootloader is tried a few times, holding BOOT0 longer each time
- [x] The serial port: 115200 baud with even parity for the bootloader, and back to no parity
      for the firmware
- [x] The commands: Get, Get ID, Read Memory, Write Memory (at most 256 bytes, in multiples of
      8), Extended Erase by a list of pages, Go. No mass erase
- [x] The image is checked before anything is erased: its size, where its stack starts, where
      its reset vector points
- [x] The block with the vector table is written last, after everything else was read back and
      compared. A flash that is cut short then leaves a chip that waits in its bootloader, not
      one that starts half a program
- [x] It leaves through `Go`, not through a reset: after a first flash the chip still believes
      its memory is empty and a reset lands in the bootloader again
- [x] The option bytes are read and reported (`nBOOT_SEL`, `nSWBOOT0`, readout protection), and
      a chip with readout protection is refused. The flasher never writes them
- [x] Progress is reported to the caller, nothing is printed; an error type of its own
- [x] A simulated bootloader for the tests that models the two lines, the "empty" flag, and the
      refusals a real one gives
- [x] A lock, so that a command run by hand keeps off a serial port the agent is using
- [x] On a FIBER: both chips' identity is read; a test image is written to the south bridge and
      verified; a write stopped hard in the middle, then recovered (2026-11-19)
- [x] On a FIBER: the same with the power cut in the middle (the north bridge, 2026-11-21)

Watch out: a write of the STM32C0's option bytes that is cut short can leave the chip with
readout protection on and its bootloader out of reach, which only SWD can undo. That is why only
the south bridge firmware changes them, once (T16).

- Needs: T2 (the bootloaders answer).
- Done when: the three steps on a FIBER pass.

### T48. A review of the radio code written without hardware (M5)

Done 2026-11-21 (`b45d3b1`, and `560f816` for the lost `HelloRequest` found on the bench; CI run
44921498244 green).
Checked: `just check` with every fix and its test; on a FIBER (bench.20) fix 2, and the fix of the
lost request it brought out, below. Not tried on a FIBER: fix 1 (a message during a pairing
handshake, now a step of T27's bench run) and fix 4 (a power cut timed to a watermark write).
Started at the maintainer's word. The agent's radio service, the north link,
the gateway and the north bridge's firmware were written in two days, mostly without a FIBER; the
bench found two bugs in them (the start after the bootloader's `Go`, frames cut off at a slice's
end, T25). A reviewer that did not write them reads them for more, the error paths the bench does
not reach above all; each finding is checked here before anything changes.
The review came back the same day with six findings, each checked here against the code (no nonce
reuse and no replay found; the counter, its floor, the watermark's logic, the flash path and the
replay floor read sound). All six are real:
1. **The link gives up too soon:** 3 tries of 200 ms (600 ms), then `Lost` and the port closed for
   5 s; a turn of the firmware's loop is longer when a pairing handshake runs (500 ms and up to
   3.88 s) or a downlink goes unanswered (about 0.7 s). A `Paired` sent meanwhile is lost: the north
   bridge holds a node the agent never heard of. Fix: 6 tries of 1 s, then that message alone is
   dropped and said; the link stays (30 s of silence still means it stopped).
2. **A `Hello` after a lost link is not a fresh start:** the agent resets the north bridge only
   before its first `Hello`, so after a reconnect it still holds its nodes, a pairing window and
   what waited; a node removed meanwhile, or a window cancelled, stays. Fix: a `HelloRequest`
   resets the north bridge, so every `Hello` is a fresh start, as the agent already treats it.
3. **A node's queue can jam:** `node_add` with a new key makes the north bridge drop what waited,
   while the agent still counts it as on the north bridge; the same after a `Queue` refused. Fix:
   then the item goes back to waiting in the agent.
4. **A watermark record cut short** by a power cut may read as a double ECC error, which raises an
   NMI; no handler: a reset loop that a flash does not cure (the watermark pages are not erased).
   Fix: an NMI handler that clears the ECC flag, and the record counted as torn. Not tried on a
   chip.
5. **A node could pair into a full table** when a node is added while a window is open. Fix: the
   agent refuses `radio.node_add` while a window is open.
6. **The nodes' counters are not saved when the agent stops** (`flush` is never called, nothing
   handles `SIGTERM`). Fix: on `SIGTERM` and Ctrl+C the agent saves them before it ends.
Docs first (`north-link.md` for 1 and 2, `mqtt-api.md` for 5, `north.md` for 4), then each fix with
a test where one can show it. Done the same day:
1. `north.rs`: 6 tries of 1 s, each with the same `seq` (an answer to any try settles it); a
   message unanswered after them comes up as `Unanswered` and is dropped, the link stays; a
   refused one comes up as `Refused` with the message it refuses, and a `Done` says nothing. Tests:
   a message during a turn of 4.4 s, answered late, settles with nothing said; one never answered
   is dropped after 6 s and said, the link ending only at 30 s of silence.
2. The firmware resets on `HelloRequest` (the counter resumes at its watermark, as at any start);
   the agent's simulated north bridge forgets its nodes there too. And on `Lost` the agent forgets
   the north bridge's last `Hello`, so one that stays silent after the reconnect gets its firmware
   written, which resets it through its bootloader.
3. `Radio::not_taken`: a `Queue` refused or unanswered goes back to waiting, and a node given a new
   key by `radio.node_add` has its waiting value put back too; both go again with the node's next
   uplink (a test).
4. The firmware's `NonMaskableInt` clears `FLASH_ECCR.ECCD` while a watermark record is read and
   counts the record as torn; any other NMI waits for the watchdog, as before. Not tried on a chip.
5. `radio.node_add` is refused while a pairing window is open (a test).
6. `SIGTERM` and Ctrl+C end the agent's loop (`Stop::End`); it writes the radio's store first
   (`Agent::end`, a test: a counter taken in after the last save is on disk after the stop).
`just check` passes; the north bridge's image is now 64 280 bytes, `0xc3703756` (the south
bridge's is the same). Commit `b45d3b1` (checked alone in a worktree of its own first), CI run
44912813511 green in every job. Left: the fixes on the next bench (the agent writes the new
firmware by itself). 2026-11-21, the bench back (the J-Link taken off): release `0.1.0-bench.19`
(`a005aff`, north image `0xc3703756`) goes onto the FIBER, which ran bench.18 (north `0xdab1a01a`);
the agent should find the north bridge on another schema tag and write it. It did (in about 22 s),
and then heard no `Hello` for 6 minutes: "the north bridge does not answer", sending held back,
while its `Status` came every 10 s. A restart of the agent brought the `Hello` at once. So the
`HelloRequest` sent right after the write was lost (the north bridge still starting after `Go`;
it was reset by nothing, and its own `Hello` at the start had gone while the port was closed), and
the `Status` kept the link from counting as silent: fix 2 of the review made a lost request matter.
Fixed in the agent: a `Status` before any `Hello` on the port sends the `HelloRequest` again (a
test); `docs/firmware/north-link.md` says so. Release `0.1.0-bench.20` carries it: installed, then
the north bridge written again by `fiber firmware flash north`, and its `Hello` came within one
`Status` after the write (15:45:08 to 15:45:21). On it: 20 clicks of the two nodes in turn, all at
the first try (`hil/tower_bench.py clicks`, 0.08 s after each); a restart of the agent and a read of
the north bridge's bootloader (`fiber firmware chip north`, which restarts it), each followed by its
`Hello` at once. Not tried on a FIBER: a message during a pairing handshake (fix 1), a power cut
during a watermark write (fix 4).

- [x] The review: `agent/src/agent/radio/`, `agent/src/agent/north.rs`, the radio parts of
      `agent/src/agent/run.rs` and `daemon.rs`, `crates/tower-air/src/gateway*.rs`,
      `crates/protocol/src/north.rs`, `firmware/north/src/`
- [x] Each finding checked against the code and the docs: all six real (above)
- [x] The docs for 1, 2, 4 and 5
- [x] The fixes, each with its test: 1 and 2 (the link and the firmware), 3 (the service), 4 (the
      firmware's NMI), 5 (the service), 6 (the agent's end)
- [x] `just check`, and the fixes on the next bench (2026-11-21: fix 2 and a lost `HelloRequest`
      after a write, fixed; 1 and 4 not tried on a FIBER)

- Done when: every finding is fixed or answered here, and `just check` passes.

### T50. The documents say what the bench has shown (M7)

Done 2026-11-21 (`0598fbc`, CI run 44921999971 green). Checked: every change against the dated
records in `TASKS.md` and `docs/bench-checks.md`; `just check`. Started while every other task waits for the bench, the first
release (D24) or a reading by the maintainer. Many status lines and "not yet" sentences in `docs/` and the
READMEs were written before the bench of 2026-11-19 to 21 and say less than is known now: the
north bridge's firmware "not run on a FIBER", the radio "not run with a real one", the LEDs "not
seen by eye", the examples "not run on a FIBER", the image "not yet in CI". Found with a search for
"not yet", "not tried", "not run" and "Status".
Done the same day, each against the dated records here (what a record does not say was seen is
not claimed: `fiber radio config`, `nodes` and `watch`, a port's LED dark by eye, the fallback by
eye): the README's "Where it stands" ("Nothing has been tried on a real board") and its layout
table; `architecture.md` (its status "design", the north bridge, the agent, the flasher, the
provisioning, `hil/` and the examples in the table, the MQTT reference); `docs/README.md` (the
north link "to come"); `cli.md` (its list of what exists, the north bridge's write, the board's
commands with the thermometers and the north bridge, the radio's); `mqtt-api.md` (the core's,
`firmware/north`, the radio's); `firmware/north.md` (its status and "Not done yet", now "Not tried
yet"), `north-link.md`, `south-link.md` ("Nothing of it is built yet"), `south.md` (the LEDs by
eye), `radio.md`, `firmware/north/README.md`; `examples.md`; `provisioning.md` (its status, the
image's, and "Not yet verified", measured on a FIBER since); `release.md` (the dry run);
`bench-checks.md` (its status, check 5's firmware, the eight masters, the LEDs by eye). Left as
they are: the "draft" marks of the documents the maintainer has not read (T13, T25, T28).

- [x] Each status line and each "not yet" read against `TASKS.md` and the dated results in
      `docs/bench-checks.md`, and listed here with what changes
- [x] Each brought up to date: what was seen on a FIBER, with its date; what is still untried
      stays said
- [x] `just check`, a commit

- Done when: no page says something is untried that a FIBER has shown, and none says more than
  was seen; `just check` passes.

### T13. The interfaces, written first (M2)

Done 2026-11-21: the maintainer agreed the three documents as they stand, asked after they had run
on a FIBER since 2026-11-19 (the agent, the south bridge's firmware and the command line built on
them, T14, T16, T17). Their "draft" marks came off the same day.
Earlier (2026-11-18): waiting for the maintainer to read the three drafts. Written:
`docs/mqtt-api.md`, the board's commands in `docs/cli.md`, `docs/firmware/south-link.md`. Settled
for the drafts: a request carries `op`, as TOWER's gateway API does, not `method` as this task first
said, so that one client shape fits both; the south link's `Desired` has a state for each of the 18
LED lines (in ticks of 20 ms), the agent can ask for a `Hello` at any time (`HelloRequest`), and
`Status` counts the frames the firmware dropped.

Nothing of the agent is written before its interfaces are on paper (D19).

- [x] `docs/mqtt-api.md`: the rules (the prefix `fiber/`, QoS 1, state retained, events not, a
      request on `cmd` as `{id, op, params}` answered on `rsp/{id}` as `{id, ok, data}` or
      `{id, ok, error}`, the `schema` number, the last will), then the topics `status`, `power`,
      `power/event`, `ports/{1..8}`, `firmware/{south,north}`, each with its payload and an
      example, and the ops `ports.power`, `leds.set`, `leds.auto`, `firmware.flash`
- [x] `docs/cli.md`: `fiber agent`, `status`, `power`, `ports [on|off|cycle N]`, `leds`,
      `firmware [status|flash|chip]`, `doctor`; what each prints, and its exit statuses
- [x] `docs/firmware/south-link.md`: the frame, the messages `Hello`, `Desired` and `Status`
      field by field, and the timing (a `Desired` every second, the fallback after 5 s)

- Done when: the maintainer has read and agreed the three documents.

### T14. `fiber-protocol` (M2)

Done 2026-11-21, with T13's documents agreed (it stayed in progress only for them): the tests pass,
both targets build, and the south link it carries runs on a FIBER since 2026-11-19.
Earlier (2026-11-18): built on the draft of `docs/firmware/south-link.md`, and `just check` passes: 11
tests, and the builds for `thumbv6m` and `thumbv7em`. Next: the push and CI. It stays in progress
until T13's drafts are agreed: a change there is a change here. Settled: the schema tag is worked
out as TOWER's is (a structural hash of the postcard schema, names left out, folded to 16 bits), by
code of our own, so it does not move with the TOWER pin; the south link's tag is `0x9a90` now
(`Hello` got `vrefint_cal` for T17); `serde` and `postcard` without their standard library.

The one contract between the agent and the firmware, built by both from the same source.

- [x] The frame: COBS around `type(1) | tag(2) | seq(2) | payload | crc32(4)`, ended by a zero
      byte; the payload is postcard. A decoder that takes bytes as they come, and a check that
      looks at the CRC first, then the tag, then the type
- [x] The schema tag: worked out from the message types when the crate is built, one for each
      link, so that a firmware and an agent from different builds refuse each other. It is ours
      alone and does not move with the TOWER pin
- [x] The south link's messages: `Hello` (who it is, the CRC-32 of its own image, why it reset,
      a fault code, its option bytes), `Desired` (18 LED states and the port mask), `Status`
      (what is applied, the three raw ADC counts, the time since start), `HelloRequest`
- [x] `no_std`, nothing allocated, no growing collections in a message
- [x] Tests: every message there and back; a damaged frame, a wrong tag and a frame with bytes
      left over are refused; a few frames kept as bytes; the crate builds for `thumbv6m` and
      `thumbv7em` in `just check`

- Needs: T13.
- Done when: the tests pass and both microcontroller targets build.

### T16. The south bridge firmware (M2)

Done 2026-11-21, with T13's documents agreed (it stayed in progress only for them). Checked: 16224
bytes, under 24 KB, in CI; on a FIBER the ports and the LEDs follow `Desired` (read over SWD, and
two LEDs red and then green by eye), the fallback 5 s after the agent stops (over SWD). Not tried
on a chip: the one-time write of the option bytes, as the bench's unit had `nBOOT_SEL` = 0
already (a second unit, T2, may have it at 1); the fallback by eye.
Earlier (2026-11-19): runs on a FIBER, flashed there by the agent: its `Hello` names its image, a
`Status` comes every second, the agent's `Desired` goes in (a port cycled and its LED set through
MQTT were answered). One fix from the bench: `VREFINT_CAL` is at 0x1FFF 756A, not 0x1FFF 7568
(`TS_CAL1`), so the first build's voltages were 1.59 times too low (T36). This unit's option
bytes have `nBOOT_SEL` = 0 already, so the one-time write did not run. The pins follow `Desired`,
read over SWD while it ran (the output registers of GPIOA, B and D): all ports on and every LED
green as the agent asked; port 3 off (PB7 low, its LED dark); port 1's LED red; with the agent
stopped, after 5 s, every LED dark but the power LED's yellow line, low for about 150 ms once a
second, and the ports as they were. By eye (2026-11-21, T19): two ports' LEDs red while their
probes had no readings, then green (the maintainer); the fallback not looked at. It stays in
progress with T13's drafts.
Earlier (2026-11-18): built on the draft of `docs/firmware/south-link.md`: `crates/south-core` (6 tests) and `firmware/south`, 16224 bytes of
flash (15.8 KB of the 24 KB), with fmt, clippy, rustdoc and the size in `just check-south` and a CI
job, green since `30fb908` (44202681510). Not run on a chip: not the LEDs, not the ports, not the
ADC, and above all not the write of the option bytes, which is for the bench with a debug probe at
hand. Settled: one tick counter for every LED; the start pattern is the power LED blinking green,
the fallback the power LED blinking yellow with the port LEDs dark; a panic is reported without its
place (3.2 KB); the ADC's longest sample time, for the dividers' resistance. The simulator for the
agent's tests is `fiber south-simulator`, on a pseudo-terminal (made with T17).

The status lights, the power of the 1-Wire ports and two voltages, in at most 24 KB.

- [x] `crates/south-core`: the LED engine (off, on, blinking, by colour, on a 50 Hz tick), what
      happens with a `Desired`, the fallback pattern after 5 s without one, the ports switched
      on one after another at start. Tested on the computer, and built as a simulator on a
      pseudo-terminal for the agent's tests
- [x] `firmware/south`: a workspace of its own for `thumbv6m-none-eabi`, with the linker and
      the profile from T3 (`docs/bench-checks.md`, check 5: `flip-link`, `opt-level = "z"`,
      fat LTO, one codegen unit, `panic = "abort"`)
- [x] The board: USART1 on PA9/PA10 at 115200; the 18 LED lines (low = lit) and the 8 port
      lines (high = on) as `docs/hardware.md` has them; the ADC on PA11, PA12 and the internal
      reference, as raw counts; the watchdog; the 32.768 kHz crystal
- [x] `Hello` at start, with the CRC-32 the firmware works out over its own image
- [x] A start pattern on the LEDs until the agent sends its first `Desired`
- [x] A panic stores a fault code and the address in memory that survives a reset, resets, and
      reports them in the next `Hello`
- [x] The option bytes: read at start; if `nBOOT_SEL` is 1, bit 24 is cleared, once (the value
      then is `0xDEFFE1AA` on a factory part). Nothing else in them is ever touched. The stale
      "empty" flag is cleared at start
- [x] `just` recipes for building and measuring; a CI job: build, clippy, rustdoc, and the size
      against the budget
- [x] `docs/firmware/south.md`

Watch out: no formatting code, no floats: the counts are turned into volts by the agent. The
chip has no EEPROM and keeps nothing: after a reset the agent's next `Desired` puts everything
back. It is fed from the CM4's 3.3 V and is off whenever the CM4 is. T3's skeleton took 15.0 KB;
a panic handler that reads the panic's location costs 3.2 KB of it (every source path in the
HAL), so a panic may have to record its fault code without a location; the HardFault's address
costs 82 bytes.

- Needs: T3, T14.
- Done when: it builds under 24 KB, and on a FIBER the lights and the ports follow `Desired`.

### T51. The first release: 1.0.0 (M1)

Done 2026-11-22, commit `302d078` ("FIBER Platform 1.0.0") and the tag `v1.0.0`, at the
maintainer's word (D24, D29). Checked: `just check`, CI (45000686226), the dry run (45000702216),
the release workflow with its first publish (45001991691); the published files against
`SHA256SUMS` and their attestations; FIBER Setup's catalog pinned to it and tried without a FIBER,
its CI green (45003563950). Not checked: a FIBER written with this release (T12, T32, on the
bench).

- [x] The version 1.0.0 in `agent/Cargo.toml` and the lock file, and in the documents that show
      it (`docs/cli.md`, `docs/provisioning.md`); committed as "FIBER Platform 1.0.0", pushed, CI
      green. The tests' 0.1.0 stays: it is sample data (the seed's bytes are the same in FIBER
      Setup's test)
- [x] The dry run of `release.yml` on that commit passes (45000702216)
- [x] The tag `v1.0.0` pushed; the workflow's gate, build and `publish` job pass, and the release
      is published as the latest: the archive, `install.sh`, the ready-made image, `SHA256SUMS`
      (2026-11-22, run 45001991691; the publish job ran for the first time)
- [x] The published files checked: each against `SHA256SUMS` (all OK), `gh attestation verify` on
      the three files it lists (verified; `SHA256SUMS` itself is not attested, by design). The
      image: 650635620 bytes, 3686793216 unpacked; `install.sh` names 1.0.0 and the archive's
      sha256
- [x] `docs/provisioning.md` says what FIBER Setup writes from now on: the published image of
      1.0.0, no longer the dry run's; `docs/release.md` says the first release was made
- [x] FIBER Setup (T12, T32): its catalog names the installer and the image of 1.0.0 by their
      sha256 and size (`19f2a2c`); `image/components.yaml` is the tag's, byte for byte. Tried
      without a FIBER: `fiber-setup-cli image` downloaded the published image from the catalog's
      address and checked it, `flash --to-file` wrote it with `fiber-install.sh` naming 1.0.0 and
      the installer's sha256, and the seed. Its seven commits pushed, CI green on Windows, macOS
      and Linux (45003563950)

Watch out: a tag is never moved and a published release is never changed (immutable releases), so a
release whose build fails uses up 1.0.0.

- Needs: T2 (the platform ran on a FIBER from a release built by hand, 2026-11-19, see T12), T11,
  D24, D29.
- Done when: release 1.0.0 is published and FIBER Setup's pushed catalog names it.

### T54. Release 1.0.1: the ready-made image with SSH (M1)

Done 2026-11-23: release 1.0.1 published with the fixed image, FIBER Setup names it, and the bench
FIBER came up whole with it. Commits `8accd35` (the fix), `17c4db8` "FIBER Platform 1.0.1"; FIBER
Setup's `4f697ff` and `ae4b649`.
State (2026-11-23): started at the maintainer's word ("release 1.0.1"), after the bench found
1.0.0's image without SSH host keys and with its root not grown (T32, fixed in `8accd35`, CI
green). `17c4db8` "FIBER Platform 1.0.1", its CI and the dry run green; tagged `v1.0.1`, the
release workflow running (45200521519). FIBER Setup's texts and README now say the measured times
(the components in about 3 minutes, the whole in about 15), with its pin, not committed yet.

- [x] CI green on `8accd35` (45194613356)
- [x] The version commit: 1.0.1 in `agent/Cargo.toml` and the lock file, the docs' examples;
      CI green on it (`17c4db8`, 45197557381)
- [x] The release workflow's dry run on it: the image built and its first start tried
      (45197567363, the host keys and `rpi-resize` checked)
- [x] Tagged `v1.0.1`; published, its files checked against `SHA256SUMS` and their attestations
      (run 45200521519; immutable; the image 650 568 860 bytes)
- [x] FIBER Setup's catalog names 1.0.1 (the installer, the image; `components.yaml` is the
      same as 1.0.0's): `4f697ff`, with the measured times in its texts `ae4b649`; pushed, CI green
      on Windows, macOS and Linux (45203147883)
- [x] On the bench: the published image written by FIBER Setup, the first start with SSH
      (2026-11-23; T32 has the times); both Core Modules paired again (gateway `0x11398c09`), 10 of
      10 clicks at the first try

- Needs: T32's fix (`8accd35`).
- Done when: release 1.0.1 is published with the fixed image, and FIBER Setup names it.

### T56. RUSTSEC-2026-0620: `curve25519-dalek` 5.0.0 (M5)

Done 2026-12-06: `0219a2a`, CI green (47614216386), `cargo audit` clean of it.
State (2026-12-06): CI's `cargo audit` failed on `33cdfc3` with RUSTSEC-2026-0620 (2026-11-29):
`curve25519-dalek` 5.0.0, a wrong result of scalar multiplication in its AVX-512 backend, fixed in
5.1.0. It comes through TOWER's pinned `tower-net` and `x25519-dalek` 3.0.0 (the pairing's X25519).
The FIBER (arm64) and the north bridge (Cortex-M4) have no AVX-512, so neither ever ran that
backend; the gate fails all the same. The locks move, not the TOWER pin.

- [x] 5.1.0 in every lock that has 5.0.0: the root, `firmware/north`, `hil/radio-spike`
      (each its version and checksum, nothing else moved)
- [x] The tests that hold the pin (`crates/tower-air`, the agent), the north bridge's build,
      `cargo audit` clean, `just check` (2026-12-06: passed, 258 tests, every lock clean)
- [x] Committed, CI green (`0219a2a`, run 47614216386)

- Done when: `cargo audit` is clean of it, and CI passes.

### T58. The converge test's footprint and Debian's daily timers (M1)

Done 2026-12-06: `87ad57c`, CI green (47617256988).
State (2026-12-06): CI's containers job failed on `72470f7` (a commit of `TASKS.md` alone): the
footprint found `/var/backups/apt.extended_states.0` and `/var/lib/apt/daily_lock`, written by
Debian's own daily timers (`dpkg-db-backup`, `apt-daily`), which fired during the run at 06:08 UTC.
The same job passed on the commits before. Blocks T57 (a release needs green CI).

- [x] The snapshot leaves out `/var/backups`, `/var/lib/apt/daily_lock` and `/var/lib/apt/periodic`
      (`shellcheck` clean; the converge test passes on the computer, 0 paths not accounted for)
- [x] `shellcheck`, the converge test on the computer; committed, CI green (`87ad57c`,
      47617256988)

- Done when: CI is green, and the footprint no longer counts what Debian's timers write.

### T57. Release 1.0.2: Wi-Fi power saving off, `curve25519-dalek` 5.1.0 (M1)

Done 2026-12-06: release 1.0.2 published (`cfc91ea`, tag `v1.0.2`). FIBER Setup still names 1.0.1
(its 1.3.0 is a draft); T55's last step waits for a FIBER with 1.0.2.
State (2026-12-06): started at the maintainer's word ("do 1.0.2 release now"). What it brings
since 1.0.1: the `base` role turns Wi-Fi power saving off (T55, D31); `curve25519-dalek` 5.1.0 for
RUSTSEC-2026-0620 (T56), in the agent and the north bridge's firmware. FIBER Setup 1.3.0, built
and still a draft, names 1.0.1; naming 1.0.2 is FIBER Setup's next release.

- [x] CI green on `main` (`87ad57c`, after T58's fix for a flake on `72470f7`)
- [x] The version commit: 1.0.2 in `agent/Cargo.toml` and the lock file, the docs' examples; CI
      green on it (`cfc91ea`, 47618250409)
- [x] The release workflow's dry run on it (47618249451)
- [x] Tagged `v1.0.2`; published, its files checked against `SHA256SUMS` and their attestations
      (run 47625559307; immutable, latest; the image 653 437 136 bytes; the archive carries the
      Wi-Fi setting and its footprint entry, `install.sh` names 1.0.2)

- Needs: T55, T56, T58 (CI flaked on Debian's daily timers).
- Done when: release 1.0.2 is published and its files check out.

### T60. Release 1.1.0: gateways on the network (M1)

Done 2026-12-06: release 1.1.0 published (`f3342e2`, tag `v1.1.0`, run 47642090141; immutable,
latest). FIBER Setup names it since its `110e472` (its reader takes `protocol`, T12).
State (2026-12-06): started at the maintainer's word ("release new version"); 1.1.0 rather than
1.0.3, the maintainer's choice, as it brings a feature. What it brings since 1.0.2: the Gateway
Bridge on UDP 1700 with the `chirpstack` component (T59, D32), and the `protocol` field in
`components.yaml`. FIBER Setup still names 1.0.1; its copy of `components.yaml` needs the field
first (T12).

- [x] CI green on `main` (`d4e8bca`, 47639312000)
- [x] The version commit: 1.1.0 in `agent/Cargo.toml` and the lock file, the docs' examples;
      CI green on it (`f3342e2`, 47640700544)
- [x] The release workflow's dry run on it: the release and the image built and tried
      (47640706280)
- [x] Tagged `v1.1.0`; published, its files checked against `SHA256SUMS` and their attestations
      (run 47642090141; immutable, latest; the image 656 029 388 bytes; `install.sh` names 1.1.0
      and the archive's sha256; the archive carries the bridge's template and port 1700)

- Needs: T59 (`07cee8d`).
- Done when: release 1.1.0 is published and its files check out.

### T61. The base: Raspberry Pi OS Lite of 2026-12-05 (M1)

Done 2026-12-07: release 1.1.1 published (`22ec1ea`, tag `v1.1.1`, run 47670234853; immutable,
latest), its image built on Raspberry Pi OS Lite of 2026-12-05. FIBER Setup names it since its
`9c468f3` (CI green, 47762513039); its users get it with FIBER Setup's next release.
State (2026-12-06): started at the maintainer's word ("upgrade raspberry pi os": the pinned base,
not the running FIBERs). The ready-made image and FIBER Setup stand on Raspberry Pi OS Lite of
2026-10-06. Raspberry Pi published 2026-11-30 (kernel 6.18.60, PolicyKit rules tightened) and,
since 2026-12-01 ("changes to how the image is built"), an image nearly every day; the newest,
and Raspberry Pi Imager's, is 2026-12-05 (kernel 6.18.65 since 12-02, `rpi-eeprom` 28.41, routine
package updates). Read from the two images' boot partitions: `config.txt` is the fixture's, byte
for byte, in both (the fixtures stay); `cmdline.txt` differs only in the disk ID (`27b94958` then,
`b14ff1ba` now), which nothing pins (FIBER Setup keeps the image's); the root partition is 32 MB
larger; two new device trees for other boards. On the computer, with release 1.1.0: the image
built on it (658 MB) and its first start passed (host keys, the root grown, every component up,
no network); `just check` passes. Committed, CI green (`dd89511`, 47656402765). Release 1.1.1:
the version commit `22ec1ea`, its CI (47658014215) and the dry run (47658015090) green; tagged
`v1.1.1`; published; FIBER Setup names it.

- [x] The new base: its sha256 from Raspberry Pi's `.sha256` and the download; its `config.txt`
      compared with `provision/tests/fixtures/config.txt.stock` (the image itself this time, not
      `pi-gen`); the fixtures moved if it differs (sha256 `995fcc1c...`, 562 MB; the same
      `config.txt`)
- [x] `provision/image/base.env`; the documents that name the base (`docs/provisioning.md`,
      `docs/cli.md`, the fixtures' README)
- [x] The image built and its first start tried on the computer (`just image`, `just
      image-test`, each from a folder with only the new files); the converge test if the
      fixtures moved (they did not); `just check` (2026-12-06)
- [x] Committed, CI green (`dd89511`, 47656402765)
- [x] Release 1.1.1, as T60: the version commit, CI, the dry run, the tag, the files checked
      (run 47670234853; immutable, latest; the image 659 137 712 bytes, 3.60 GB unpacked, its
      partition table the new base's disk ID; the archive and `install.sh` checked here against
      `SHA256SUMS` and their attestations; the image by GitHub's digest of the asset, the same as
      `SHA256SUMS`, and its attestation, as the download here broke off on a slow network)
- [x] FIBER Setup names 1.1.1 (its catalog, its preview, its text "on Raspberry Pi OS Lite of
      2026-12-05", the screenshots; `9c468f3`, CI green, 47762513039)

- Done when: release 1.1.1's image stands on Raspberry Pi OS Lite of 2026-12-05, and FIBER Setup
  names it.

### T62. The two repositories on GitHub: description, topics, README (M7)

Done 2026-12-07: both repositories have a description, topics and a README that agree with the
releases and `TASKS.md`. Commits `c90c9dd` (CI 47783955736) and FIBER Setup's `b0dcc79` (CI
47783963048).
State (2026-12-07): started at the maintainer's word ("ensure via gh cli that both ... repos have
good repo description, tags, and coherent README.md": `fiber-platform` and `fiber-setup`). Found:
`fiber-platform` has no description and no topics; its README says "Not released yet" (1.1.1 is
out) and that the first start fetches the release (the ready-made image carries it, D28), and
lists as untried what the bench saw on 2026-11-23 (T54: FIBER Setup's first start with the
platform, the ready-made image). `fiber-setup` has a description and 18 topics, but the
description says it writes Raspberry Pi OS (it writes the platform's ready-made image), and its
README lists the ready-made image and the first start with the platform as untried while it gives
their measured times. Done here: both READMEs (what the bench saw, from T12, T27, T32, T54; the
platform's also its releases and the ready-made image in "How it works"); the descriptions and
topics set with `gh repo edit` (the platform 20 topics, FIBER Setup 19). Committed and pushed in
both, CI green.

- [x] `fiber-platform`'s README: where it stands (released, what the bench saw, what is untried),
      how it works with the ready-made image, the releases, the long line under "Building from
      source"
- [x] `fiber-setup`'s README: what has been tried
- [x] The descriptions and topics, with `gh repo edit` (2026-12-07)
- [x] Committed, pushed, CI green in both (`c90c9dd`, 47783955736; FIBER Setup's `b0dcc79`,
      47783963048)

- Done when: both repositories on GitHub have a description and topics that say what they hold,
  and READMEs that agree with each other, with `TASKS.md` and with the releases.

### T63. RUSTSEC-2026-0649: `serde_json` 1.0.157 (M1)

Done 2026-12-07: `35a3a3b`, CI green (47795324579), `cargo audit` clean of it.
State (2026-12-07): CI's `cargo audit` failed on `36555f6` (run 47786543749) with RUSTSEC-2026-0649
(2026-12-06): `serde_json` 1.0.154, a `RawValue` deserialized from a `Map` skips the JSON check,
fixed in 1.0.157. Nothing here uses `RawValue` (no `raw_value` feature), so nothing was open to
it; the gate fails all the same. In two locks: the root and `examples/rust`. The same run warned
of `pin-project-lite` 0.2.17, yanked (allowed); every 0.2 release up to 0.2.18 is yanked now and
0.2.19 is current, so it moves too, in the four locks that have it. Moved; `just audit` clean on
all five locks (the allowed `bare-metal` warning stays); `just check` passes. Committed, CI green.

- [x] `serde_json` 1.0.157 in the root and `examples/rust`; `pin-project-lite` 0.2.19 in the root,
      `examples/rust`, `firmware/south`, `firmware/north` (each its version and checksum, nothing
      else moved)
- [x] `cargo audit` clean on every lock, `just check` (2026-12-07: passed, 258 tests, the south
      bridge 16 236 bytes of 24 576)
- [x] Committed, CI green (`35a3a3b`, run 47795324579)

- Done when: CI's `cargo audit` is green again.

### T64. Release 1.1.2: `serde_json` 1.0.157 (M1)

Done 2026-12-07: release 1.1.2 published (`cb1d944`, tag `v1.1.2`, run 47804536852; immutable,
latest). FIBER Setup names it since its `8db5c34` (CI green, 47807021627); its users get it with
FIBER Setup's next release.
State (2026-12-07): started at the maintainer's word ("commit + push + release new version");
1.1.2, a patch: what it brings since 1.1.1 is `serde_json` 1.0.157 for RUSTSEC-2026-0649 and
`pin-project-lite` 0.2.19 off its yanked releases (T63), and the README (T62). The base stays
Raspberry Pi OS Lite of 2026-12-05. Everything was committed and pushed; CI green on `main`
(`2bf667d`, 47798118263). The version commit `cb1d944`, its CI (47801894323) and the dry run
(47801946916) green; tagged `v1.1.2`; published (run 47804536852), its files checked; FIBER Setup names
it.

- [x] CI green on `main` (`2bf667d`, 47798118263)
- [x] The version commit: 1.1.2 in `agent/Cargo.toml` and the lock file, the docs' examples; CI
      green on it (`cb1d944`, 47801894323)
- [x] The release workflow's dry run on it: the release and the image built and tried
      (47801946916)
- [x] Tagged `v1.1.2`; published, its files checked against `SHA256SUMS` and their attestations
      (run 47804536852; immutable, latest; the image 658 173 088 bytes, 3.60 GB unpacked, the same
      partition table as 1.1.1's; the archive's `manifest.json` names 1.1.2 and `cb1d944`;
      `install.sh` names 1.1.2 and the archive's sha256; the image by GitHub's digest of the asset,
      the same as `SHA256SUMS`, and its 2 attestations)
- [x] FIBER Setup names 1.1.2 (its catalog, its preview, the screenshots; `image/components.yaml`
      is the tag's, byte for byte): `8db5c34`, CI green on Windows, macOS and Linux (47807021627)

- Needs: T63 (`35a3a3b`).
- Done when: release 1.1.2 is published, its files check out, and FIBER Setup names it.

### T65. Dependabot gone from the `hardwario` organization (D33) (M0)

Done 2026-12-12: no repository of the organization has Dependabot's file, pull requests,
branches, alerts or security updates (`cb92151` here, CI green 49018068548), and new repositories
start without them through the organization's settings for new repositories. No enforced
configuration, at the maintainer's word (below).
State (2026-12-12): started at the maintainer's word ("completely evaporate Dependabot from all GH
repos", and keep GitHub from turning it on; "All of it"). Found by a scan of all 154 repositories
of the organization: `.github/dependabot.yml` in 4 (`ats-logger`, `enerooo-spark`,
`fiber-platform`, `tower`); 50 open Dependabot pull requests in 6 (`bch-hub-web` 20,
`cooper-quick` 9, `ats-logger` 8, `enerooo-spark` 6, `tower` 5, `fiber-platform` 2) and one more
`dependabot/` branch in `flango`; alerts on in 62, security updates on in 31. The organization has
no default security configuration; GitHub's "GitHub recommended" (alerts on) exists, not enforced,
not the default. An enforced configuration keeps alerts and security updates off; nothing keeps a
`dependabot.yml` out of a repository someone can write to. Done the same day: the pull requests
and branches, the four files, alerts and security updates off repository by repository. Left: the
enforced configuration, which needs the `admin:org` scope the `gh` token does not have. The
organization's older settings for new repositories (alerts, security updates, dependency graph)
are already off.

- [x] The decision written down (D33)
- [x] The 50 open Dependabot pull requests closed with a comment, their branches deleted (51 with
      `flango`'s, which had no pull request and only Dependabot's commit, `5039399`) (2026-12-12)
- [x] `.github/dependabot.yml` deleted in `ats-logger`, `enerooo-spark`, `fiber-platform`, `tower`;
      here also the three sentences that name Dependabot (`AGENTS.md`, `ci.yml`,
      `docs/firmware/radio-compat.md`). The first three by a commit on `main` each through the
      API (`8a10060`, `4ee92d0`, `ea3eab6`); this one with this task's commit
- [x] Alerts and security updates off in each of the 62 repositories that had them, through the
      API (security updates first, then alerts), none refused (2026-12-12)
- [x] The organization's security configuration "No Dependabot": not made. First refused (403,
      no `admin:org`); with the scope, GitHub refused a configuration that leaves secret scanning
      as it is (422: on the Team plan, without Secret Protection, every secret scanning setting
      must be off). Enforced, it would have taken secret scanning and push protection from
      `tower`, the one repository of 154 that has them. The maintainer chose no lock (2026-12-12):
      the organization's settings for new repositories keep Dependabot alerts, security updates
      and the dependency graph off; a repository's admin can still turn them on by hand
- [x] Checked by the scan again (154 repositories): no config file but this repository's (gone with
      this commit), no open pull request, no `dependabot/` branch, alerts and security updates off
      everywhere
- [x] Committed here, CI green (`cb92151`, CI run 49018068548, 2026-12-12)

- Done when: no repository of the organization has Dependabot's file, pull requests, branches,
  alerts or security updates, and a new repository starts without them.

### T67. FIBER Setup's password hash: a salt of 16 characters (M1)

Done 2026-12-12: `fiber-19cb4010` written again by FIBER Setup's `main` with the fix
(`d48da65`); `sudo` takes `hardwario`, and SSH with the password alone gets in (the
maintainer's check).

State (2026-12-12): found while T66 needed `sudo` on `fiber-19cb4010`, written today by a FIBER
Setup built from its `main` ("1.3.2" in `user-data`) with `fiber` / `hardwario`: `sudo` refuses
`hardwario`. Cause: since FIBER Setup's dependency update `9355f01` (2026-12-07), sha-crypt 0.6's
`hash_password` makes a salt of 16 random bytes, 22 characters, and writes all 22 into the hash;
SHA-512-crypt uses at most 16 (the crate computes over those 16 too). `crypt` on the FIBER
(libxcrypt) gives back the hash with the 16-character salt, which is not the string stored, so
every password is refused: `sudo`, the console, SSH with a password. Checked on the FIBER: the hash
part from `crypt("hardwario", "$6$rounds=5000$<first 16>$")` is the one FIBER Setup wrote. Only
SSH with a key gets in, and nothing else gives root on that unit (no rule without a password).
No release has it: v1.3.2 (2026-12-06) is before `9355f01`, with sha-crypt 0.5. The fix: 12
random bytes for the salt (16 characters), through `hash_password_with_salt`. Committed and
pushed in FIBER Setup as `d48da65` at the maintainer's word; CI green on Linux, macOS and
Windows (49021529802). The maintainer wrote `fiber-19cb4010` again with it the same evening.

- [x] The fix in `crates/fiber-setup-core/src/firstboot.rs`, with a test against a hash made by
      libxcrypt (and OpenSSL) for the same salt: the hash of "hardwario" with the salt
      `FIBER-Setup!` is taken by `crypt` on `fiber-19cb4010`, and `openssl passwd -6` (4.1.0)
      makes the same (2026-12-12)
- [x] FIBER Setup's checks (`cargo fmt`, `clippy -D warnings`, `cargo test`: 108 passed,
      `npm run check`, `npm test`: 29 passed) (2026-12-12)
- [x] Committed in FIBER Setup, CI green (`d48da65`, 49021529802, 2026-12-12)
- [x] `fiber-19cb4010` written again with the fix: `sudo` takes the password (2026-12-12)

- Done when: a FIBER written by FIBER Setup's `main` takes its password for `sudo`.

### T55. Wi-Fi power saving off (M1)

Done 2026-12-12: on `fiber-19cb4010` (release 1.1.2, on Wi-Fi) `iw dev wlan0 get power_save` says
off after the first start's apply and after a restart; the Wi-Fi connection leaves power saving at
its default, so the file decides. Code `33cdfc3`.
State (2026-12-12): finishing it at the maintainer's word ("can you finish T55?"). Committed as
`33cdfc3` (2026-12-06), in every release since 1.0.2. Its CI run (47612757827) failed only in
`cargo audit` (RUSTSEC-2026-0620, `curve25519-dalek`, fixed by T56 in `0219a2a` the same day); fmt,
clippy, the tests, both firmwares and the arm64 containers (the converge test) passed. Seen on
`fiber-19cb4010` (release 1.1.2, ready-made image, written again today, on Wi-Fi): the file is
there, `iw dev wlan0 get power_save` says off, and the first start's apply skipped its `iw` step
because power saving was already off (NetworkManager took the file from the image at the start).
Restarted it at 22:23 (`systemctl reboot`): back in 35 s, power saving off, the agent, Mosquitto
and Node-RED running.

- [x] The role: the file in `install.yml` (only where NetworkManager is), the `iw` step guarded;
      `disable.yml` takes the file away
- [x] `provision/footprint.yaml` and `docs/provisioning.md` (the `base` role's list)
- [x] `just lint-ansible`, the converge test, `just check`; committed (`33cdfc3`); CI green but
      for `cargo audit`'s new advisory, fixed by T56 (`0219a2a`)
- [x] On a FIBER, with the next release: `iw dev wlan0 get power_save` says off after an apply and
      after a restart (`fiber-19cb4010`, 1.1.2, 2026-12-12)

- Needs: D31 (2026-12-06).
- Done when: a FIBER on Wi-Fi has power saving off after an apply and after a restart.

### T66. The battery's voltage while the FIBER runs on it (M2)

Done 2026-12-12: on `fiber-19cb4010` with the fixed firmware the battery shows 3.17 V on its own
and 3.25 V on PoE, charging, and the input 12.07 V on PoE (before: the battery 20.85 V on its own,
the input 13.47 V on PoE). No meter was at hand, so none compared (the maintainer's word). Commits
`350f022` (the firmware), `43a05ab` (the agent's guard) and `bb6c1fb` (the earlier figures),
pushed; CI green (49028563981). Other FIBERs get the fix with the next release, and FIBER
Setup with its next pin; `fiber-19cb4010` keeps the program built here until then.

State (2026-12-12): started at the maintainer's report. On `fiber-19cb4010` (release 1.1.2, a
Li-Ion cell), with PoE pulled, the Power page and `fiber power` show the input right (0.06 to
0.14 V) and the battery wrong: 22.5 V, rising to 23.1 V within the hour as the cell runs down.
On PoE both were right (the cell read 3.75 V while charging, 2026-11-23). Worked out from the
agent's formula (`agent/src/agent/power.rs`): the battery's pin can never read above the supply,
so the battery can never show above about 6.6 V unless the reference's count (`vref`) is far too
low. To show 23 V with a cell near 3.7 V it must be about 250 instead of about 1500, so the agent
takes the supply for about 19 V. The 3.3 V rail is the CM4's own on battery as on PoE
([`docs/hardware.md`](docs/hardware.md), "Power"), and `VREF+` is on it. So the south bridge's
reading of `VREFINT` goes wrong on battery, or the conversions are mixed up; which one is not
known yet. Read so far: the firmware's loop (`firmware/south/src/main.rs`: `vbat`, `vin`, then
`vref`, one conversion each, 640.5 cycles, once a second) and embassy-stm32 0.6.0's C0 driver
(`src/adc/c0.rs`: channel 10 is `VREFINT`, 9 the temperature sensor, `PA11` 11, `PA12` 12; it
"clears" `CCRDY` by writing 0 to a bit that is cleared by writing 1, so it waits for the channel
change only once, at the first conversion). Neither MQTT nor the command line shows the raw
counts; reading them on the FIBER (strace on the agent, or the south link with the agent stopped)
needs `sudo`, and the password `hardwario` is refused on this unit. Upstream embassy (main, the
unified ADC driver of 2026-09) clears `CCRDY` the right way and also adds 1 to the calibration
factor as RM0444 asks; neither explains a count 6 times too low. A decoder for an strace of the
agent was written (tested on frames made by hand). T67 is done, so `sudo` works here.

The counts on PoE (2026-12-12, about 22:00, the cell charging), read with
`sudo timeout 12 strace -ttt -ff -o /tmp/south -y -xx -s 4096 -e trace=read -p "$(pidof fiber)"`
and `python3 -I south_counts.py /tmp/south.*` (with `-xx` strace writes the path in hex too;
the decoder is in the FIBER's home directory as `~fiber/south_counts.py` until the next
write): 11 statuses, no frame damaged, `vbat` 2031 to 2037, `vin` 2555 to 2564, `vref` 1349 to
1358, `VREFINT_CAL` 1662. Shown: input 13.47 V, battery 3.65 V, from a supply worked out as
3.69 V. On a supply of 3.3 V the reference would read about 1511, so `vref` reads about 10 %
low already on PoE; taken at 3.3 V, the input is 12.07 V (the Ag9712S makes 12 V) and the
battery 3.28 V. Not checked with a meter yet.

On battery (the same evening, PoE pulled; 19 statuses, none damaged): `vbat` 1997 to 2014,
`vin` 21 falling to 6 (the rail's capacitors), `vref` 232 to 241; shown: battery 20.85 V.
`vbat` hardly moves between PoE and battery, so the supply is steady; only `vref` falls, to a
sixth. Both cases fit one line: `vref` = 0.44 x `vin` + 232 (PoE 1358, read 1353; battery 236,
read 236). So the conversion of channel 10 acts like a floating input that keeps 44 % of the
previous conversion's charge (`vin`, converted just before it) and drifts to about 0.33 V, not
like a 1.21 V reference: `VREFINT` looks switched off. `vbat`, converted after `vref`, shows
no such carry-over. The lead: stm32-metapac 21.0.0 puts `ADC1_COMMON` at `0x4001_2708` and
its `CCR` at `+0x08`, so embassy's `enable_vrefint` sets `VREFEN` at `0x4001_2710`; if
`ADC_CCR` is at `0x4001_2708` (offset `0x308` from the ADC), `VREFEN` is never set.
Confirmed: ST's headers (`stm32c031xx.h` and `stm32g031xx.h`, `cmsis-device-c0` and `-g0`)
have `ADC1_COMMON_BASE` at `0x4001_2708` with `CCR` its only member, and the built firmware
writes `VREFEN` and `PRESC` at `[0x4001_2708 + 8]`. The prescaler is not hurt: embassy meant
1, the reset value, for the 12 MHz system clock. The G0 chips have the same address in the
PAC. The fix (`350f022`): `firmware/south/src/main.rs` sets `VREFEN`
through the PAC's `AdcCommon` placed 8 bytes lower, so its `ccr()` is `0x4001_2708`; the
disassembly shows the write there. `just check-south` passes (16252 bytes). Not on a FIBER
yet. At the maintainer's word (2026-12-12, about 22:20): a `fiber` built here (agent 1.1.2)
with the fixed south image (CRC `0xf7c425c2`) and the release's own north image
(`0x63af2293`, cut out of 1.1.2's `fiber` by its CRC), so only the south bridge is flashed:
the north image built on this Mac is `0xd2d147d8`, 1917 bytes of code apart from CI's, a
build that is not the same across machines, not looked into yet. On `fiber-19cb4010` it
replaces `/opt/fiber/releases/1.1.2/bin/fiber`; the release's program is kept beside it as
`fiber.release`. To undo: put that back and restart `fiber-agent`, which flashes 1.1.2's
south image (`0x1d6ace59`) again. Installed at 22:16 by the FIBER's clock: the agent flashed
the south bridge by itself (`fiber firmware`: south `0xf7c425c2`, north `0x63af2293`, each
the one carried). On PoE then (11 statuses): `vbat` 2018 to 2022, `vin` 2559 to 2562, `vref`
1512 to 1515 (before: 1349 to 1358); supply 3.30 V; `fiber power`: input 12.07 V, battery
3.25 V. On battery then (PoE pulled, 19 statuses, none damaged): `vbat` 1951 to 1963, `vin` 3
to 5, `vref` 1512 to 1516 (before: 232 to 241); supply 3.30 V; `fiber power`: battery 3.17 V,
input 0.03 V (before: battery 20.85 V). The fix holds on both. At the maintainer's word
(2026-12-12): the fix committed (`350f022`). Then a guard in the agent (`power.rs`, `SUPPLY`;
`43a05ab`): a supply outside 3.0 to 3.6 V shows no voltage and the source `unknown`, and the
journal says so once, and once when it reads right again; its tests take the counts above
(before the fix: no voltage; after: input 12.07 V, battery 3.25 V). `just check-host` passes;
not on a FIBER (the one there reads 3.30 V, so the guard would not act). Then the earlier
figures that came from the wrong reference: the bench record says the 13.6 V and the 1.7 V of
2026-11-19 read about 10 % high, and has the readings above as its own entry ("The voltages
with the reference on", check 6); the 13.62 V of the examples (`docs/cli.md`, the tests, the
stored power page) is now 12.07 V. No meter at hand (the maintainer, 2026-12-12): the task
is closed without one.

Upstream (checked 2026-12-12): fixed in stm32-data by pull request 793 ("fix stm32c0 ADC CCR
offset", merged 2026-05-16); since 2026-09-12 the C0 and G0 `CCR` is part of the ADC block
(`perimap.yaml`). Not in a release: stm32-metapac 21.0.0 and embassy-stm32 0.6.0 (both
2026-03-20) are the newest; embassy's `main` uses stm32-data of 2026-12-08, which has it. No
issue in embassy names it. Nothing filed: there is nothing left to report. The workaround
goes when the firmware moves to an embassy-stm32 release that has the fix.

- [x] The raw counts (`vbat`, `vin`, `vref`) on battery and on PoE, from `fiber-19cb4010`, before
      and after the fix (2026-12-12)
- [x] The cause found and written down here (2026-12-12)
- [x] Fixed (the firmware, or the agent if it is the formula), with a test that holds it: the
      firmware (`350f022`), and the agent's guard with tests on the counts read (2026-12-12)
- [x] Seen right on a FIBER on battery and on PoE, written into
      [`docs/bench-checks.md`](docs/bench-checks.md) (2026-12-12, without a meter)
- [x] A meter on the cell and the 3.3 V rail, if one is at hand: none was (2026-12-12)

- Done when: a FIBER on its battery shows the cell's voltage (within 0.1 V of a meter, if one is
  at hand), and on PoE as before.

### T69. Release 1.1.3: the battery reads right on battery (M1)

Done 2026-12-12: release 1.1.3 published (`4ada0d8`, tag `v1.1.3`, run 49033935323; immutable,
latest). FIBER Setup names it since its `c6b36b6` (CI green, 49035366458); its users get it with
FIBER Setup's next release.
State (2026-12-12): started at the maintainer's word ("commit + push + make the new platform
release"). 1.1.3, a patch: what it brings since 1.1.2 is T66, the south bridge's voltage
reference switched on (`350f022`) and no voltage shown while the supply reads outside 3.0 to
3.6 V (`43a05ab`); a FIBER on its battery shows the cell again, not about 22 V. The rest since
1.1.2 is the repository's own (Dependabot gone, T65; `TASKS.md`). The base stays Raspberry Pi OS
Lite of 2026-12-05. `main` is pushed (`37e38ce`). `just check` on the version change passed, but
`cargo audit` warned that `serde`, `serde_core` and `serde_derive` 1.0.229 are yanked (since 1.0.230
came out on 2026-12-08), in every lock file: moved to 1.0.230 first, in a commit of its own, as
T63 did for `pin-project-lite` (`8df4cff`, CI green 49030722348). The version commit `4ada0d8`, its
CI (49032294801) and the dry run (49032324156) green. Tagged `v1.1.3`; published (run
49033935323), its files checked; FIBER Setup names it.

- [x] CI green on `main` (`37e38ce`, 49030360659)
- [x] `serde`, `serde_core`, `serde_derive` 1.0.230 in every lock file (the root, both firmwares,
      `examples/rust`, `hil/radio-spike`); `just check`; CI green (`8df4cff`, 49030722348)
- [x] The version commit: 1.1.3 in `agent/Cargo.toml` and the lock file, the docs' examples; CI
      green on it (`4ada0d8`, 49032294801)
- [x] The release workflow's dry run on it: the release and the image built and tried
      (49032324156)
- [x] Tagged `v1.1.3`; published, its files checked against `SHA256SUMS` and their attestations
      (run 49033935323, 2026-12-12 22:33 UTC; immutable, latest; the image 658 197 612 bytes,
      3.60 GB unpacked as 1.1.2's; the archive's `manifest.json` names 1.1.3 and `4ada0d8`;
      `install.sh` names 1.1.3 and the archive's sha256; the image by GitHub's digest of the asset,
      the same as `SHA256SUMS`, and its 2 attestations; `SHA256SUMS` itself is not attested, as
      in 1.1.2: the workflow attests the files it lists)
- [x] FIBER Setup names 1.1.3 (its catalog, its preview, the screenshots; `image/components.yaml`
      is the tag's, byte for byte): `c6b36b6`, CI green on Windows, macOS and Linux (49035366458)

- Needs: T66 (`d59826e`).
- Done when: release 1.1.3 is published, its files check out, and FIBER Setup names it.

### T71. Release 1.2.0: MQTT over TLS (M1)

Done 2026-12-13: release 1.2.0 published (`a075861`, tag `v1.2.0`, run 49160555681; immutable,
latest). FIBER Setup names it since its `8a52c69`, with its choice of `mqtt.tls` (CI green,
49162328541); its users get it with FIBER Setup 1.4.0, published 2026-12-14 (`a710381`, tag
`v1.4.0`, run 49216542911).
State (2026-12-13): started at the maintainer's word ("1. do", on releasing T70). 1.2.0, a minor
release: what it brings since 1.1.3 is T70, the setting `mqtt.tls` (`605346e`, CI green
49138993412). The base stays Raspberry Pi OS Lite of 2026-12-05. `just check` on the version
change passed. The version commit `a075861`, its CI (49158543177) and the dry run (49158549624)
green. Tagged `v1.2.0`; published (run 49160555681), its files checked; FIBER Setup names it, with
the choice, `--mqtt-tls`, the `mqtts://` link by name only and the seed's `tls`. The seed's test
here now has `tls: true`, as FIBER Setup's has.

- [x] The version commit: 1.2.0 in `agent/Cargo.toml` and the lock file, the docs' examples; CI
      green on it (`a075861`, 49158543177)
- [x] The release workflow's dry run on it: the release and the image built and tried
      (49158549624)
- [x] Tagged `v1.2.0`; published, its files checked against `SHA256SUMS` and their attestations
      (run 49160555681, 2026-12-13 20:45 UTC; immutable, latest; the image 659 456 160 bytes,
      3.60 GB unpacked as 1.1.3's, its sha256 the same downloaded as in `SHA256SUMS` and GitHub's
      digest, and its 2 attestations; the archive's `manifest.json` names 1.2.0 and `a075861`;
      `install.sh` names 1.2.0 and the archive's sha256; the archive and `install.sh` attested;
      the archive's `components.yaml` has port 8883 `when: mqtt.tls`)
- [x] FIBER Setup names 1.2.0 (its catalog, its preview, the screenshots; `image/components.yaml`
      the tag's, byte for byte), with its choice of `mqtt.tls` (T70): `8a52c69`, CI green on
      Windows, macOS and Linux (49162328541)

- Needs: T70 (`605346e`).
- Done when: release 1.2.0 is published, its files check out, and FIBER Setup names it.

### T9. The `chirpstack` role (M1)

Done 2026-12-14: on `fiber-19cb4010` (10.0.0.195, release 1.1.2) with a RAK5146 USB card and the
cell at 4.0 V, the component turned on with `minipcie: rak5146` (`fiber platform enable
chirpstack`, the apply 2 min 55 s, exit 0). The concentrator daemon read the card's Gateway ID
`0016c001f136db1b` and heard frames within seconds; the gateway added in ChirpStack (tenant
*ChirpStack*, through its API), its frame log showed 17 uplinks in 90 s (DevAddrs `260b639d`,
`2700d445`, `2700d465`, `2700d4bc`; join requests from `70b3d57ed800522b`: devices nearby, not
ours). After a restart all of it came up by itself: the card, the daemon, the forwarder, 12
uplinks in ChirpStack in the first minute. Two flaws found, in T72: a card that is in before the
component is turned on is not taken until the next start (the udev rule is only reloaded; here the
card's event was replayed by hand), and the forwarder panics once when it starts before the
daemon has read the card. No commit: nothing in the repository changed for it.
State (2026-11-19): runs on a FIBER without a card, after one fix: ChirpStack refuses a password
shorter than 8 characters ("Password must be at least 8 characters"), and FIBER Setup suggests
`fiber`, so with its default the component failed at every try. The role now says so before it
sets anything, with what to do (T36); what FIBER Setup should do is D25. With a longer password
in `login.json`, as the message says, it came up: its login works, admin/admin is refused, Redis
answers on loopback only, ChirpStack takes 43 MB. Waiting for a card.
Earlier (2026-11-18): everything else is done, commit `26a78d0`, and its CI run (44197050069) is green: the API never answers to admin/admin during the
apply, the seed's login works, Redis listens on loopback only, the API key is kept, the
concentrator daemon and its udev rule are there, a second apply changes nothing. Tried
first in a container with ChirpStack 4.20.0's own arm64 binary: `set-password --password-file`
and `create-api-key` work before the first start, as the user `chirpstack`; `--stdin` wants a
terminal. Settled: ChirpStack's user stays `admin` (its command line can only set the password
of a user that exists), with the password typed into FIBER Setup; the service stays off until
its password is set; the package's `region_eu868.toml` is used as it is (it has the eight
channels); the MQTT forwarder runs only with the concentrator daemon, both started by udev. Read
in the daemon's source (v4.7.1): over USB it sets up no reset line, so GPIO17, the buzzer, is
left alone.

A LoRaWAN network server on the FIBER, and with a RAK5146 USB card in the mini-PCIe slot also the
gateway.

- [x] ChirpStack's package source (in `docs/provisioning.md`, key vendored, fingerprint
      checked); `chirpstack-sqlite` and `chirpstack-mqtt-forwarder`, installed so that they do
      **not** start (`policy_rc_d: 101`); Debian's `redis-server`, on loopback
- [x] `/etc/chirpstack/chirpstack.toml`: SQLite at `/var/lib/chirpstack/chirpstack.sqlite`
      (write-ahead log, a busy timeout of 5 s), the API's address and a secret of our own, the
      region from `lorawan.region`, the MQTT integration on the local broker in JSON. The
      package's own region file for EU 868
- [x] Before the first start, as the user `chirpstack`: `set-password --email admin
      --password-file ...` from a file in `/run` that is deleted at once, then `create-api-key
      --name fiber`, once (every call makes a new key); the key goes to `/etc/fiber/secrets`
- [x] The concentrator daemon: the sx1302 tarball by its sha256, its settings (`rak_5146`,
      `USB`, the port `/dev/rak5146`, its sockets under `/run`), our own unit bound to the
      card's device
- [x] The udev rule: USB `0483:5740` gets the name `/dev/rak5146` and starts the daemon. The
      daemon is always installed with the component, never "when a card is there": the card can
      appear long after the start
- [x] The MQTT forwarder on the local broker, with the same topic prefix as the region
- [x] In CI: at no moment does a socket answer with admin/admin; a second apply changes nothing
- [x] On a FIBER with the card: the gateway shows uplinks in ChirpStack (2026-12-14, above)

Watch out: the package would otherwise start at once on `0.0.0.0:8080` with admin/admin. Its
source keeps one version of each package, so an exact pin breaks at the next upstream release:
pin the major version. `0483:5740` is the id of any STM32 serial port, not of this card alone.
The card is fed from the battery rail and goes away when the battery is low.

- Needs: T6, T8; T2 (the level on mini-PCIe pin 22) for the part with a card.
- Done when: the CI checks pass, and a FIBER with a card shows uplinks.

### T72. A RAK5146 card that is in before ChirpStack is turned on (M1)

Done 2026-12-15: on `fiber-19cb4010` (10.0.0.195, release 1.1.2, ChirpStack on, the RAK5146 USB
card in), with the role's files of main put into its release for the test and its own put back
after. ChirpStack turned off and on again, once with the card's name kept and once with it
taken (the T9 case: the apply sent the card's event again); each time the gateway came up
without a restart of the FIBER, and the path unit started the forwarder within 25 ms of the
daemon's socket, once, without a panic (`NRestarts=0`). A second apply: "chirpstack: up,
nothing changed". The first restart found a flaw: the path unit's default ordering made a loop
with the boot's targets, and systemd dropped the unit; fixed with `DefaultDependencies=no`, and
the converge test now asks `systemd-analyze verify`. After the fix, a restart: no loop, the
forwarder started once, without a panic, 8 uplinks in ChirpStack in the first minute. Checked:
`just lint-ansible`, the converge test, `just check`. Commits `47841a5`, `6c93535`, `78b2eae`
(the fix of the boot's loop; CI green, 49506846801).
State (2026-12-14): started at the maintainer's word ("yes do it"). The computer is on another
network since (192.168.0.112), so the FIBER is out of reach: the step on a FIBER waits. Found while
designing: a notified handler is lost when the role fails later in the same apply (the short
password does, in `bootstrap.yml`, after the rule is written), so the fix looks at the state on
every apply instead: where udev runs and `/dev/rak5146` is missing, the rules are read again and
the add event of the STM32 serial ports sent again; where the card has its name, the daemon and the
forwarder are started (not waited for), which also covers ChirpStack turned off and on again (the
name stays until the card's next event). "Where udev runs" is `/run/udev/control`: tried in a
chroot made as the image's (the builder's `/sys` and `/dev` bound in), `udevadm control --ping`,
`--reload` and `trigger` all print "Running in chroot, ignoring request" and end with 0, so `--ping`
cannot tell. In trixie's systemd 257 the matches of `udevadm trigger` narrow each other (tried with
`--dry-run`), and every USB serial port gets `ID_VENDOR_ID` from `usb_id` (60-serial.rules). The
forwarder waits for the daemon's command socket (`ExecStartPre`, at most 30 s); it runs as
`chirpstack`, as the daemon (read in its package, 4.6.1). Written: the role, the converge test's
checks, the docs; `just lint-ansible`, `just check-converge` (every step; the second apply
"chirpstack: up, nothing changed"; the footprint) and `just check` pass (2026-12-14). Committed
and pushed at the maintainer's word. Left: the step on a FIBER, when it is reachable again
(`fiber-19cb4010` runs 1.1.2 with ChirpStack and the card, so the fix has to reach it first: a
release, or the role's two files copied into its release for the test and put back after).
CI green on it (`47841a5`, 49388371251).
2026-12-14, later: the maintainer asked for the forwarder's wait without a time constant (the 30 s
poll in `ExecStartPre` felt like a hack). Read in the sources: the daemon (v4.7.1) has no
`sd_notify`, and binds its sockets only after it has read the Gateway ID; the forwarder (v4.6.1)
asks once, polls 100 ms and fails. So the socket's appearing is the only signal, and systemd's own
way to act on a file appearing is a path unit: `fiber-mqtt-forwarder.path` (`PathExists=` on the
command socket, `BindsTo=` and `After=` the daemon), brought by the daemon (`Wants=`); the udev
rule starts the daemon only; `disable` stops the daemon first. Tried in a model under systemd 257
(the converge test's image; a fake daemon with its socket after 3 s, a fake forwarder that fails
when asked early): the old wiring (both started by udev) failed 5 times in half a second and hit
the start limit, the forwarder dead for good; the new one starts the forwarder when the socket
appears, first try; a forwarder stopped by hand is started again while the socket is there; the
daemon stopped takes both with it, started again brings both; the daemon killed and restarted by
`Restart=` brings the path unit and then the forwarder back. Written: the path unit, the role, the
rule, the footprint, the converge test's checks, the docs; `just lint-ansible`, the converge test
(the second apply "chirpstack: up, nothing changed"; the footprint, 0 paths not accounted for;
turning ChirpStack off) and `just check` pass (2026-12-14). Committed and pushed at the
maintainer's word, CI green (`6c93535`, 49393502921). Left: the step on a FIBER, as above.
2026-12-15: the maintainer is back at the FIBER ("test it"); `fiber-19cb4010` answers at
10.0.0.195, 1.1.2, ChirpStack on, the gateway running. The chirpstack role is the same in 1.1.2
and 1.2.0, so main's five changed files of the role go into its release
(`/opt/fiber/releases/1.1.2`), its own copy saved first in `~fiber/t72-backup/`. The plan: (a)
ChirpStack off, then on (the card keeps its name); (b) off, the name taken by an event without the
rule, then on (the T9 case); (c) a second apply changes nothing; (d) a restart with ChirpStack on.
Each time: the forwarder's starts and `NRestarts`, no panic, uplinks. After: the release's own
files back, the path unit removed, an apply, so the FIBER is plain 1.1.2 again.
Files in at 09:43 (the four the release had matched `v1.1.2` byte for byte). Off: "chirpstack: off,
3 changes", 132 s, the four services stopped, the rule gone, `/dev/rak5146` kept. (a) On: "up, 9
changes", 168 s; the daemon started at 09:48:23, its command socket at 09:48:26.568, the forwarder
started by the path unit the same second, Gateway ID 5 ms later; no panic, `NRestarts=0`, 4 frames
in the first 30 s.
Off again (3 changes, 132 s), then the card's add event sent by hand without the rule: the name
went, the card stayed on USB (the T9 state). (b) On: "up, 6 changes", 170 s; "The card's event
sent again" changed, the name back, the daemon started by udev at 09:54:07, its Gateway ID at
09:54:10.498, the forwarder started 7 ms later; no panic, `NRestarts=0`, 4 frames in 30 s.
(c) A second apply: "chirpstack: up, nothing changed", 162 s, no unit started or stopped; uplinks
in ChirpStack (JoinRequests of devices nearby), no "Object does not exist". (d) The restart at
09:58: **a flaw.** The card on USB at 4.4 s, the daemon started by udev at 8.2 s, its socket at
11.6 s, but the path unit never started, so no forwarder and nothing in ChirpStack. The journal:
"Found ordering cycle on paths.target/start ... Job fiber-mqtt-forwarder.path/start deleted to
break ordering cycle". A path unit has `Before=paths.target` by default; this one is `After=` the
daemon, which is `After=basic.target`, which is after `paths.target`. At runtime (a, b, the model,
the converge test) `paths.target` is reached long before, so the loop never showed. The fix:
`DefaultDependencies=no` in the path unit, `Conflicts=` and `Before=shutdown.target` kept by hand
(`sysinit.target` comes through the daemon it is bound to). Tried in the model under systemd 257
with the daemon started in the boot's own transaction: as it was, nothing ran after the boot; with
the fix the forwarder started first try. `systemd-analyze verify --man=no
fiber-concentratord.service basic.target` prints the cycle (on the FIBER's real units too) and exits 0, so the converge test
looks for "ordering cycle" in its output. Written: the path unit, the converge test's check (tried
in a container on the FIBER's real daemon unit: fails on the old path unit, passes on the new),
the docs; `just lint-ansible` passes; the converge test running. On the FIBER: the new path unit
in, an apply ("up, 1 change"), `systemd-analyze verify` silent. (d) again, restart at 10:06: no
cycle; the daemon and the path unit started at 8.2 s, the socket at 11.6 s, the forwarder at
22.9 s (its package's unit waits for `network-online.target`, the Wi-Fi), once, no panic,
`NRestarts=0`; 8 uplinks in ChirpStack in the first minute, no "Object does not exist". (b) again
with the final files at 10:08: off (3 changes), the name taken, on ("up, 6 changes"): the event
sent again, the daemon and the path unit at 10:13:16, the socket at 10:13:19.614, the forwarder
25 ms later, no panic, `NRestarts=0`. (c) again: "chirpstack: up, nothing changed", no unit started
or stopped; 33 uplinks in ChirpStack since 10:13, none refused. The converge test passed (every
step; 9b nothing changed; the footprint 0 not accounted for). Next: the FIBER back to plain
1.1.2 (the release's files from `~fiber/t72-backup/`, the path unit removed, an apply, the
release checked against its `manifest.json`), then `just check`. Done: the role's files as
saved, the path unit gone, the apply "up, 4 changes" (1.1.2's rule and drop-in back), the
gateway running; the role matches 1.1.2's manifest (`bin/fiber`, swapped on 2026-12-12, and
the installer's `.complete` were not this task's). `just check` passes (2026-12-15).

Found in T9 on a FIBER (2026-12-14): with the card already on USB, `fiber platform enable
chirpstack` and an apply installed everything, but there was no `/dev/rak5146` and the
concentrator daemon did not start. The role's handler only runs `udevadm control --reload`, and a
rule that is new is applied only to the next event of a device, which here comes with the next
start. By hand, `udevadm trigger --action=add --name-match=/dev/ttyACM0` made the link and started
the daemon and the forwarder at once. The same applies when the card is fitted while the FIBER is
off and ChirpStack is turned on before the next start; it does not when the component is chosen in
FIBER Setup (the rule is there before the card's first event).

Also seen: the MQTT forwarder, started by the same event as the daemon, asked for the Gateway ID
before the daemon had read it from the card (3 s) and panicked ("Could not read gateway id");
systemd started it again and it ran. At the next start it came 15 s after the daemon and did not
panic.

- [x] On every apply, where udev runs (`/run/udev/control`) and the card has no name: the rules
      read again and the add event of the STM32 `ttyACM` ports sent again (`--property-match=
      ID_VENDOR_ID=0483`); a card with its name gets its daemon and forwarder started, not waited
      for. Not in a container, not in the image's chroot
- [x] The forwarder waits for the daemon's command socket before it starts (at most 30 s);
      replaced by the next step, at the maintainer's word
- [x] The forwarder started by a path unit when the daemon's command socket appears, with no time
      constant; the udev rule starts the daemon only; `disable` stops the daemon first. Tried in
      a model under systemd 257; `just lint-ansible`, the converge test, `just check` (2026-12-14)
- [x] `just lint-ansible`; the converge test: the forwarder's wait is in its unit as systemd reads
      it, nothing of the card's runs there (no udev, no card), a second apply changes nothing
      (2026-12-14, with `just check`)
- [x] `docs/provisioning.md`: the rule's paragraph, a new one for a card that is in already, and
      what was tried
- [x] The path unit started at the boot too: `DefaultDependencies=no`, the shutdown ordering kept
      by hand; the converge test runs `systemd-analyze verify` on the daemon and `basic.target`
      and fails on an ordering cycle; the docs (2026-12-15: `just lint-ansible`, the converge
      test)
- [x] On a FIBER with the card in: ChirpStack turned off, then on again with an apply, and the
      gateway comes up without a restart; at that start and at a restart of the FIBER, the
      forwarder starts once, without a panic (2026-12-15, `fiber-19cb4010`, 1.1.2 with the
      role's files of main; the first restart found the ordering cycle above)

- Needs: T9.
- Done when: on a FIBER with the card already in, turning ChirpStack on brings the gateway up
  without a restart, and a second apply changes nothing.

### T73. Release 1.2.1: a RAK5146 card taken when ChirpStack is turned on (M1)

Done 2026-12-15: release 1.2.1 published (`a11aad7`, tag `v1.2.1`, run 49525147340; immutable,
latest). FIBER Setup names it since its `d895031` (CI green, 49527802072); its users get it with
FIBER Setup 1.4.1, published 2026-12-15 (`14767af`, tag `v1.4.1`, run 49663122950). The bench FIBER (`fiber-19cb4010`) still runs 1.1.2.
State (2026-12-15): started at the maintainer's word ("yea, tag, release"), after T72. 1.2.1, a
patch: what it brings since 1.2.0 is T72 (`47841a5`, `6c93535`, `78b2eae`, CI green 49506846801):
a card that is in already is taken by the apply, and the MQTT forwarder is started by a path unit
once the concentrator daemon answers, at the boot too. The rest since 1.2.0 is `TASKS.md` and the
docs. The base stays Raspberry Pi OS Lite of 2026-12-05. `just check` on the version change
passed (only the allowed RUSTSEC-2026-0110). The version commit `a11aad7`, its CI
(49522067544) and the dry run (49522081410) green. Tagged `v1.2.1` on `a11aad7`; published
(run 49525147340), its files checked. FIBER Setup names it in `d895031` (its checks passed
here: svelte-check, 29 web tests, fmt, clippy, 108 Rust tests; the screenshots redrawn, they
show 1.2.1); its CI green on Windows, macOS and Linux (49527802072).

- [x] CI green on `main` (`0815233`, the same tree as `78b2eae`'s but `TASKS.md`; 49506846801 on
      `78b2eae`)
- [x] The version commit: 1.2.1 in `agent/Cargo.toml` and the lock file, the docs' examples; CI
      green on it (`a11aad7`, 49522067544)
- [x] The release workflow's dry run on it: the release and the image built and tried
      (49522081410)
- [x] Tagged `v1.2.1`; published, its files checked against `SHA256SUMS` and their attestations
      (run 49525147340, 2026-12-15 11:13 UTC; immutable, latest; the image 660 375 076 bytes,
      3 598 712 832 unpacked as 1.2.0's, its sha256 `8ac27b66...` the same downloaded, in
      `SHA256SUMS` and as GitHub's digest; the archive's `manifest.json` names 1.2.1 and
      `a11aad7` and holds the path unit with `DefaultDependencies=no`; `install.sh` names 1.2.1
      and the archive's sha256; the image, the archive and `install.sh` each with a provenance
      attestation of the tag's run; `components.yaml` FIBER Setup's, byte for byte)
- [x] FIBER Setup names 1.2.1 (its catalog, its preview, the screenshots; `image/components.yaml`
      the tag's, byte for byte): `d895031`, CI green on Windows, macOS and Linux (49527802072)

- Needs: T72 (`78b2eae`).
- Done when: release 1.2.1 is published, its files check out, and FIBER Setup names it.

### T30. The FIBER pages of docs.hardwario.com (M7)

Done 2026-12-13, recorded 2026-12-16: the pages went out in the docs site's new repository,
`hardwario/website-hardwario-docs` (pull request 350, "FIBER: docs on FIBER Setup and the FIBER
platform (EN, CS)", merged 2026-12-13, `efca045`), not in `../docs` (`hardwario/docs`), and have
been kept up since (pull requests 351 and 352, MQTT over TLS and FIBER Setup 1.4.0). Checked in the
night from GitHub: `fiber/` there has every page this task wrote (installation, components, the
`fiber` command, MQTT, TOWER nodes, the front panel, thermometers) and more (first steps, the
advanced installation, LoRaWAN, MQTT over TLS, a changelog); the examples name release 1.2.0 and
TOWER's `cb3b25c`. Two things for the maintainer: the example of `fiber status` shows made-up
image CRCs (`0x6f1c2a90`, `0x1a2b3c4d`), and `../docs` on this computer still holds this task's
first drafts of 2026-11-21, uncommitted, which the published pages replace. Recorded in
`24dc0b8`.
State (2026-11-21): started at the maintainer's word, written in full (not as a draft) in
`../docs/fiber`, kept on this computer: the site publishes what is pushed, and until a FIBER Setup
that installs the platform is out (T12, D24) its readers' FIBER Setup installs the earlier
software. Written the same day, in full, in `../docs` (not committed there): `installation.md` in
place of the setup by hand (FIBER Setup's nine steps with five of its screenshots, the settings,
after the first start, changing the components later, and the platform's installer on a Raspberry
Pi OS written by hand, with the `config.txt` lines never to add); new pages `components.md`,
`thermometers.md` (from a probe to the starter flow and its dashboard, M7's "Done when"),
`front-panel.md`, `tower-nodes.md`, `fiber-command.md`, `mqtt.md`; `introduction.md` says TOWER nodes
now and STICKER planned, and leads to the new pages; the sidebar lists all eight; the 13 Raspberry
Pi Imager screenshots of the old page are removed. Every fact from the platform's own docs, each
checked against them (corrected on the way: a port's LED does not change when a probe is plugged
in, the probes are read every 10 s, `ports.power` and `leds.set` take one port or LED). The site
builds (`npm run build`), the FIBER pages without a warning. Before the pages are pushed, with the
first release: the versions and CRCs in the examples to that release's, the times on the
installation page measured with the ready-made image (D28: the write, the first start, which no
longer downloads), and what is still untried on a FIBER checked again (FIBER Setup's first start
with the platform, ChirpStack with a card;
`fiber radio remove` and `rename` were tried on the bench, 2026-11-21, as the pages have them).
2026-11-23: the installation page's times put to what the bench measured with the ready-made image
(the write 5 to 7 minutes, the first start about 4 minutes with every component ticked, the whole
about 15 minutes), in `../docs` (not committed there).

In `../docs/fiber`. The pages there describe a setup by hand that no longer works.

- [x] The installation page, around FIBER Setup
- [x] New pages: the components, the `fiber` command, the MQTT topics, pairing a TOWER node, the
      front panel; and the thermometers, from a probe to a Node-RED flow
- [x] What the old pages get wrong, put right: the Node-RED installer that is gone, the default
      password, the name of the FIBER, the `config.txt` lines
- [x] Pushed with the first release (D24), its versions in the examples: published in
      `hardwario/website-hardwario-docs` (pull request 350, 2026-12-13), naming 1.2.0

- Needs: a FIBER Setup that installs the platform is out (T12, D24) before the pages are pushed.

### T17. The agent's core (M2)

Done 2026-12-16: the "Done when" held on a FIBER since 2026-11-21 (M2's three lines: the south
bridge flashed by the agent on its own, a stopped flash and a power cut recovered, the fallback
pattern when the agent stops). The last step, the mini-PCIe lines, closed at the maintainer's
word (2026-12-16): `none` and `rak5146` need nothing on GPIO10 and 11 (T2's check 3), and the
LTE modem's PERST# and DTR go with the LTE component, under "Not planned". Commit `623b8a4`,
CI green (run 49749562282).
State (2026-12-16, night): the last open step, the mini-PCIe lines, read again after T2's check 3
(2026-12-14): a RAK5146 USB card needs nothing on GPIO10 or 11 (it does not use pin 22, and pin
31 is its GPS's input), and runs with both left inputs, which is what the agent does today
(nothing in `agent/src` touches them). So for `none` and `rak5146` there is nothing to set. The
LTE modem's levels were never tried (no modem on the bench) and nothing uses the modem: they go
with the LTE component, under "Not planned". The step split so; `docs/provisioning.md` says it.
"Done when" held since 2026-11-21 (M2's three lines, on a FIBER). The maintainer took the
split on 2026-12-16.
State (2026-11-19): on a FIBER: the agent flashed the south bridge, which had the earlier firmware,
on its own at its first start (M2's first line), and again after an update; a flash stopped hard
recovered by itself, and so did a power cut in the middle of the north bridge's write (M2's second
line, T15, 2026-11-21); stopping the agent gives the fallback pattern on the south bridge's pins,
read over SWD (M2's third line, T16); `fiber status`, `power`, `ports`, `leds`, `firmware status`
and `firmware flash` work through MQTT. The voltages were too low until the firmware's fix (T36),
and a single reading was too noisy for the 0.05 V rule: 38 messages on `power` in 2 minutes, so
the agent averages 8 readings now (T36). Left: the mini-PCIe lines (a card). After the agent restarts, the ports are all on and the LEDs automatic
again, whatever a client had set: as the code has it, and now written in `docs/mqtt-api.md`. With no cell
`power` says `"battery": null` since T37.
Earlier (2026-11-18): everything that needs no board is written and tested (`just check` and
the converge test pass on the computer; commit `b8f038d`, CI run 44206746581 green). `fiber agent`
runs: the core's logic (`agent/src/agent/`), the loop around it (the south link every second, MQTT,
requests, port cycles), MQTT through rumqttc without TLS, `agent.toml` with defaults. The agent
carries the south bridge's image (`just build-fiber` builds it in) and flashes the chip through the
flasher's adapters to the real port and GPIO lines; tested against the loop with a fake bus, not
against a chip. The command line's clients are written: `status`, `power`, `ports`, `leds`,
`firmware status` and `firmware flash` through MQTT, `firmware chip` on the bootloader directly
(tested against the simulated one); `power --follow` is not (T19 builds it). The converge test runs
the agent through Mosquitto against `fiber south-simulator` on a pseudo-terminal (step 8d); the
service came with T18. Not done: the mini-PCIe lines (they wait for T2's levels); anything on a
FIBER. Settled: `Hello` carries `VREFINT_CAL`; a board without dividers is a setting (`[board]
dividers`); rumqttc's loop runs in a task of its own, and a publish while the broker is down is
dropped (every retained topic is sent again after the reconnect); the simulator says it runs the
image the program carries, so that the agent leaves it alone; without the south bridge's port the
agent goes on with MQTT (found by T18).

The one program that owns the board. This task gives it the south bridge and its first topics.

- [x] The crates: `tokio` on one thread, `rumqttc` without TLS, `tokio-serial`, `gpiocdev`
- [x] `agent/src/board.rs`: every pin, device path and I2C address of rev 2.1, from
      `docs/hardware.md`. A test that no GPIO is used twice (done with T7, for `fiber doctor`)
- [x] The shape: one task holds the state; MQTT is an adapter around it (the LCD and Bluetooth
      will be two more). The board keeps working while the broker is down
- [x] The south link: `Desired` every second, `Status` and `Hello` read; the counts turned into
      volts (battery: the pin times 2; input: the pin times 398 / 68); PoE or battery, with a
      margin so that it does not flap
- [x] Firmware: the south bridge's image is built into the program (the north bridge's comes
      with T26). A chip whose `Hello` names another image or another schema tag, or that says
      nothing, is flashed (T15). At most three tries for one image in an hour, remembered
      across restarts
- [x] The mini-PCIe card's two lines (GPIO10 and 11) for `none` and `rak5146`: nothing to set,
      both left inputs (T2's check 3, 2026-12-14); the agent leaves them alone, and
      `docs/provisioning.md` says why (2026-12-16)
- [x] The LTE modem's PERST# and DTR: moved to the LTE component ("Not planned"), at the
      maintainer's word (2026-12-16); to be tried with a modem on the bench when it comes
- [x] MQTT: the last will on `status`, every retained topic sent again after a reconnect,
      requests and answers, the `schema` number
- [x] `/etc/fiber/agent.toml`, with defaults that need no file
- [x] The command line as a client of MQTT: `status`, `power`, `ports`, `leds`, `firmware
      status`, `firmware flash` (through the agent). `firmware chip` talks to the bootloader
      itself and refuses while the agent holds the port; `doctor` only reads
- [x] The service: the user `fiber-agent`, read-only system directories, only the devices it needs,
      no capabilities, a watchdog. Written with T18, whose role installs it
- [x] Tests without a board: against the south bridge simulator, the simulated bootloader, and
      a broker inside the test (Mosquitto in the converge test, step 8d)

Watch out: the schematic has a variant of the board without the two voltage dividers. On such a
board the two voltages read nothing useful, and `power` has to say so.

- Needs: T14 to T16.
- Done when: the three lines under "M2" hold on a FIBER.

### T76. The radio with a sub-GHz antenna: the earlier issues on the bench (M5)

Done 2026-12-18, commit `3ae4fe7`, CI green (run 50281422085). Checked on the bench (`fiber-19cb4010`, a sub-GHz antenna on
the north bridge's jack, Core Module B at 5 cm and A at 20 cm, both `radio_button` at the pin):
the levels both ways, the first try of each node (100 clicks each, all at the first try, on a
bench build of `main`), and pairings beside a clicking node (18, nothing lost in a window or a
handshake), with what they mean. What it found: **the FIBER is about 20 dB short of a Core
Module both ways** (T77), and **a click right after another node pairs can be lost on the air**,
in that node's first uplinks (D38). Not checked: the Radio Dongle at 50 cm was never used (it is
a gateway with nodes of its own); the distance between the two Core Modules was not measured.

Started 2026-12-16 at the maintainer's word ("I just connected a sub-gigahertz antenna to the
FIBER radio ... debug the radio-sensitive issues we had previously, run radio tests, and ensure
that you see the expected numbers"). The issues from before: about 80 dB lost between the radios
at 15 to 20 cm (T22, `docs/bench-checks.md` check 4); the north bridge's sending 10 dB short of
its receiving on the same pair; node A at the first try 96.6 % in the 9-hour run, under M5's 99 %
(T27); a node's events lost while another pairs (T53). On 2026-12-16: both nodes paired (A code
625952, B 458287); the levels at the FIBER with the antenna on, off for a minute and on again;
the first click run read 53 % and 34 % at the first try, wrongly (`tower_bench.py` matched about
half the events, which come a few hundredths of a second before `tower exec` answers, to the
click before; fixed with `EARLY`); the run again stopped after 60 clicks a node, when the Mac
left the bench (its USB tree, then its Wi-Fi). The bench build was installed meanwhile. The
logs: `target/bench/t76-*` on the maintainer's computer.

- [x] Both nodes paired with `fiber-19cb4010` (2026-12-16); B at 5 cm, A at 20 cm (the maintainer;
      the levels could not tell)
- [x] The levels (2026-12-18): each node's uplinks as the FIBER hears them; the FIBER's
      acknowledgements as a TOWER radio hears them; against the 80 dB and the 10 dB gap of
      before. The listener: node B itself (5 cm), flashed with TOWER's `radio_beacon` sniffer
      (`role-gateway`, built at the pin) while A clicked 40 times, then `radio_button` again
      (built at the pin; still paired, as a flash leaves the data EEPROM; its clicks arrive).
      All 40 uplinks and their 40 acknowledgements heard, the acknowledgement 41 ms after the
      uplink. At B's spot: A's uplinks at -45 dBm (-44 to -45), the FIBER's +14 dBm at -69 dBm
      (all 40); from that spot B reaches the FIBER at -63 to -64 dBm. So between the FIBER and a
      Core Module 5 cm from its antenna: about 75 dB lost receiving (+12 dBm to -63.5) and 83
      dB sending (+14 to -69), while Core Module to Core Module, roughly 15 to 25 cm apart (not
      measured), loses 57 dB. The FIBER is about 19 dB short receiving and 26 dB short sending
      against a Core Module several times farther away; sending is still 7 to 8 dB short of
      receiving (10 dB in November). Other frames on the channel: 3, at -88 to -98 dBm. The
      board's path is short (the module's `ANT` through R63, 0 Ω, to JP16, a Molex
      `73412-0110`; C56 and C57 not fitted): what is plugged into JP16 (the lead, the antenna,
      their connectors) is the first suspect, not the software
- [x] The first try: `hil/tower_bench.py clicks`, 100 clicks of each node. On 1.1.2 (2026-12-16)
      60 each before the Mac lost its USB: B 96.7 %, A 100 %. On the bench build (2026-12-18,
      one click every 3 s, the nodes in turn): 200 clicks, 200 events, all at the first try,
      both nodes 100 % (M5 asks 99 %)
- [x] The bench build of `main` installed (2026-12-16 15:20; seen 2026-12-18: the installer
      ended with 0, `1.2.2-bench.1` current, north `0xe8f186c1` and south `0xeb1af730` "the one
      carried", gateway `0x6e6f292c` and both nodes kept, the ports as before)
- [x] T53 on the bench: a pairing while the other node clicks (T27's step), no event lost:
      `tower_bench.py pairing fiber@10.0.0.195 <A's port> <B's port>`; the clicks again.
      2026-12-18, 5 runs (3 with A clicking and B pairing, 2 the other way round, a click every
      2 s, the window 12.3 s): every pairing done, 150 clicks and 150 events, 149 at the first
      try; the 25 clicks in an open window all at the first try (on 1.1.2, 2 of 40 lost,
      2026-11-23); the one late click 2.5 s after a window. But the clicks kept one phase, the
      nearest 1.7 s before the window's end, probably just before the request to join: the
      handshake itself not hit yet. Then a click every 1 s and the join moved by 0.2 s a run
      (`--wait`), 6 runs (`target/bench/t76-pairing-3.log`): every pairing done; 2 of A's 180
      events lost (counts 196 and 226), each the click about 0.5 s after the window's end, just
      before or in B's first uplinks (5 confirmed ones, 0.6 to 1.4 s after it pairs); the
      agent's uplink count for A has no gap, so they never reached the agent. The same without a
      pairing: A clicking every 1 s while B restarts every 10 s (B sends 4 uplinks in 0.24 s at
      its start), 70 clicks, 1 lost (count 324), on B's third burst, which lost 2 of its own 4:
      two TOWER nodes on air at once (TOWER's `Duty` access sends without listening; three tries
      200 ms apart plus 0 to 99 ms), which no gateway can undo, TOWER's own neither. Not T53's.
      The script read those runs wrong too: a click kept through a handshake comes about 1.2 s
      late, and with a click a second it was taken for the next click's; fixed (matched by the
      node's count, gaps read in the order sent, by the frame counter; self-test cases). The 6
      runs again with the fix (`t76-pairing-4.log`): each had 1 or 2 clicks in the handshake
      (0.2 to 1.3 s before its end), all kept and passed on within 0.1 s of its end; 1 lost
      (count 536), 1.3 s after the window, in B's first uplinks again. Over the 12 runs at 1 s:
      360 clicks, 3 lost, all 0.4 to 1.3 s after a pairing. Done (2026-12-18): in the window
      and in the handshake nothing is lost; what is left is TOWER's air (above)
- [x] What the numbers say, in `docs/bench-checks.md` (check 4) and in T22, T27 and T53
      (2026-12-18); also `docs/firmware/radio.md` ("Pairing a node": run on a FIBER, and the
      loss right after a pairing); `hil/tower_bench.py` (an event matched to its click by the
      node's count, `pairing`, self-test cases); the 20 dB to T77, the loss right after a
      pairing to D38

- Needs: the bench (the maintainer, 2026-12-16).
- Done when: the levels both ways, the first try of each node and a pairing beside a clicking node
  are measured with the antenna on, and written down with what they mean.

### T53. The north bridge serves other nodes while one pairs (M5)

Done 2026-12-18 (D38), commit `27ccc93`, the bench's numbers in `3ae4fe7`, CI green (run
50281422085). Checked on the bench (T76): 18 pairings at the first try beside a
clicking node; nothing lost in a window or a handshake; the handshake's times on the air
(`JoinConfirm` about 1.22 s after the reveal, in the middle of the 1.0 s to 1.4 s without
answers). The code is `9eec3aa`. What is left, a click lost right after another node pairs, in
that node's first uplinks, is the air's (D38). Earlier (2026-12-16, night):
started without the maintainer ("feel free to work on the product while I am afk"), D30 being
the maintainer's answer already. **Found in the code: the loss is the whole
window, not only the handshake.** While a window is open, the north bridge's loop calls only
`Gateway::pair` (`firmware/north/src/main.rs`, `work`), and `pair` opens every frame under
`JOIN_FRAME_KEY` (`rx_under`): a paired node's data frame does not open, so it is neither
acknowledged nor passed on, from the window's opening to its end (60 s by default, up to 600 s).
The bench run fits it: node B's window was open about 6 s (15:17:05 to 15:17:11), node A clicked
every 2 s, 2 events lost and 1 on a second try. So the first fix needs no measurement: every
frame heard in the window that is not a join goes the way `recv` takes it. The steps put in that
order; the measurement stays for the handshake's own waits. Written the same night: the design
(`docs/firmware/`), the gateway (`crates/tower-air`: `pair` returns `WindowEvent`, uplinks kept
during the wait for the confirmation come out of `take_held`, none taken in during the short wait
for the nonce, where an acknowledgement could cover it; a TOWER node tries an uplink 3 times,
`UPLINK_REPS` in its `firmware/src/taf/node.rs`), 5 new tests and one longer, the old 7
passing, each new rule shown to fail its test when broken; the north bridge's loop. An
independent review then found one real fault (an acknowledgement late in a handshake can cover
the confirmation) and three small ones; all four fixed with 3 more tests. A second review of the
fixed code found no fault at TOWER's timing, and one gap (with a lost confirmation the 900 ms
without answers held all 3 tries of an uplink): the gateway now answers again from 1.4 s after
the reveal, with one more test; `just check` passes (the steps below). Next: the maintainer reads it and says whether to commit; then the bench
(a release, or a bench build, with this firmware). Committed as `9eec3aa`, CI green (run 49749562282); not run on
a FIBER. Next: the bench build, when the maintainer is at the bench.

D30: a node's messages must not be lost while another node pairs. On the bench (2026-11-23, T27)
2 of 40 events of a clicking node were lost during a pairing: the north bridge serves one
handshake at a time, up to 5 s (`WATCHDOG_US` in `firmware/north/src/main.rs`), and a TOWER node
gives up on a frame after a few unacknowledged tries (3 for an uplink, `UPLINK_REPS` in TOWER's
`firmware/src/taf/node.rs`, at most `MAX_REPS`; 200 ms each and up to 100 ms of backoff, in its
`firmware/src/radio/net/mod.rs`).

- [x] Where the loss is: the whole window, read in the code (2026-12-16; the state above)
- [x] The design, in `docs/firmware/` first (2026-12-16): `radio.md` ("Pairing a node"), the loop
      in `north.md`, what the agent gets in `north-link.md` (which still said the uplinks wait
      for the window's end), and `radio-compat.md` ("Where the FIBER's gateway does otherwise,
      on purpose"). Between handshakes an uplink is passed on at once and what waits for its node
      sent after it; while a handshake waits for the confirmation up to 4 are acknowledged, kept
      and passed on at its end, their acknowledgement without the downlink flag, a fifth not
      acknowledged; while it waits for the nonce none is taken in
- [x] The gateway (`crates/tower-air`): `pair` returns a node paired, an uplink, or nothing; the
      uplinks kept during a handshake taken with `take_held`; the frames counted as `recv` counts
      them. Tests on the made-up air (2026-12-16): an uplink between handshakes (acknowledged,
      passed on, its downlink after it, the window still open), one during the wait for the
      confirmation (kept, no flag, the node still pairs, no later), one during the wait for the
      nonce (left; the node's next try kept), a fifth not acknowledged, a failed handshake that
      ends the turn for what it kept, and an uplink without the counter's floor (taken in, not
      acknowledged). Broken on purpose three ways, each failed a test
- [x] The north bridge's loop (`firmware/north/src/main.rs`): the kept uplinks passed on first,
      without a delivery after them; an uplink between handshakes as outside a window
      (`pass_on`). `just check` passes (2026-12-16; `check-host` and `check-north` again after a
      last change to two comments). The image after it: 63.8 KB of code, 5.7 KB of RAM taken
      statically (the chip has 256 KB and 64 KB)
- [x] An independent review (a fresh agent, the code only, 2026-12-16) found: (1) an
      acknowledgement late in the wait for the confirmation can cover it, and a TOWER node sends
      its confirmation once (its `Net::join`), so the pairing fails; (2) an unconfirmed frame left
      is lost for good, as it is never sent again; (3) `handshaking` stays set when a `pair` turn
      is dropped half way and only `recv` follows; (4) the firmware passes the kept uplinks on
      before `add_peer`. Fixed (2026-12-16): during a handshake an answer (an acknowledgement, a
      keyed join's) goes only in the first 900 ms after the reveal (`ANSWER_UNTIL_MS`; TOWER
      measured 1185 ms for the node's shared secret); outside it, and in the wait for the nonce,
      only a frame that would draw an answer is left, and an unconfirmed uplink is kept; `recv`
      clears the flag; the firmware adds the peer first. `docs/firmware/radio.md` and
      `radio-compat.md` say so. 3 new tests (an uplink near the confirmation left, the node
      still pairing; unconfirmed uplinks kept, never acknowledged; a keyed join answered early
      and left late), and the fifth-uplink test moved so that only the room leaves it. Broken on
      purpose four ways (answering for 1.3 s, never leaving, leaving unconfirmed ones too, no
      room check), each failed a test. Not tested: (3), as the made-up air never leaves a turn
      half way, and (4), as the firmware has no tests; both read in the code. A node that
      confirms in less than 0.9 s could still meet an acknowledgement. `just check` passes after
      it (2026-12-16). The 900 ms became 1.0 s to 1.4 s in the next step
- [x] A second review (a fresh agent, the fixed code, 2026-12-16): no collision with the nonce or
      the confirmation at TOWER's timing (the latest answer over about 245 ms before the
      confirmation), nothing acknowledged and lost, no secret left. Found: (1) with a lost or
      wrong confirmation the gateway answered nothing from 900 ms to the wait's end at 1.8 s,
      longer than a TOWER node's 3 tries (432 to 632 ms from the first to the third), so an
      uplink could be lost; (2) the made-up air is lenient (a send takes no time, overlapping
      frames do not collide, the test joiner's nonce comes after 30 ms where TOWER's comes after
      about 76 ms), so the tests show the rules, not the air; (3) a retry of an uplink kept in a
      handshake, heard after it, is acknowledged with the downlink flag and no downlink follows,
      as outside a window and in TOWER; (4) frames left are counted nowhere in `Frames`. Fixed
      (1): no answers from 1.0 s to 1.4 s after the reveal (`ANSWER_UNTIL_MS`,
      `ANSWER_AGAIN_MS`), 400 ms, shorter than any 3 tries; a test with a wrong confirmation
      (the third try gets in), and the limits broken four ways, each failing a test. Also a keyed
      join is left only when addressed to 0, as `take_in` answers. Not fixed, written here:
      (2) is the bench's to show (the steps below); (3) is older than T53 and TOWER's own
      behaviour; (4) needs a field in the north link's `Status` and the agent's, and the frames
      it misses are unknown nodes' or forged ones in less than 0.5 s per handshake. A fifth
      uplink in a failed handshake can still be lost (the room stays full to the wait's end).
      `docs/firmware/radio.md` and `radio-compat.md` say so. `just check` passes after it
- [x] Committed and pushed, CI green (run 49749562282) (the maintainer said so, 2026-12-16): `9eec3aa`
- [x] A bench build (`just release`, served to the bench FIBER, as before the first release; the
      agent writes the north bridge by itself), not a tag: the maintainer's word (2026-12-16) is
      to tag only after the bench holds. `1.2.2-bench.1` on `fiber-19cb4010` (installed
      2026-12-16, seen 2026-12-18 with main's north image `0xe8f186c1`; T76)
- [x] Where the handshake's own time goes, measured on the bench: the north bridge's X25519
      between the node's nonce and the reveal is the one step in which nothing is heard (the radio
      stands by between receives, `firmware/north/src/radio.rs`; a node's frame then draws no
      acknowledgement, and the node sends it again 200 ms or more later); and when the node's
      confirmation comes after the reveal, on each Core Module the bench has: the stretch without
      answers, 1.0 s to 1.4 s, rests on TOWER's 1.2 s. 2026-12-18 (T76), node A paired while
      node B ran TOWER's sniffer, the times by its clock: `JoinReq` 55 B at 0 ms, `JoinResp`
      71 B at 63 ms (sent about 30 ms after the request), `JoinNonce` 39 B at 108 ms,
      `JoinReveal` 47 B at 211 ms (about 80 ms after the nonce: the X25519, the stretch in which
      nothing is heard), `JoinConfirm` 31 B at 1447 ms (about 1.22 s after the reveal, 0.2 s
      from each edge of the 1.0 s to 1.4 s); then the node's 5 first uplinks, each acknowledged
      42 ms later, from 0.55 s after its confirmation and within 0.4 s. Node A only; node B's
      timing not taken (it was the sniffer)
- [x] On the bench: T27's step again, 40 clicks of one node while the other pairs, none lost
      (2026-12-18, T76; `hil/tower_bench.py pairing`): 18 pairings, each at its first try, one
      node clicking every 2 s (6) or 1 s (12). Nothing lost in a window or a handshake: in the
      11 runs read with the final script every click in a window at the first try and every
      click in a handshake kept and passed on within 0.1 s of its end. 3 of 360 lost at a click
      a second, each 0.4 to 1.3 s after the pairing, where the new node sends its 5 first
      uplinks; the same loss when that node restarts and sends its 4 (1 of 70): two TOWER nodes
      on air at once (they send without listening), not the gateway's to prevent

- Needs: D30 (2026-11-23).
- Done when: on the bench a node clicking through another node's pairing loses no event.

### T80. The Rust libraries of 2026-12-24 (M0)

Done 2026-12-29, commit `7d1fe07`. Checked: the parts of `just check` and the container tests, CI green
(51562690180), and both new images on a FIBER (T81's session): flashed by the update from 1.2.1, both nodes
heard, 10 of 10 clicks each.

By hand, ahead of Renovate (T74). `cargo audit` finds no known vulnerability in any lock, so this is
upkeep, not a repair. What `cargo update` offers on 2026-12-24: about 45 libraries, none yanked, all
of them within their major version but one, `serde-saphyr` (the YAML; 3.1.0).

- **Not moved:** the TOWER crates (their pin); `rust-toolchain.toml` (D21); `embassy-time` and
  `embassy-time-driver` (0.5.2 and 0.2.3 are out, but T68 moves every embassy crate together);
  `postcard-schema` and `postcard-derive` (pinned exactly in `crates/protocol`: the schema tag).
- **`postcard` 1.2.0** goes into both firmwares and the agent. It writes varints another way, in the
  same bytes: 421,088 values of every kind written with 1.1.3 and 1.2.0, not a byte different
  (2026-12-24), so TOWER's nodes on 1.1.3 are not touched either. Any library that moves in a firmware's lock makes a new image, which the
  agent flashes after the next update.

- [x] The five locks (the root, `firmware/south`, `firmware/north`, `examples/rust`,
      `hil/radio-spike`), the same version of a library in each; what is younger than 14 days
      compared with the version before it, ahead of the first build (2026-12-24: nothing out of
      place; the build scripts and the derive code read, the large ones, `tokio`, `libc` and
      `generator`, searched for calls that start programs, open connections or read the
      environment). `serde-saphyr` 3.1.0 and `granit-parser` 3.1.1 were looked at only after their
      first build: no build script, no unsafe code, and what opens files is in features that are
      off here. No library is new, ten are gone from the locks
- [x] `serde-saphyr` 3.1.0, moved (2026-12-24). 21 files, good and bad, read by the program before
      and after: all that is valid reads the same, FIBER Setup's seed too; the messages name the
      allowed values in backticks. One change: a number or `true` in quotes is refused, which
      `docs/provisioning.md` promised already ("`true` and `false` only")
- [x] `just check`, in parts (2026-12-24; 269 tests); the south bridge 16,492 bytes of 24 KB; both
      images changed
- [x] `just check-converge`, `just check-install`, `just check-container` (2026-12-24)
- [x] On a FIBER (2026-12-29, T81's session): the update from 1.2.1 flashed both (south `0x0e19bb59`, north
      `0x6f7e1c1f`), both nodes heard, 10 of 10 clicks each, before and after a restart

- Needs: a FIBER for the last step (the same bench as T79's).
- Done when: the locks are current but for what is named above, CI is green, and both images have
  run on a FIBER.

### T82. The shell scripts under `shellcheck` 0.12 (M0)

Done 2026-12-29, commit `d3cd5df`. Checked: `just check` with 0.12, `shellcheck` 0.11 on the same
files, the installer's, the container and the converge tests, an image built and started with the new
scripts, CI green (52557420322). Its `install.sh` ran on a FIBER with
T81's bench builds (2026-12-29 and 2026-12-30).

Found on 2026-12-29 (T81): Homebrew moved this Mac's `shellcheck` to 0.12.0 on 2026-12-24, and `just
check` stops there with 28 warnings in scripts that did not change: 27 of a new check, SC2337 (`cmd |
grep -q` under `pipefail`: when `grep` leaves early, `cmd` can fail with it), and one SC2115
(`provision/image/build.sh`, `"$root"/run/*`). CI has 0.11.0 and is clean. None is known to have
failed: what is piped is a few lines, written at once. But 4 of them are `! cmd | grep -q ...` in the
converge test, "this port is closed": there the race would let the test pass with the port open.

- [x] `provision/install.sh` and `install-test.sh`: the package's state read without a pipe;
      `image-test.sh` and `converge-test.sh`: `grep -q ... < <(...)`, and where the command's own exit
      status counts (`fiber ...`), its output read first; `${root:?}` in `build.sh`
- [x] `just check` with 0.12; `shellcheck` 0.11 on the same files: clean (2026-12-29)
- [x] `just check-install`, `just check-container` (2026-12-29)
- [x] The image built and started with the new `build.sh` and `install.sh` (2026-12-29)
- [x] `just check-converge` (2026-12-29)
- [x] Committed at the maintainer's word, CI green (2026-12-29)

- Done when: `just check` passes with `shellcheck` 0.11 and 0.12.

### T81. The base: Raspberry Pi OS Lite of 2026-12-24, and the next release (M1)

Done 2026-12-30: release 1.3.0 published (`9c27f14`, tag `v1.3.0`, run 52747498369; immutable, latest), on
Raspberry Pi OS Lite of 2026-12-24, tried on a FIBER before it. FIBER Setup does not name it yet; what it
needs is in the checklist below. The bench builds of `target/t81/` are deleted, the session's scripts kept.

State (2026-12-29): started at the maintainer's word. Release 1.2.1 stands on Raspberry Pi OS Lite
of 2026-12-05. The maintainer compared the package lists (`.info`) of the two images: 32 of 635
packages changed, none added or removed, several of them Debian's security updates: `sudo`
(DSA-6727-1, DSA-6727-2), `wpasupplicant` (DSA-6715-1), `dbus` (DSA-6692-1), glibc (DSA-6693-1),
shadow (`passwd`, `login.defs`; DSA-6714-1), the Samba libraries. NetworkManager, BlueZ, OpenSSL and
the Wi-Fi firmware have new Raspberry Pi builds too. How much each one touches a FIBER has not been
checked. The image was 5 days old on 2026-12-29; the maintainer accepts that for the security
updates. The kernel is the same (6.18.65), and so are the files on the boot partition; the disk ID
is new (`22d631a0`), which nothing pins, and the root partition is 8 MB larger. The image is built from
this tree, its first start without a network passed, its packages and accounts are read (below); the
bench build `1.3.0-bench.1` and its image are in `target/t81/bench/`, and that image's first start
passed too. The maintainer's answers the same day: the release is 1.3.0; T81 is committed and pushed
now; D39 is choice 1; T82 is done before the session, so the bench build and its image are made
again after it (`install.sh` changes). The step by hand is documented, and the new
bench build is ready; CI is green on the pushed commits. The session on the FIBER was held the same day on
`fiber-19cb4010` (RAK5146 card): steps 1 to 11 passed, and Wi-Fi of step 12 (the results are under the
checklist below; the scripts and what they said in `target/t81/session/`). The maintainer on 2026-12-30:
T84's first part (the cut install) comes before 1.3.0, with a new bench build and the update tried again;
1.3.0 was also to wait for an uplink and a downlink of a LoRaWAN device (T79). Ethernet passed that morning,
so all 12 steps have, but for that device, and T84's first part is done and tried on the FIBER. The
maintainer then, the same day: 1.3.0 does not wait for the LoRaWAN device, and the test is confirmed. T84's
commit is `42741a4`. The version commit is `9c27f14`; its dry run and its CI are
green. Tagged `v1.3.0` on it on 2026-12-30; published by run 52747498369.

- [x] No newer image out (2026-12-24 is what `raspios_lite_arm64_latest` and Raspberry Pi Imager
      name, 2026-12-29); the new one's sha256 from the `.sha256` file, `.os.json` and the download, and
      the unpacked one's from `.os.json` (`69072357...`). The signature is good, by a subkey of
      `F4AADD86C4687D69AE04543E796C114AD12B2292`, "Raspberry Pi Downloads Signing Key" (made
      2025-11-24, it signs the images since 2026-09-15 at least). Not confirmed: that the key is
      Raspberry Pi's. It is only on the public key servers; the key their site publishes is an older
      one (`54C3DD61...`), which has not signed it
- [x] `provision/image/base.env`; the new image's `config.txt` compared byte for byte with
      `provision/tests/fixtures/config.txt.stock`: the same, so both fixtures stay; the fixtures'
      README (2026-12-29)
- [x] The documents that name the base: `docs/provisioning.md` ("The ready-made image"), the example
      in `docs/cli.md` (`docs/release.md` gets its line with the release)
- [x] `just lint-ansible`, `just check-converge`, `just check-install`, `just check-container`: passed
      (2026-12-29). `just check` stops on this Mac at `shellcheck` 0.12.0, which came after T80's
      checks and warns about scripts nobody changed (T82). Everything before it passed, `shellcheck`
      0.11.0 (what CI has) finds nothing, and the checks after it passed on their own
- [x] A release built, `just image` and `just image-test` on it, from a folder with only its files
      (2026-12-29): 661,104,696 bytes packed, 3,611,295,744 unpacked (the release's own values will
      differ); the first start without a network brought every component up
- [x] In the built image (2026-12-29), against 1.2.1's published one: the same 32 packages moved and
      nothing else, none added or removed; `sudo` 1.9.16p2-3+deb13u9, `wpasupplicant`
      2.10-24+rpt3+deb13u2, `dbus` 1.16.6-0+deb13u1, `libc6` 2.41-12+rpt2+deb13u6, `passwd`
      4.17.5-0+deb13u1; `apt` has nothing newer for any package that day. No new account and no new
      group (`/etc/passwd` is the same, byte for byte), so FIBER Setup's list needs nothing
- [x] The version number: 1.3.0 (the maintainer, 2026-12-29). New since
      `v1.2.1`: this base; Node-RED 5.0.12, its dashboard 1.39.0 and the concentrator daemon 4.7.2, which
      an update moves on a FIBER in use (T79); other nodes are served while one pairs (T53); the
      Rust libraries, and a number or `true` in quotes refused in `platform.yaml` (T80)
- [x] A checklist for one session with a FIBER with a RAK5146 card, for the maintainer (below)
- [x] Debian's security updates on a FIBER: nothing installs them; the choices are D39 (proposed
      only, nothing built)
- [x] The step by hand for the system's updates (D39), 2026-12-29: `docs/provisioning.md` ("The
      system's own updates"), with a line in the README, `docs/cli.md` and `docs/release.md` (the newest
      base before every release). Tried on 1.2.1's published image in a container, every component on:
      32 packages moved, `apt` asked nothing, every service up after a restart, an apply changed
      nothing. `initramfs-tools` failed there at first, as a container has no disk for `/` (`MODULES=most`
      and `dpkg --configure -a` finished it); a FIBER has one, and the session shows it (step 8)
- [x] The bench build and its image made again with T82's changes (2026-12-29): in
      `target/t81/bench/`, the image's sha256 `f21fc0d5...`; its first start without a network passed
- [x] The test on the FIBER, confirmed by the maintainer on 2026-12-30 (no version change, tag or release
      before)
- [x] Committed and pushed at the maintainer's word (2026-12-29), the notes of T77 and T80 in a commit
      of their own before it (`99795fe`, `110a7a3`); CI green (52553903483)
- [x] CI green on `main` with T84 (`42741a4`, 52741216934)
- [x] The version commit: 1.3.0 in `agent/Cargo.toml` and the lock file, the docs' examples; CI green on it
      (`9c27f14`, 52744384969)
- [x] The release workflow's dry run on it (`9c27f14`, 52744383687)
- [x] Tagged `v1.3.0`; published (2026-12-30 12:24 UTC; immutable, latest), its files checked: the same
      downloaded, in `SHA256SUMS` and as GitHub's digests; the archive, `install.sh` and the image each with
      a provenance attestation of the tag's run; `manifest.json` names 1.3.0 and `9c27f14`; `install.sh`
      names 1.3.0 and the archive's sha256; `image.json` names 1.3.0 and `raspios-lite-arm64-2026-12-24`.
      `docs/release.md`
- [x] For FIBER Setup, which is not changed from here:
      - `install.sh`: `2ff6efcc4b9e5a64e66da6e7d3e8864e501421b3d2b1c2deca3d3d39539601b3`
      - the archive: `a9b5a5c792bd656e0c9ecd87e4a05daff1ff52490853b7446ac8eb16c1c1ab99`
      - the image: `6f7b7f2073bf416e4fd6acff218fdc1a32e572842eb2d0a63070c48eb97e82c7`, 659 269 640 bytes
      - the image unpacked: `890e958bb253ebe4dc78d9435722bd28f897153da70f56ec57f963b0647c55d2`,
        3 611 295 744 bytes
      - `provision/components.yaml` changed since 1.2.1: Node-RED takes 499 MB installed, 490 before
      - no new system accounts: every one in the image's `/etc/passwd` is in its `SYSTEM_USERS`, but `_apt`,
        which cannot be chosen, and `pi`, the login itself
- [x] The published release on the FIBER (2026-12-30): `fiber platform update` there, from GitHub over
      Ethernet, from `1.3.0-bench.3` in 3 min 14 s: every component `ok`, Node-RED, ChirpStack and their
      settings as before, both nodes paired, 6 of 6 clicks each. It flashed both bridges (south
      `0xcbc73128`, north `0xdd2a5354`): GitHub's firmware images have the size of this Mac's but not the
      same bytes; the likely reason is the build's folder, which changes the order of the code

**The session on the FIBER.** It erases the FIBER twice. Needed: a RAK5146 card with its antenna, a
LoRaWAN device that takes a downlink, 2 TOWER nodes, Wi-Fi and an Ethernet cable. The build under
test is `1.3.0-bench.1`, in `target/t81/bench/` (the program in it still says 1.2.1).

First the update, from 1.2.1:

1. Write 1.2.1 with FIBER Setup 1.4.1, every component on, the card chosen (the bench unit runs
   `1.2.2-bench.1`, so an update from there would not be this test). Pair both nodes, add the card's
   gateway and the device in ChirpStack, deploy a flow of your own in Node-RED. Write down `fiber
   firmware status`, `fiber radio nodes` and the gateway's ID.
2. On the computer, in `target/t81/bench/releases`: `python3 -m http.server 8000`. On the FIBER:
   `sudo env FIBER_RELEASES_URL=http://COMPUTER:8000 fiber platform update --to 1.3.0-bench.1`. It
   ends with 0.
3. `fiber platform status`: every component up. `sudo fiber platform apply`: nothing changed.
4. Node-RED: 5.0.12 in its menu, the same login, your flow there and running, the dashboard opens.
5. Both bridges: `fiber firmware status` shows other images than in step 1, and both answer. Both
   nodes are heard without pairing again: 10 clicks each.
6. ChirpStack: the gateway is seen again within a minute, one uplink, one downlink. The new daemon
   runs: `systemctl status fiber-concentratord` names 4.7.2.
7. Restart the FIBER: steps 3, 5 and 6 hold.
8. The system's updates by hand (D39): this FIBER still has the packages of 2026-12-05. Over SSH on
   Wi-Fi: `sudo apt update && sudo apt full-upgrade`, then a restart. SSH stays through it, or can be
   opened again; `dpkg --audit` prints nothing; steps 3 to 6 hold.

Then the new image:

9. Write `target/t81/bench/image/*.img.xz` with FIBER Setup as your own image, with **no component
   chosen**. With one chosen, FIBER Setup's script would install 1.2.1 over it, the release it names.
10. The FIBER comes up on Wi-Fi, SSH answers, `df -h /` shows the whole eMMC. `cat
   /etc/fiber/image.json` names `raspios-lite-arm64-2026-12-24`.
11. Without the internet, if you can: put the seed (`docs/provisioning.md`, "The seed", with
    `chirpstack: true` and the card) into `/boot/firmware/fiber-seed.yaml` and run `sudo bash
    /opt/fiber/install.sh`. Every component comes up, and steps 4 to 6 hold (pair the nodes and add
    the gateway anew).
12. The network: Wi-Fi back after a restart and after the access point was off for a minute; then the
    Ethernet cable in (an address, SSH through it), Wi-Fi off, the cable out and in again; the
    address on the display is right each time. `sudo` takes the login's password.

**What the session showed** (2026-12-29):

- Step 1, 1.2.1 by FIBER Setup 1.4.1's command line: written and read back in 211 s, every component
  `ok` at the first start, Node-RED 5.0.10, dashboard 1.34.1, the daemon 4.7.1, south `0xeb1af730`,
  north `0xb1b22eb2`. The card's gateway seen by ChirpStack, with frames of devices nearby. 10 of 10
  clicks from each node.
- The Wi-Fi gave the FIBER 192.168.1.148 from a DHCP server at 192.168.1.1, and the Mac, on the same
  network, 10.0.0.105 from one at 10.0.0.254. The two reach each other over IPv6 (link-local) only.
  Not the FIBER's fault: two DHCP servers answer there.
- On 1.2.1, node B's pairing window opened about 1 s after node A had paired: the FIBER showed both as
  paired, but A was back at its old gateway. A TOWER node keeps a pairing only once its first message
  under it is acknowledged, and 1.2.1 serves no other node during a window (T53). To be tried the same
  way on the new build.
- Step 2, the update, not finished: base, Mosquitto and the agent `ok`, both bridges flashed (south
  `0x0e19bb59`, north `0x6f7e1c1f`), both nodes heard without pairing again, 10 of 10 clicks each.
  Node-RED's `npm install` was still running after 9 minutes: over 192.168.1.1 the FIBER got a few KB/s
  (npm's page of 0.6 MB: over 15 s; the Mac over 10.0.0.254: 0.13 s). Told to refuse that DHCP server
  until its restart (`nmcli device modify wlan0 ipv4.dhcp-reject-servers 192.168.1.1`, 19:01), the FIBER
  went off the Wi-Fi for about 5 minutes and came back at 192.168.1.148 by itself; the Mac no longer
  reaches it. At 19:33 the apply still runs (`state=running step=5/6 component=node-red` on Avahi), 44
  minutes in. The display shows only that step until the apply ends: it looks stuck (the maintainer:
  "stuck on step"), says nothing of a slow network, and hides the address. The buttons beep. An apply may
  take up to 2 hours (`TimeoutStartSec`).
- `RESET` pressed in the middle of that (20:38): back on the Wi-Fi in about 20 s, reachable again over
  IPv6, and the apply went on by itself with the new release. npm had been cut off while unpacking:
  `/usr/lib/node_modules/node-red` with 240 packages but no `package.json`, the old one moved to
  `.node-red-eOn6FCQ9`, Node-RED down since 19:36 UTC. The role looks at `package.json` alone, so a cut a
  little later could pass for a whole install: to be looked at. From 20:40 the downloads go through the
  Mac (a proxy over SSH, a drop-in in `/run` that a restart removes), as the Wi-Fi's internet was too slow.
- Steps 2 and 4 to 6, the update done at 20:43, 2.5 minutes after the restart with the fast downloads: every
  component `ok`; Node-RED 5.0.12 and dashboard 1.39.0 with the same login, `flows.json`, `platform.yaml`
  and secrets the same byte for byte, the test flow running; the daemon on 4.7.2, the card's gateway seen
  again, frames of devices nearby; 10 of 10 clicks from each node without pairing again; npm left
  nothing of the cut install behind.
- The two nodes paired one right after the other, as had failed on 1.2.1: both keep the FIBER as their
  gateway, 5 of 5 clicks each (once).
- Step 3: a second apply changed nothing. Step 7, a restart: on SSH again after 33 s, everything as
  before, 6 of 6 clicks each, the gateway seen again.
- Step 8, the system's updates by hand, over SSH on Wi-Fi: 32 packages (112 MB, downloaded before, through
  the Mac) installed in 85 s, no question asked, no error, `initramfs-tools` too. The FIBER was off the
  Wi-Fi for 13 s and the SSH session lived on. After the restart (28 s to SSH): every component up,
  Node-RED with its flow and login, 10 of 10 clicks each, the gateway seen, `dpkg --audit` empty.
- Steps 9 and 10, the new image (FIBER Setup 1.4.1's command line, an own image file, `--components
  none`): written and read back in 208 s; about 40 s after `RESET` on the Wi-Fi with SSH, a host key of its
  own, the root grown to the eMMC (6.7 GB), `image.json` with `raspios-lite-arm64-2026-12-24`, `sudo` with
  the login's password, `sudo` deb13u9, `wpasupplicant` deb13u2, `dbus`, glibc and shadow at the versions
  asked for, no component running, no failed unit.
- Step 11: every component turned on by the seed, the default route taken away first: exit 0 after 229 s,
  no download, the seed gone, secrets of its own. Node-RED 5.0.12, the login, a flow, MQTT on 1884 only
  with the login; the two nodes paired one right after the other again, 10 of 10 clicks each; the card's
  gateway seen, on the daemon 4.7.2.
- Step 12, Wi-Fi: switched off for 60 s on the FIBER (`nmcli radio wifi off`; the access point itself
  was not switched off): back 6 s after it was on again. A restart: SSH after 28 s, everything as before.
- Step 12, Ethernet (2026-12-30, the cable from the 10.0.0.x network): 10.0.0.114 at 1 Gbit/s beside the
  Wi-Fi's 192.168.1.148, the cable first (metric 100 against 600). With the Wi-Fi off: SSH by address and
  by name, Node-RED, ChirpStack, MQTT on 1884, 1883 closed, npm's page in 0.16 s. A restart with the cable
  in: SSH after 28 s. The cable pulled for 20 s: on the Wi-Fi after 6 s, back on the cable within a
  second of plugging it in. The display showed the right address both times (the maintainer).
- The radio on 2026-12-30, after the FIBER was put on the cable: node A at -98 dBm (-78 to -81 the evening
  before, the same firmware), every click sent twice; node B not heard at all, 0 of 13. Explained by the
  maintainer the same day: no antenna on the north bridge's jack, and the FIBER moved about 1.5 m farther
  from the Core Modules that morning. Not a fault of the firmware. Whether the antenna was already off in
  the evening is not known. With the antenna put back, the FIBER left where it was: node A from -102 to
  -81 dBm, node B heard again at -100 dBm, 4 of 4 clicks each. No more levels are measured on this unit
  until `JP16` is turned (the maintainer: pointless before that; T77).
- One downlink without a device: a proprietary frame at 869.525 MHz given to the gateway over MQTT; the
  new daemon answered `OK` and counted it (`tx_emitted: 1`).
- Found on the way: an update whose download is slow or cut (T84).
- Left on the FIBER: the new image, updated to the published 1.3.0 on 2026-12-30, every component on, login
  `fiber`, both Core Modules paired, a test flow (tab "T81 session").

- Needs: a FIBER with a RAK5146 card for the test (the same session as T79's and T80's open steps).
- Done when: a release stands on Raspberry Pi OS Lite of 2026-12-24, tried on a FIBER, and FIBER
  Setup's side has what it needs to name it.

## Decisions ahead

None open.

## Decisions done

- **D40. What do `ports.power`, `leds.set` and `leds.auto` answer while the south bridge is silent?** (T75,
  2026-12-30) Today `ok`: the agent keeps what was asked and sends it when the south bridge answers again,
  and `ports/{n}` shows what was asked, not what the port does. The document's table of 2026-12-16 promised
  `south_bridge_silent`, which the agent never answered. What counts: a client sets its ports and LEDs again
  when `status` comes back `online` (`docs/mqtt-api.md`), and that is before the south bridge's first
  `Hello`, so an agent that refuses must wait a few seconds after its start before it does.

  Choices:
  1. **As today** (recommended then): `ok`, and `firmware/south` says whether the south bridge answers. Nothing
     to build, and it is how a node's settings work too (`set/{prop}`). The document says it (done with
     T75).
  2. **`south_bridge_silent`** once the south bridge has been silent for some seconds, and nothing kept: a
     client that turns something off for a reason learns at once that it did not happen.

  **Answered 2026-12-30: choice 2,** an error. A client that turns something off learns at once that it
  did not happen. The work is T86.

- **D39. Who installs Debian's security updates on a FIBER?** (T81) Today nobody. Read on 2026-12-29 in
  the code, the documents and the images: `apt-daily` and `apt-daily-upgrade` start every day and do
  nothing (no `APT::Periodic` setting, no `unattended-upgrades`), and an apply installs only the
  packages that are missing. So `fiber platform update` moves Node-RED, its dashboard and the
  concentrator daemon, and never Mosquitto, Redis, Node.js, ChirpStack or the system. What counts:
  - **Two sources.** 32 packages (112 MB) wait for 1.2.1's image today: 12 in Debian's security source
    (`sudo`, D-Bus, shadow, Samba), 20 in Raspberry Pi's archive, glibc and `wpasupplicant` with their
    security fixes among them. That archive has no part for security alone, and its versions sort above
    Debian's, so Debian's own setting for security updates misses those two.
  - **Restarts of services.** Mosquitto, Redis, ChirpStack, SSH, Bluetooth, NetworkManager and
    `wpa_supplicant` restart when they are upgraded (their packages' scripts), so Wi-Fi and MQTT drop
    for a moment. D-Bus asks for a restart of the FIBER. A new OpenSSL or glibc is used by a running
    program only once that restarts.
  - **The kernel** comes from Raspberry Pi's archive too and runs only after a restart. An update to a
    newer kernel has not been tried on a FIBER yet.
  - **Without the internet** `apt` brings nothing: only a newer image does, which erases the FIBER.
  - **Power.** A FIBER without a battery that loses power in the middle of an upgrade can be left with
    packages half installed.
  - **The law.** The EU's Cyber Resilience Act applies from 2027-12-11 and asks for automatic security
    updates, on to begin with and easy to turn off, "where applicable" (Annex I, part I, 2(c)). Whether
    and how that holds for the FIBER is a lawyer's question.

  Choices:
  1. **(Recommended)** In two steps. With the next release: a documented step by hand (`sudo apt
     update && sudo apt full-upgrade`, then a restart), and the newest base in every release. Then a
     task of its own: `unattended-upgrades` behind a setting that is on to begin with, from Debian's
     security source and Raspberry Pi's archive, without the kernel, the boot firmware, NodeSource and
     ChirpStack, at night, never restarting the FIBER by itself; `fiber doctor` says when a restart is
     due. What it costs: NetworkManager and Bluetooth move without a test of ours, and Wi-Fi drops for
     a moment.
  2. `unattended-upgrades` with Debian's own settings: the least to build, but it misses glibc,
     `wpasupplicant`, OpenSSL and the kernel.
  3. The step by hand alone: nothing moves by itself, and most FIBERs would never get an update.
  4. An upgrade while the image is built: it helps only new FIBERs, and on a fresh base it does nothing
     (0 packages on 2026-12-29); moving the base does the same with what Raspberry Pi has tested.
  **Answered (2026-12-29):** choice 1. The step by hand is documented with 1.3.0 (T81); the automatic
  updates are T83.

- **D38. Does T53's "Done when" hold, with a click lost right after another node pairs?** (T53, T76)
  On the bench (2026-12-18) nothing was lost in a pairing window or a handshake, over 18 pairings.
  But at a click a second, 3 of 360 clicks were lost 0.4 to 1.3 s after a pairing: right after it
  pairs, a TOWER node sends 5 confirmed uplinks, from about 0.6 s to at most 1.4 s after it pairs,
  and a click of another node then meets them on the air. The same happens when that node restarts
  (1 of 70, B's own frames lost too): TOWER's nodes send without listening first. At a click every
  2 s, 0 of 150. Choices:
  1. Yes: T53 is done. The loss is two nodes on air at once, which no gateway can prevent
     (TOWER's own neither); `docs/firmware/radio.md` says so.
  2. No: T53 stays open until the loss is gone. That needs TOWER's nodes to listen first or
     to spread their first uplinks, a change in TOWER, which D1 rules out here.
  **Recommended: 1.** The fix D30 asked for (the window and the handshake) holds on the bench,
  and what is left is not the FIBER's.
  **Answered (2026-12-18):** choice 1, T53 is done.

- **D37. Where does Renovate run, and where is its shared configuration?** (T74, after D33) D33
  wants one configuration for GitHub and the private GitLab. Choices:
  1. Self-hosted on the private GitLab's CI (GitLab's `renovate-runner` template), one scheduled
     pipeline with a job for each platform (GitLab, and GitHub with a token of a GitHub App), the
     shared preset in a repository of its own.
  2. Self-hosted on GitHub Actions (`renovatebot/github-action`) for GitHub, and the GitLab
     template for GitLab: two places that run it, one preset.
  3. Mend's hosted Renovate app on GitHub, and self-hosted on GitLab.
  **Recommended: 1.** One place runs it and holds its tokens, and the private GitLab's runners
  already exist; HARDWARIO's own word on where tokens may live decides it, which is why it is
  asked. Not tried.
  **Answered (2026-12-16):** choice 1, self-hosted on the private GitLab's CI, one scheduled
  pipeline with a job for each platform, the shared preset in a repository of its own (T74).

- **D36. Error codes beside the sentences?** (T28, issue 4, proposal B) The app has to match
  `wrong password`, `no such network` and `no address` to tell the user something useful; any
  change of wording turns them into a general failure. The answer's format is MQTT's
  (`docs/mqtt-api.md`, "Requests"). Choices:
  1. A stable `code` beside `error` (`{"id":"a1","ok":false,"code":"wrong_password","error":"wrong
     password"}`), on MQTT and Bluetooth alike, every error the agent answers with a code of its
     own, the codes listed in the two documents. MQTT's schema rule lets a new key in without a
     new schema number, so it stays 1.
  2. Codes on Bluetooth only: `wrong_password`, `no_such_network`, `no_address`, `failed`.
  3. No codes; the sentences are promised never to change.
  **Recommended: 1.** One format for both, as now, and the agent's clients (`fiber` itself, the
  Node-RED flows) gain from it as much as the app.
  **Answered (2026-12-16):** choice 1, a stable `code` beside `error` on MQTT and Bluetooth
  alike; the schema stays 1. To be written in `docs/mqtt-api.md` and `docs/ble.md` first, then
  built in the agent.

- **D35. The 5 minutes: from the press, or from the last request?** (T28, issue 4, proposal A)
  The draft drops the link when 5 minutes from the press end, whatever it does, so a
  `wifi.connect` (up to 45 s) sent at 4:40 loses its answer. Choices:
  1. As the app's side proposes: 5 minutes from the press until a phone has paired (connecting
     and reading `info` do not extend it); once paired, 5 minutes without a request on `rpc_rx`, a
     request counting until its answer is sent; the display's count starts at 5:00 again on each
     request; and a hard limit of 30 minutes from the press, so a phone that keeps asking cannot
     hold the FIBER (and, one phone at a time, keep everyone else out).
  2. As now: 5 minutes from the press, but a request that runs keeps the link until its answer.
  **Recommended: 1.** It is what the app expects, and the hard limit keeps the window bounded.
  **Answered (2026-12-16):** choice 1, as the app's side proposes: 5 minutes without a request
  once paired, with a hard limit of 30 minutes from the press. To be written in `docs/ble.md` and
  built in T29.

- **D34. Does the FIBER keep the bond of the phone that paired?** (T28, GitHub issue 4, finding 3)
  The draft says bonds are not kept. But the phone keeps its keys: the next time it encrypts with
  them, the FIBER refuses, and the phone does not pair again by itself. HARDWARIO Manager removes
  its own bond on Android; iOS gives an app no way to, so an iPhone needs *Settings, Bluetooth,
  Forget This Device* before every later session with the same FIBER. The app's side needs one of
  the two written in the profile. Choices:
  1. The FIBER keeps the bond of the last phone that paired, one at most: replaced by the next
     pairing, removed by *Forget the phone* in the menu. The same phone again needs no passkey.
     The press is still needed: a FIBER that does not advertise takes no LE connection (with
     classic Bluetooth off, T29). An iPhone whose bond another phone replaced, or whose FIBER was
     written again by FIBER Setup, still needs *Forget This Device*.
  2. No bonds, as now; the profile says what an iPhone user does, and the app tells them first.
  **Recommended: 1** (the app's side prefers it too). The press still guards every session; only
  the passkey is skipped, and only for the last phone.
  **Answered (2026-12-16):** choice 1, the FIBER keeps the bond of the last phone that paired.
  To be written in `docs/ble.md` and built in T29.

- **D33. Who keeps the dependencies current?** (T65) Dependabot opened pull requests that nobody
  took up (two here, 1 and 2 weeks old), moved crates in the root lock only (`postcard` for the
  agent and not for the firmwares), and runs only on GitHub, while HARDWARIO also works on a
  private GitLab. Choices:
  1. Dependabot set up across all five locks, grouped by crate: GitHub only.
  2. Renovate, self-hosted, on GitHub and the private GitLab alike, with one shared configuration.
  3. No bot: a task before each release that moves every lock.
  **Answered (2026-12-12):** Renovate or something like it, brought in over the coming weeks (a
  task of its own: T74, written 2026-12-16, with D37 for where it runs). Dependabot goes now from every repository of the `hardwario`
  organization, and an enforced security configuration keeps its alerts and security updates off
  (T65). Until then, a known vulnerability is caught here by CI's `cargo audit`, at the next push
  (the weekly canary does not run it).

- **D32. Does the FIBER take LoRaWAN gateways from the network without being asked?** (T59) The
  Gateway Bridge listens on UDP 1700 for Semtech UDP packet forwarders (a MikroTik, most other
  gateways). The protocol has no login: anyone on the network can send frames under any Gateway
  ID. ChirpStack takes frames only from gateways added to it (`allow_unknown_gateways = false`),
  and a device's frames are checked with its own keys, so a stranger can at most send noise, or
  pose as a gateway whose ID they know and draw its downlinks away. Choices:
  1. **(Recommended)** Always, with the `chirpstack` component: a gateway pointed at the FIBER's
     address works once its ID is added in ChirpStack, as ChirpStack's web interface on port 8080
     is open to the network already.
  2. Behind a setting, `lorawan.udp: false` to begin with, as `mqtt.lan`: one more step (edit
     `platform.yaml`, apply), and FIBER Setup would need a box for it.
  3. Behind a setting that is on to begin with: it can be closed, but it is one more setting for
     little.
  **Answered (2026-12-06):** always, with the `chirpstack` component (choice 1). Done in T59.

- **D31. Wi-Fi power saving on a FIBER?** Off: the `base` role turns it off (the maintainer,
  2026-12-06), without measuring first ("just change it"): on PoE or mains the power it saves
  hardly matters, whatever the cause of the outages. Seen on 2026-11-24: the bench FIBER on Wi-Fi
  out of reach from the computer for moments ("No route to host"; the first SSH after 10 quiet
  minutes failing, the next one 5 s later getting through) while its own log showed no
  disconnect; Raspberry Pi OS leaves power saving on, and the access point is on a radar
  channel (56), so the cause is not settled. Not chosen: leaving the default and saying so in the
  docs. Done in T55.

- **D30. What may happen to a node's messages while another node pairs?** Nothing: the north
  bridge keeps serving the other nodes during a pairing (the maintainer, 2026-11-23). Seen on the
  bench that day: 2 of 40 events of a clicking node lost while another node paired; the north
  bridge serves one handshake at a time, up to 5 s, and a TOWER node gives up on a frame after a
  few unacknowledged tries (TOWER's own gateway works the same way). Not chosen: accepting it and
  saying so. Done in T53; T27's step waits for it.

- **D29. What version is the first release?** 1.0.0 (the maintainer, 2026-11-22, when asked to
  make the first release: "tag as 1.0.0"), not the 0.1.0 the version had until then. The bench
  releases keep their `0.1.0-bench.N`. Made in T51.

- **D28. Which image does FIBER Setup write, now that there is a ready-made one?** (T32) FIBER
  Setup gets its image ready on the step before the settings, where the components are picked. The
  ready-made image (about 625 MB) has every component installed and off; the stock Raspberry Pi OS
  Lite (525 MB) has none. What is ticked to begin with is the agent and Node-RED. Choices:
  1. **(Recommended)** The image follows the picker: with any component ticked, the ready-made
     image of the release FIBER Setup names; with nothing ticked, the stock Raspberry Pi OS Lite,
     as now. The image step moves after the settings. The user still makes one choice, and a
     FIBER with nothing ticked stays a plain Raspberry Pi OS.
  2. Always the ready-made image: one download and no change to the steps, but with nothing ticked
     the FIBER has every component installed and off, where the README and FIBER Setup say it
     stays a plain Raspberry Pi OS.
  3. The user picks the image on its step, the ready-made one suggested; on the stock image the
     components download at the first start, as now. One more thing to understand, for little.
  Either way its address, sha256 and size wait for the first release (D24). T32 waits for it.
  **Answered (2026-11-21):** always the ready-made image (choice 2): one download, and FIBER
  Setup's steps stay as they are. With nothing ticked FIBER Setup still writes no script and no
  seed, so the FIBER starts with every component installed and none turned on; `fiber platform
  enable` turns one on later. The README, `docs/provisioning.md` and FIBER Setup's texts say so
  in place of "a plain Raspberry Pi OS" (T32).
- **D25. Which password does FIBER Setup let through, now that it opens services?** Found on the
  bench (2026-11-19, T36): ChirpStack refuses a password shorter than 8 characters, and FIBER
  Setup suggests `fiber` and checks only that the field is not empty. The same password opens
  Node-RED, its dashboard and MQTT on port 1884 from the network (D16), and AGENTS.md says no
  service may answer with a default password. Choices:
  1. **(Recommended)** When any component is ticked, FIBER Setup asks for at least 8 characters
     and suggests none: the password opens services on the network, so it should not be one
     everybody knows. With nothing ticked, as today.
  2. Only when ChirpStack is ticked, at least 8 characters; `fiber` stays the suggestion
     otherwise.
  3. As it is: the platform's role says what to do, and the person puts a longer password into
     `/etc/fiber/secrets/login.json`.
  The platform's side is done either way (the role's message). T12 waits for it.
  **Answered (2026-11-21):** FIBER Setup always asks for at least 8 characters, whatever is
  ticked, and the field is pre-filled with `hardwario` (9) in place of `fiber`. The same rule for
  the login: the password is the user's for SSH and `sudo` too. Note: everyone knows a pre-filled
  password, so a FIBER whose owner keeps it answers on the network with a password others know;
  FIBER Setup's hint says to choose one's own for a FIBER that others can reach (T12).
- **D1. How is TOWER reused?** Own it here (2026-11-17). The `tower` repository is not changed.
  This repository writes its own STM32WL55 radio firmware and its own radio interface on MQTT,
  and pins only TOWER's hardware-free crates. Tests keep the two radio stacks together (T27).
- **D2. How does the software get onto a FIBER?** As a checksummed release archive from GitHub
  Releases, unpacked under `/opt/fiber` (2026-11-17). No apt repository, no Debian packages of
  our own.
- **D3. The Bluetooth interface?** A new, smaller GATT profile; HARDWARIO Manager is changed to
  match (2026-11-17). Nothing of the earlier service `0xFB00` is kept.
- **D4. What does the radio do?** TOWER FSK first, STICKER LoRa later (2026-11-17). The north
  bridge firmware, its link and the MQTT topics are made for two personalities, one at a time.
- **D5. Ansible on the FIBER?** Yes (2026-11-17, with the plan), with one correction to the
  idea it came from: Ansible does not keep the state, it brings the system to a state that we
  keep, in `/etc/fiber/platform.yaml`, and it remembers nothing of what it installed.
  `ansible-core` from Debian, `ansible.builtin` modules only, one small role per component, run
  on the FIBER itself. Not chosen: cloud-init alone (it runs once), shell installers (what there
  was), Ansible run from the desktop app (it cannot run from Windows). If a role ever needs a
  module of its own, that component moves into the `fiber` program.
- **D6. How many programs?** One, `fiber`: the platform's commands, the agent and the command
  line (2026-11-17, with the plan). The archive always carries it; only the `agent` component
  starts the service.
- **D7. Which InfluxDB?** Version 2 (2026-11-17, with the plan). Set aside the same day by D13:
  no InfluxDB is installed for now.
- **D8. Where does the radio keep its nodes?** In the agent (2026-11-17, with the plan). The
  north bridge keeps only a transmit-counter watermark, so it may restart at any time, and
  TOWER's storage code, made for another kind of memory, is not needed.
- **D9. Which hardware?** FIBER-R2 revision 2.1 only (2026-11-17, with the plan). Revision 1.3
  has no microcontrollers; the board map is by revision, so it could be added.
- **D10. Anything kept from the earlier on-device software?** No (2026-11-17, with the plan).
  Not its MQTT topics, its serial protocols, its settings or its Bluetooth service. A FIBER moves
  over by being written again with FIBER Setup.
- **D11. Does FIBER Setup write the `config.txt` block too?** No: one writer, the `base` role
  (2026-11-18). During the first installation the GPIO lines sit at their power-on levels, and
  one restart follows it. Looked at again once the first installation has been watched on the
  bench.
- **D12. What happens to `hardwario/fiber-agent`?** It is left as it is, and archived once a
  FIBER Setup with the new installer is out (2026-11-18). An old FIBER Setup keeps installing
  what it was tested with (T33).
- **D13. InfluxDB, Grafana and sinqtt?** Left out for now (2026-11-17). The components are
  `base`, `agent`, `mosquitto`, `node-red` and `chirpstack`; nothing stores or charts history.
  What was learned, for the day they come back: InfluxDB 3 Core limits a query to 432 files
  (about 72 hours) and only its Enterprise edition compacts, so version 2 is the one that charts
  months; `sinqtt` writes through `/api/v2/write`, so it works with version 2 as it is; Grafana is
  347 MB to download and 1.33 GB installed, on a module with 8 GB of eMMC.
- **D14. Containers?** No (2026-11-17, with the plan). Every service is installed from its own
  package source, as a Raspberry Pi user would expect to find it. Containers are heavier, and
  they hide the system from someone who is learning embedded Linux.
- **D15. Whose rules does the repository follow?** TOWER's for the layout and the checks (the
  workspaces, `just check`, pinned actions, a pinned toolchain), FIBER Setup's for the writing,
  and this file in five sections (2026-11-17).
- **D16. How many passwords?** One (2026-11-17, with the plan). The user name and password
  typed into FIBER Setup also open Node-RED, ChirpStack and the MQTT listener for the network.
  They travel once, in the seed file on the boot partition, and are deleted from there. Each
  service gets them once; a password changed later stays changed.
- **D17. Who reads the thermometers?** The kernel's 1-Wire driver first (2026-11-17, with the
  plan): it worked on this board before, and the probes are then there for anyone, with or
  without the agent. A driver of our own is the fallback, behind the same trait (T19).
- **D18. Does FIBER Setup follow the newest release?** No, it names one (2026-11-17, with the
  plan): the installer's version and sha256 sit in its catalog, as the system image's do. What a
  new FIBER installs then changes only with a release of FIBER Setup.
- **D19. How is the agent reached?** Over MQTT, and only over MQTT (2026-11-17, with the plan).
  The command line is a client of the same topics, so anything it can do, a user's program can
  do. The agent needs the local broker; it has no broker of its own and no TLS.
- **D20. Does the Node-RED component bring the dashboard?** Yes (2026-11-18):
  `@flowfuse/node-red-dashboard`, pinned, and a page in the starter flow with the thermometers,
  so that the first minute with a FIBER shows something (T8).
- **D21. Who moves the Rust toolchain?** The TOWER pin, and not Dependabot (2026-11-18): the
  channel is taken off Dependabot's list, so that TOWER's crates always build here on the
  compiler TOWER uses, and its pull request #1 is closed.
- **D22. May the release and the canary workflows write?** Each through one job of its own
  (2026-11-18), as TOWER does it: the publishing job of `release.yml` gets `contents: write`,
  `id-token: write` and `attestations: write`, runs only on a tag that passed the gate, and
  uploads to a draft first; one job of `canary.yml` gets `issues: write`. `AGENTS.md` names the
  two as the only exceptions to "the workflows may only read" (T11).
- **D23. How does the menu restart the FIBER?** Through a path unit (2026-11-18):
  `fiber-restart.path` in the agent role watches a file that only the agent may write, and
  starts `fiber-restart.service`, which runs `systemctl reboot` as root. Nothing else is
  installed, and the agent keeps no right of its own (T21).
- **D24. When is the first release made, for FIBER Setup to pin?** After the bench (2026-11-18):
  no tag until T2 has run the platform on a FIBER from a release built by hand (`just release`,
  served to it). Until then FIBER Setup's work on T12 stays on this computer, as its catalog names
  an installer that is not published (T12). The maintainer said when on 2026-11-22: now (T51),
  as 1.0.0 (D29).
- **D26. How does a person at the FIBER get rid of a client's message, and do alarms belong in
  the agent?** Alarms stay in the flows; a press takes a client's message off the display and
  stops a pattern that sounds, and that press does nothing else; `display` then says
  `"message": null` (the maintainer, 2026-11-19, after the example's alarm could not be sent
  away on the bench). The other choices were: the message only stepping aside, a parameter that
  keeps a message whatever is pressed, and alarms in the agent. Built in T42. Its rule for a
  dimmed display (the first press only lights it, the message goes with the next) was changed by
  D27.
- **D27. What does a press do while the backlight is dimmed?** What any press does: it acts at
  once, and lights the backlight on the way; a client's message lights the backlight as it
  arrives; any press sends a message away, dimmed or not (this changes D26's rule for a dimmed
  display). The backlight dims to 20 %, not to a fifth of its brightness (16 % of 80 %). (The
  maintainer, 2026-11-19: the press that only lit the backlight felt like nothing happening, on a
  display that stays readable when dimmed.) The other choices were: a wake-only press made
  audible, and only *enter* waking without acting. Built in T44.
