<p align="center">
  <img src="docs/images/hardwario-fiber-logo-stacked.svg" alt="HARDWARIO FIBER" height="64">
</p>

<h1 align="center">FIBER Platform</h1>

<p align="center">
  Everything that runs on a HARDWARIO FIBER:<br>
  its setup, its agent and its firmware.
</p>

<p align="center">
  <a href="https://github.com/hardwario/fiber-platform/actions/workflows/ci.yml"><img src="https://github.com/hardwario/fiber-platform/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
  <a href="https://github.com/hardwario/fiber-platform/releases/latest"><img src="https://img.shields.io/github/v/release/hardwario/fiber-platform" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/hardwario/fiber-platform" alt="Licence: MIT"></a>
</p>

<p align="center">
  <a href="#where-it-stands">Where it stands</a> ·
  <a href="#what-you-get">What you get</a> ·
  <a href="#how-it-works">How it works</a> ·
  <a href="#releases">Releases</a> ·
  <a href="#building-from-source">Building from source</a> ·
  <a href="docs/README.md">Documentation</a>
</p>

## What it is

FIBER Platform is the software on the HARDWARIO **[FIBER](https://docs.hardwario.com/fiber/)**, an
industrial IoT gateway built on a Raspberry Pi Compute Module 4.
[FIBER Setup](https://github.com/hardwario/fiber-setup) writes it onto a FIBER: Raspberry Pi OS with
this platform already in it, and your settings. This repository is what then runs there:

- the **setup** that turns the plain system into a FIBER, one component at a time, and that you
  can apply again whenever you change your mind;
- **`fiber`**, one program: the agent that shows the board on MQTT, and the command line to ask
  it and tell it things;
- the **firmware** of the two microcontrollers on the board, written in Rust with Embassy.

The aim: tick a few boxes in FIBER Setup, start the FIBER, and build your application on a system
that is already wired together, and that you can read and change.

## Where it stands

**Released,** since 1.0.0 on 2026-11-22: the [latest release](#releases) is on GitHub, and each
FIBER Setup writes the release it was tested with. Seen on a FIBER on the bench
(2026-11-19 to 23):

- **FIBER Setup and the first start:** a FIBER written by FIBER Setup with the release's
  ready-made image, every component ticked, up about 4 minutes after `RESET`, without a download.
- **The setup:** every component installed by the installer and applied (basic system
  configuration, Mosquitto, Node-RED, ChirpStack without a concentrator card, the agent), and an
  update to the next release.
- **The agent:** it writes both microcontrollers' firmware by itself, also after a write cut short
  by a power cut; the status lights, the 1-Wire ports and three thermometers on MQTT and in a
  Node-RED flow; the LCD's pages, the buttons, the buzzer and the backlight.
- **The radio:** two TOWER nodes paired over the air, their clicks on MQTT at the first try, and a
  setting sent back to a node.

Not tried yet: ChirpStack with a concentrator card in the FIBER, a LoRaWAN gateway on the network
(one simulated on a computer reached ChirpStack on a FIBER through UDP port 1700), the radio for
24 hours (a 9-hour run lost no event). Wi-Fi from a phone over Bluetooth is written, and was not
tried with a phone.

[`TASKS.md`](TASKS.md) lists every task, what is in progress and what is done.

## What you get

In FIBER Setup you choose what the FIBER turns on at its first start:

| Component | What you get |
|---|---|
| Basic system configuration | The board's hardware working under plain Raspberry Pi OS: the real-time clock, both serial links, the 1-Wire ports, the display's bus |
| FIBER agent | The board on MQTT and on the command line: thermometers, status lights, buttons, the display, the buzzer, the radio |
| Mosquitto | An MQTT broker; from the network if you want, with a login, also over TLS |
| Node-RED | Flows wired to the broker, with one to start from, and a dashboard |
| ChirpStack | A LoRaWAN network server: point a gateway's packet forwarder at the FIBER, on UDP port 1700. With a concentrator card in the FIBER it is the gateway too |

FIBER Setup writes a Raspberry Pi OS with every component already in it, so the first start
needs no internet. With nothing chosen, nothing of it is turned on; `fiber platform enable` turns a
component on later.

### Good to know

- **Each component can be turned on or off later,** with one command on the FIBER. Your choice is
  one file you can read, `/etc/fiber/platform.yaml`.
- **The radio makes the FIBER a gateway** for [HARDWARIO TOWER](https://github.com/hardwario/tower)
  wireless nodes: pair a node, and what it measures arrives on MQTT.
- **Everything the command line can do, your own program can do:** the command line talks to the
  agent over the same MQTT topics.
- **The firmware looks after itself.** The agent carries the firmware of both microcontrollers
  and writes it to them when theirs differs.
- **Debian's updates are yours to install,** as on any Raspberry Pi: `sudo apt update && sudo apt
  full-upgrade`, then a restart. More in [`docs/provisioning.md`](docs/provisioning.md), "The system's own
  updates".
- **Plain Raspberry Pi OS stays plain.** Services come from their own package sources, with their
  settings where you expect them. No containers.

## How it works

1. **FIBER Setup** writes the release's ready-made image onto the FIBER: Raspberry Pi OS Lite
   with the release unpacked under `/opt/fiber` and every component installed, none turned on.
   Your settings and your choice of components go onto its boot partition.
2. **On the first start** the release's installer takes your choice and turns those components
   on, without the network. `fiber platform update` later puts a newer release beside it, so
   going back is one step (`fiber platform rollback`).
3. **`fiber platform apply`** brings the system to what `/etc/fiber/platform.yaml` says. It runs
   Ansible on the FIBER itself, one small role per component, and can be run again at any time.
4. **The agent** is the one program that owns the board. It reads the thermometers, drives the
   display, the buttons, the buzzer and the status lights, and shows all of it on MQTT under
   `fiber/...`.
5. **The two microcontrollers** each sit on a serial link of the Compute Module, which can also
   write their firmware. The south bridge switches the status lights and the power of the 1-Wire
   ports; the north bridge is the radio.

The board, pin by pin, is in [`docs/hardware.md`](docs/hardware.md); how the pieces fit together
is in [`docs/architecture.md`](docs/architecture.md).

## Releases

Each [release](https://github.com/hardwario/fiber-platform/releases) holds four files:

| File | What it is |
|---|---|
| `fiber-platform-<version>-image-arm64.img.xz` | The ready-made image that FIBER Setup writes: Raspberry Pi OS Lite (64-bit) with the release and every component in it, none turned on |
| `fiber-platform-<version>-linux-arm64.tar.gz` | The release itself: the `fiber` program and the components with their Ansible roles |
| `install.sh` | The installer, with the archive's sha256 written in. It also turns a plain Raspberry Pi OS into a FIBER |
| `SHA256SUMS` | The sha256 of the other three |

GitHub Actions builds them from a version tag, and each carries an attestation:
`gh attestation verify <file> --repo hardwario/fiber-platform`. A published release is never
changed. How a release is made: [`docs/release.md`](docs/release.md).

## Building from source

Requirements: [rustup](https://rustup.rs) (the Rust version this repository pins installs
itself), [`just`](https://just.systems) 1.59 or newer, and `python3`.

```sh
git clone https://github.com/hardwario/fiber-platform.git
cd fiber-platform

just test                              # the tests
cargo run -p fiber-agent -- version    # the fiber program
just build-fiber                       # the fiber program for the FIBER: static, arm64 Linux
just release                           # a release in dist/: the archive and the installer
just check                             # everything CI checks
```

`just check` also needs `cargo-audit` (`cargo install --locked cargo-audit`), `flip-link`
(`cargo install --locked flip-link`), `shellcheck`, `dtc` and the internet. It touches no
hardware. `just check-container`, `just check-install`, `just check-converge` and
`just lint-ansible` run the program, the installer, an apply and the linters in containers; they
need Docker on an arm64 machine, such as a Mac with Apple silicon.

## Project layout

| Path | Contents |
|---|---|
| [`agent`](agent) | `fiber`: the platform's commands, the agent and the command line |
| [`crates`](crates) | What the agent and the firmware share (`crates/X` is the package `fiber-X`) |
| [`firmware`](firmware) | The firmware of the south bridge (STM32C031) and of the north bridge (STM32WL55, the radio) |
| [`provision`](provision) | The components (`components.yaml`), the installer, the Ansible roles (one per component), the release build and the ready-made image |
| [`hil`](hil) | Scripts that are run by hand on a FIBER on the bench, and the radio spike's firmware |
| [`docs`](docs/README.md) | All documentation |

## Documentation

| Page | What it holds |
|---|---|
| [The hardware map](docs/hardware.md) | The board as the software sees it: the chips, the pins, how the microcontrollers are written |
| [Architecture](docs/architecture.md) | The pieces and how they fit: the agent, both firmwares, the radio |
| [Provisioning](docs/provisioning.md) | The components, the file that holds your choice, the release archive, the package sources |
| [Bench checks](docs/bench-checks.md) | What has to be seen on a real FIBER first, and what was seen |
| [The command line](docs/cli.md) | The `fiber` commands and their exit statuses |
| [The MQTT API](docs/mqtt-api.md) | The agent's topics and requests, for your own program |
| [Examples](docs/examples.md) | Clients of the MQTT API to copy: the command line, Python, Rust, Node-RED flows |
| [Releases](docs/release.md) | How a release is made, and the weekly canary |

## Contributing

Issues and pull requests are welcome. Before a pull request, run `just check`. A few things to
keep:

- [`AGENTS.md`](AGENTS.md) has the rules of the repository, for people and for coding agents;
- [`TASKS.md`](TASKS.md) is the plan: a change belongs to a task there;
- an interface (MQTT topics, the command line, the messages to the firmware) is written in
  `docs` before its code;
- no long dashes, in code, comments, documentation or commit messages.

## Licence

MIT, © 2026 HARDWARIO a.s. See [LICENSE](LICENSE).

The MIT licence covers the source code. The HARDWARIO and FIBER names and the HARDWARIO FIBER logo
are HARDWARIO a.s.'s and are not licensed for use in derived products.

The radio builds on parts of [HARDWARIO TOWER](https://github.com/hardwario/tower) (MIT). The
services a FIBER installs (Mosquitto, Node-RED, ChirpStack) are downloaded from their own sources,
under their own licences, and are not part of this repository.
