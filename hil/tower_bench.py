#!/usr/bin/env python3
"""Bench: the radio between a FIBER and TOWER nodes (T27, docs/firmware/radio-compat.md, "The
bench run"). Run it on the computer the Core Modules are plugged into.

    python3 tower_bench.py clicks FIBER DEVICE... [--count N] [--every S]
    python3 tower_bench.py set FIBER DEVICE
    python3 tower_bench.py restarts FIBER DEVICE [--count N]
    python3 tower_bench.py soak FIBER DEVICE... --hours H [--every S]
    python3 tower_bench.py pairing FIBER CLICKER PAIRER [--count N] [--every S] [--wait S]
    python3 tower_bench.py --self-test

FIBER is what `ssh` takes to reach the FIBER (`fiber@fiber.local`); the script runs
`mosquitto_sub`, `mosquitto_pub` and `fiber` there and needs no password. Each DEVICE is a Core
Module's serial port, running TOWER's `radio_button` at the pinned revision and paired with the
FIBER; TOWER's command line (`tower`, built from the same revision) presses its button through
its console (`button simulate 100`) and reads its address (`node status`).

- `clicks`: the nodes in turn, one click every S seconds (5), N clicks in all (20): each click on
  `fiber/radio/nodes/{addr}/event/button`, the counts without a gap, and the share at the first
  try. A second try comes 200 ms or more after the first (the node's wait for the
  acknowledgement), so a click whose event comes more than 0.15 s later than the usual delay
  was a second try or later; one that never comes counts as not at the first try either.
- `set`: `led` set to `false` and back to `true` over MQTT; each must be reported on
  `state/led` after the node's next click.
- `restarts`: the node restarted (`system reboot`), then a click: each must arrive at once.
- `soak`: `clicks` for H hours (the 24-hour run), with a line every 10 minutes
  (`--report-every`) and the north bridge's state (`fiber firmware`) at each.
- `pairing`: `clicks` of CLICKER (30, one every 2 s) while PAIRER is removed from the FIBER and
  paired again (T53, D30): the window opens after a few clicks, the node asks to join S seconds
  later (10), so clicks fall in the open window and in the handshake. Every click must arrive,
  those in the window before the handshake at the first try, and PAIRER must be paired at the
  end; each click near the window is listed with its delay. The window's times come from
  `radio/pairing`. When the pairing fails, PAIRER stays removed: pair it again by hand.

It ends with 0 when everything passed, 1 when something did not. Nothing here writes a chip.
Status: run on a FIBER (2026-11-20: clicks, set, restarts, a short soak); `pairing` not run yet. The first 18-hour soak
(2026-11-23) read the events through one long SSH session, which was reset after 25 minutes, and
its count stopped there; the events are now kept in a file on the FIBER and fetched as it grows.
"""

import argparse
import json
import os
import re
import subprocess
import sys
import threading
import time

PRESS = "button simulate 100"
# How much later than the usual delay an event may come and still be a first try: a second try
# comes after the node's 200 ms wait for the acknowledgement and a backoff of up to 100 ms.
SECOND_TRY = 0.15
# How long an event may take at all before its click counts as lost.
LOST_AFTER = 5.0
# How much sooner than its click's time an event may come and still be that click's: a click is
# timed by the node's answer to `tower exec`, and the event can be on the FIBER a few hundredths
# of a second before that answer is here (seen 2026-12-16, T76: about half the events, on a
# FIBER whose clock agreed with this computer's within the SSH trip). Far below the time between
# two clicks of one node.
EARLY = 0.5
FIRST_TRY_NEEDED = 0.99
# How long `pairing` keeps the window open at most; it closes as soon as the node has joined.
PAIR_SECONDS = 60
# How long before the window's end a click is in the handshake: from the request to join to the
# confirmation takes about 1.5 s with a Core Module (its shared secret, 1.2 s), and the end comes
# on `radio/pairing` a moment later. A click in it may come at its second try: the north bridge
# answers nothing while the nonce or the confirmation is due (docs/firmware/radio.md, "Pairing a
# node").
HANDSHAKE = 2.0


def tower(device, command, timeout=20):
    """One shell command on a node's console; its reply, or None when `tower` hung or failed (a
    soak goes on: the click is then not counted as sent)."""
    try:
        out = subprocess.run(
            ["tower", "-d", device, "exec", command],
            capture_output=True, text=True, timeout=timeout, check=False,
        )
    except subprocess.TimeoutExpired:
        return None
    return out.stdout.strip() if out.returncode == 0 else None


# SSH that notices a dead link within half a minute, instead of hanging on it.
SSH = ["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", "-o", "ServerAliveInterval=10",
       "-o", "ServerAliveCountMax=3"]


def ssh_run(fiber, command, timeout=60, tries=3):
    """One command on the FIBER; its output, or None when every try failed. A long run goes on
    through a network blip: the next call simply tries again."""
    for attempt in range(tries):
        try:
            out = subprocess.run(SSH + [fiber, command], capture_output=True, text=True,
                                 timeout=timeout, check=False)
            if out.returncode == 0:
                return out.stdout
        except subprocess.TimeoutExpired:
            pass
        if attempt + 1 < tries:
            time.sleep(5)
    return None


def node_address(device):
    """The node's address, from `node status` (`addr 0xdf438142, kind button ...`)."""
    m = re.search(r"addr (0x[0-9a-f]{8})", tower(device, "node status") or "")
    if not m or m.group(1) == "0x00000000":
        raise SystemExit(f"{device}: not a paired TOWER node")
    return m.group(1)


def clock_offset(fiber):
    """The FIBER's clock less this computer's, in seconds: from the reply with the shortest
    round trip of five, its time taken as the middle of the trip."""
    best = None
    for _ in range(5):
        before = time.time()
        out = ssh_run(fiber, "date +%s.%N")
        after = time.time()
        if out is None:
            continue
        trip = after - before
        offset = float(out.strip()) - (before + after) / 2
        if best is None or trip < best[0]:
            best = (trip, offset)
    if best is None:
        raise SystemExit(f"{fiber}: no answer over SSH")
    return best[1]


def take(rest, chunk):
    """The watched messages in `rest` (an unfinished line from before) and `chunk` (what the
    file grew by): (time, topic, payload) for each whole line, and the unfinished rest."""
    *whole, rest = (rest + chunk).split("\n")
    lines = []
    for line in whole:
        parts = line.split(" ", 2)
        if len(parts) == 3:
            try:
                lines.append((float(parts[0]), parts[1], parts[2]))
            except ValueError:
                pass
    return lines, rest


class Watch:
    """`mosquitto_sub` on the FIBER itself, every message of the node topics with the time the
    FIBER took it, into a file there; this computer fetches what the file grew by over SSH. A
    network blip then loses nothing: the next fetch takes up what came meanwhile. (The first
    18-hour soak, 2026-11-23, read one long SSH session; it was reset after 25 minutes and the
    count stopped there.) `now()` is the time on the FIBER's clock, for the clicks."""

    def __init__(self, fiber, topics, keep=None):
        self.fiber = fiber
        self.offset = clock_offset(fiber)
        self.path = f"/tmp/tower-bench-{os.getpid()}-{int(time.time())}.log"
        subs = " ".join(f"-t '{t}'" for t in topics)
        pid = ssh_run(fiber, f"nohup mosquitto_sub -h localhost -F '%U %t %p' {subs} "
                             f"> {self.path} 2> /dev/null < /dev/null & echo $!")
        if pid is None or not pid.strip().isdigit():
            raise SystemExit(f"{fiber}: could not start mosquitto_sub")
        self.pid = pid.strip()
        self.keep = keep
        self.lines = []
        self.size = 0
        self.rest = ""
        self.failed = 0
        time.sleep(2)  # the subscription in place before the first click

    def fetch(self, tries=1):
        """What the file grew by; False when the FIBER did not answer (it drops off its Wi-Fi for
        moments: "No route to host", 2026-11-24)."""
        out = ssh_run(self.fiber, f"tail -c +{self.size + 1} {self.path}", tries=tries)
        if out is None:
            self.failed += 1
            return False
        self.size += len(out.encode())
        lines, self.rest = take(self.rest, out)
        self.lines += lines
        if self.keep and lines:
            with open(self.keep, "a", encoding="utf-8") as f:
                for t, topic, payload in lines:
                    f.write(f"{t:.6f} {topic} {payload}\n")
        return True

    def now(self):
        return time.time() + self.offset

    def since(self, index, sure=False):
        """The messages from `index` on. `sure`: for a result, keep trying (up to 10 minutes)
        until the FIBER answers, so that the count is complete."""
        self.fetch(tries=40 if sure else 1)
        return self.lines[index:], len(self.lines)

    def stop(self):
        # The file is removed only when the last fetch got it all; else it stays on the FIBER.
        if self.fetch(tries=40):
            ssh_run(self.fiber, f"kill {self.pid}; rm -f {self.path}", tries=2)
        else:
            print(f"the events stay on the FIBER in {self.path}: the last fetch failed", flush=True)


def events_in(lines):
    """The button events among the watched messages: (time, addr, count, counter)."""
    out = []
    for t, topic, payload in lines:
        parts = topic.split("/")
        if len(parts) == 6 and parts[4] == "event" and parts[5] == "button":
            try:
                e = json.loads(payload)
            except ValueError:
                continue
            if e.get("value") == "click":
                out.append((t, parts[3], e.get("count"), e.get("counter")))
    return out


def sent_order(evs):
    """The events `evs` ((time, count, counter)) in the order the node sent them: by the frame
    counter, which only grows (a restart moves it on by a block), as one kept through a handshake
    comes after later ones (2026-12-18); by time when a counter is missing."""
    if all(isinstance(k, int) for _, _, k in evs):
        return sorted(evs, key=lambda e: e[2])
    return sorted(evs, key=lambda e: e[0])


def answers(mine, evs):
    """Each event's click and delay: (click, delay) for the events `evs` ((time, count, counter))
    of one node whose clicks were at `mine` (sorted). By time alone an event is the last click's
    before it; but one kept through a handshake comes more than a second late (2026-12-18), and
    with a click a second it is then taken for the next click's, and every click after it shifts.
    The node's count goes up by one a click, so the count decides: the offset between the count
    and the click's place is the one most events agree on by time. Where the count drops in the
    order sent (the node restarted) each part is placed by itself; an event the count cannot
    place goes by time."""
    def by_time(t):
        before = [i for i, p in enumerate(mine) if p <= t + EARLY]
        return before[-1] if before else None

    parts, last = [], None
    for t, c, _ in sent_order(evs):
        if not isinstance(c, int) or last is None or c <= last:
            parts.append([])
        parts[-1].append((t, c))
        last = c if isinstance(c, int) else None
    out = []
    for part in parts:
        offsets = [c - i for t, c in part if isinstance(c, int) and (i := by_time(t)) is not None]
        base = max(set(offsets), key=offsets.count) if offsets else None
        for t, c in part:
            i = c - base if base is not None and isinstance(c, int) else None
            if i is None or not 0 <= i < len(mine) or mine[i] > t + EARLY:
                i = by_time(t)
            if i is not None:
                out.append((mine[i], t - mine[i]))
    return out


def analyse(presses, events):
    """For each node: its clicks, its events, the gaps in its counts, the delays, and how many
    came at the first try. `presses` are (time, addr), `events` (time, addr, count, counter)."""
    result = {}
    for addr in sorted({a for _, a in presses}):
        mine = sorted(t for t, a in presses if a == addr)
        evs = [(t, c, k) for t, a, c, k in events if a == addr]
        delays = [d for _, d in answers(mine, evs)]
        # The shortest delay is a first try's: nothing comes sooner than the radio allows.
        usual = min(delays) if delays else 0.0
        late = [d for d in delays if d > usual + SECOND_TRY]
        counts = [c for _, c, _ in sent_order(evs) if isinstance(c, int)]
        # A count that jumps ahead lost events; one that drops means the node restarted.
        gaps = [(a, b) for a, b in zip(counts, counts[1:]) if b > a + 1]
        first = max(0, len(evs) - len(late))
        result[addr] = {
            "clicks": len(mine),
            "events": len(evs),
            "gaps": gaps,
            "usual": usual,
            "late": late,
            "first_try": first,
            "share": first / len(mine) if mine else 0.0,
        }
    return result


def report(result):
    ok = True
    for addr, r in result.items():
        print(
            f"{addr}: {r['clicks']} clicks, {r['events']} events, {r['first_try']} at the first try "
            f"({100 * r['share']:.1f} %), usually {r['usual']:.2f} s after the click"
            + (f", later: {', '.join(f'{d:.2f} s' for d in r['late'])}" if r["late"] else "")
            + (f", gaps in the count: {r['gaps']}" if r["gaps"] else "")
        )
        if r["events"] < r["clicks"] or r["gaps"] or r["share"] < FIRST_TRY_NEEDED:
            ok = False
    return ok


def run_clicks(fiber, devices, count, every, watch=None, log_every=None, until=None, keep=None,
               presses=None):
    nodes = [(d, node_address(d)) for d in devices]
    own = watch is None
    watch = watch or Watch(fiber, ["fiber/radio/nodes/+/event/#"], keep=keep)
    if log_every:
        print(f"events kept on the FIBER in {watch.path}" + (f" and here in {keep}" if keep else ""),
              flush=True)
    presses = [] if presses is None else presses
    unsent = 0
    last_log = time.time()
    try:
        i = 0
        while (until is None and i < count) or (until is not None and time.time() < until):
            device, addr = nodes[i % len(nodes)]
            i += 1
            # The click's time is when the node answers the command: the time `tower` takes to
            # start and open the port before it varies by a few tenths of a second.
            if tower(device, PRESS) is None:
                unsent += 1
            else:
                presses.append((watch.now(), addr))
            time.sleep(every)
            if log_every and time.time() - last_log >= log_every:
                last_log = time.time()
                lines, _ = watch.since(0)
                r = analyse(presses, events_in(lines))
                north = (ssh_run(fiber, "fiber firmware status | grep North") or "North ?").strip()
                print(time.strftime("%H:%M:%S"), north, "|",
                      "; ".join(f"{a} {v['first_try']}/{v['clicks']}" for a, v in r.items()),
                      f"| fetches failed {watch.failed}, clicks not sent {unsent}", flush=True)
        time.sleep(LOST_AFTER)
        lines, _ = watch.since(0, sure=True)
    finally:
        if own:
            watch.stop()
    if unsent:
        print(f"{unsent} clicks not sent (`tower` hung or failed): not counted")
    return report(analyse(presses, events_in(lines)))


def window_in(lines):
    """The pairing window among the watched messages, from `radio/pairing`: (opened, ended,
    joined), each None when it did not come. The topic is retained, so the `idle` of the window
    before comes first; a window opens with its first `open` and ends with the `idle` after it."""
    opened = ended = joined = None
    for t, topic, payload in lines:
        if topic != "fiber/radio/pairing":
            continue
        try:
            state = json.loads(payload)
        except ValueError:
            continue
        if state.get("state") == "open" and opened is None:
            opened = t
        elif state.get("state") == "idle" and opened is not None and ended is None:
            ended, joined = t, state.get("joined")
    return opened, ended, joined


def run_pairing(fiber, clicker, pairer, count, every, wait):
    addr = node_address(pairer)
    if ssh_run(fiber, f"fiber radio remove {addr}") is None:
        raise SystemExit(f"{fiber}: could not remove {addr} before pairing it again")
    watch = Watch(fiber, ["fiber/radio/nodes/+/event/#", "fiber/radio/pairing"])
    presses = []
    said = []

    def pair():
        time.sleep(3 * every)  # a few clicks before the window opens
        window = subprocess.Popen(SSH + [fiber, f"fiber radio pair --seconds {PAIR_SECONDS}"],
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        time.sleep(wait)
        tower(pairer, "node pair")
        try:
            out, _ = window.communicate(timeout=PAIR_SECONDS + 60)
        except subprocess.TimeoutExpired:
            window.kill()
            out, _ = window.communicate()
        said.append(out.strip())

    side = threading.Thread(target=pair)
    side.start()
    try:
        run_clicks(fiber, [clicker], count, every, watch=watch, presses=presses)
        side.join()
        lines, _ = watch.since(0, sure=True)
    finally:
        watch.stop()
    opened, ended, joined = window_in(lines)
    print("fiber radio pair:", " / ".join(said[0].splitlines()) if said else "no answer")
    if opened is None or ended is None:
        print("the window's start or end did not come on radio/pairing")
        return False
    events = events_in(lines)
    ok, rows = judge_window(presses, events, opened, ended, every)
    print(f"the window: {ended - opened:.1f} s; joined: {joined or 'nobody'}; the clicks near it, "
          f"from the window's end:")
    for row in rows:
        print("  " + row)
    if joined != addr:
        print(f"{addr} is not paired with the FIBER now: pair it again by hand")
        return False
    return ok


def judge_window(presses, events, opened, ended, every):
    """Whether the clicking node lost nothing in a pairing window and its clicks in the window
    before the handshake came at the first try; and a line for each click near the window."""
    (addr,) = {a for _, a in presses}
    r = analyse(presses, events)[addr]
    mine = sorted(t for t, _ in presses)
    got = {}
    for p, d in answers(mine, [(t, c, k) for t, a, c, k in events if a == addr]):
        got.setdefault(p, d)
    ok = r["events"] == r["clicks"] and not r["gaps"]
    rows = []
    for p in mine:
        if not opened - 2 * every <= p <= ended + 2 * every:
            continue
        d = got.get(p)
        where = ("before the window" if p < opened else "after the window" if p > ended
                 else "in the handshake" if p >= ended - HANDSHAKE else "in the window")
        late = d is None or d > r["usual"] + SECOND_TRY
        if late and where == "in the window":
            ok = False
        # A click kept through the handshake is passed on when it ends (seen within 0.1 s).
        kept = late and where == "in the handshake" and d is not None and abs(p + d - ended) <= 0.2
        said = ("never came" if d is None else f"{d:.2f} s" + (" (kept to the handshake's end)" if kept
                                                                else " (a later try)" if late else ""))
        rows.append(f"{p - ended:+6.1f} s  {where}: {said}")
    return ok, rows


def wait_for(watch, start, topic, value, seconds):
    end = time.time() + seconds
    while time.time() < end:
        lines, _ = watch.since(start)
        for _, t, payload in lines:
            if t == topic:
                try:
                    if json.loads(payload).get("value") == value:
                        return True
                except ValueError:
                    pass
        time.sleep(0.2)
    return False


def run_set(fiber, device):
    addr = node_address(device)
    base = f"fiber/radio/nodes/{addr}"
    watch = Watch(fiber, [f"{base}/state/led"])
    ok = True
    try:
        for value in (False, True):
            _, start = watch.since(0)
            if ssh_run(fiber, f"mosquitto_pub -h localhost -q 1 -t '{base}/set/led' "
                              f"-m '{json.dumps(value)}'") is None:
                raise SystemExit(f"{fiber}: could not publish {base}/set/led")
            time.sleep(1)
            tower(device, PRESS)
            got = wait_for(watch, start, f"{base}/state/led", value, 10)
            print(f"{addr}: led {json.dumps(value)} {'reported' if got else 'NOT reported'} after its next click")
            ok = ok and got
    finally:
        watch.stop()
    return ok


def run_restarts(fiber, device, count):
    addr = node_address(device)
    watch = Watch(fiber, [f"fiber/radio/nodes/{addr}/event/#"])
    presses = []
    try:
        for _ in range(count):
            tower(device, "system reboot")
            time.sleep(8)
            tower(device, PRESS)
            presses.append((watch.now(), addr))
            time.sleep(4)
        time.sleep(LOST_AFTER)
        lines, _ = watch.since(0, sure=True)
    finally:
        watch.stop()
    print("a click right after each restart of the node:")
    return report(analyse(presses, events_in(lines)))


def self_test():
    # Three clicks of one node: the second a second try (0.30 s later than usual), the third lost.
    presses = [(100.0, "0xa"), (110.0, "0xa"), (120.0, "0xa"), (101.0, "0xb"), (111.0, "0xb")]
    events = [
        (100.33, "0xa", 5, 50), (110.63, "0xa", 6, 51),
        (101.34, "0xb", 1, 10), (111.33, "0xb", 2, 11),
    ]
    r = analyse(presses, events)
    a, b = r["0xa"], r["0xb"]
    assert (a["clicks"], a["events"], a["first_try"]) == (3, 2, 1), a
    assert abs(a["late"][0] - 0.63) < 1e-9 and a["gaps"] == [], a
    assert (b["clicks"], b["events"], b["first_try"], b["gaps"]) == (2, 2, 2, []), b
    assert not report({"0xa": a}) and report({"0xb": b})
    # Events a few hundredths of a second before their clicks' times: still first tries, not
    # second tries of the clicks before them (T76).
    r = analyse([(0.0, "0xe"), (6.17, "0xe"), (12.34, "0xe")],
                [(-0.03, "0xe", 1, 1), (6.19, "0xe", 2, 2), (12.31, "0xe", 3, 3)])
    assert (r["0xe"]["first_try"], r["0xe"]["late"]) == (3, []), r["0xe"]
    # A click a second, one event kept 1.25 s through a handshake: by its count it is still its
    # own click's, a later try, and the clicks after it stay first tries (2026-12-18).
    clicks = [i * 1.1 for i in range(6)]
    times = [t + 0.06 for t in clicks]
    times[2] = clicks[2] + 1.25
    r = analyse([(t, "0xf") for t in clicks], [(t, "0xf", 40 + n, n) for n, t in enumerate(times)])
    assert (r["0xf"]["first_try"], r["0xf"]["late"], r["0xf"]["gaps"]) == (5, [1.25], []), r["0xf"]
    held = (times[2], 42, 2)
    assert (clicks[2], times[2] - clicks[2]) in answers(clicks, [(t, 40 + n, n) for n, t in enumerate(times)])
    # Without the count, by time: the kept one is taken for the next click's.
    got = answers(clicks, [(t, None, n) for n, t in enumerate(times)])
    assert abs(dict((t, d) for t, d in got if d > 0.1)[clicks[3]] - (held[0] - clicks[3])) < 1e-9, got
    # A gap in the count: an event lost on its way, though every click got an event.
    r = analyse([(0.0, "0xc"), (5.0, "0xc")], [(0.33, "0xc", 7, 1), (5.33, "0xc", 9, 2)])
    assert r["0xc"]["gaps"] == [(7, 9)] and not report(r)
    # A node restarted between two clicks: its count starts again, which is not a gap.
    r = analyse([(0.0, "0xd"), (20.0, "0xd")], [(0.08, "0xd", 4, 1), (20.08, "0xd", 1, 1025)])
    assert r["0xd"]["gaps"] == [] and report(r)
    lines = [
        (1.0, "fiber/radio/nodes/0xc/event/button", '{"value":"click","count":3,"counter":9}'),
        (1.1, "fiber/radio/nodes/0xc/event/button", '{"value":"hold","count":1,"counter":10}'),
        (1.2, "fiber/radio/nodes/0xc", '{"name":"button:0"}'),
        (1.3, "fiber/radio/nodes/0xc/event/button", "not json"),
    ]
    assert events_in(lines) == [(1.0, "0xc", 3, 9)]
    # The file fetched in pieces: a line cut between two fetches is taken whole by the second.
    got, rest = take("", '1.5 fiber/radio/nodes/0xc/event/button {"value":"click","count":4,"coun')
    assert got == [] and rest.startswith("1.5 ")
    got, rest = take(rest, 'ter":11}\n1.6 fiber/radio/nodes/0xc/x 1\nbad line\n')
    assert [t for t, _, _ in got] == [1.5, 1.6] and rest == ""
    assert events_in(got) == [(1.5, "0xc", 4, 11)]
    # The window: the retained `idle` of the one before, then `open` twice, then the join.
    lines = [
        (9.0, "fiber/radio/pairing", '{"state":"idle","joined":"0xa","sas":"000001"}'),
        (9.5, "fiber/radio/nodes/0xc/event/button", '{"value":"click","count":5,"counter":12}'),
        (10.0, "fiber/radio/pairing", '{"state":"open","remaining":60}'),
        (12.0, "fiber/radio/pairing", '{"state":"open","remaining":58}'),
        (21.4, "fiber/radio/pairing", '{"state":"idle","joined":"0xb","sas":"004321"}'),
    ]
    assert window_in(lines) == (10.0, 21.4, "0xb")
    assert window_in(lines[:3]) == (10.0, None, None)
    assert window_in(lines[:1]) == (None, None, None)
    # A pairing window from 10 s to 22.9 s (then 21.4 s): a second try in the handshake is
    # allowed, as is one kept to its end; one in the window before it is not, and a click lost
    # anywhere fails.
    presses = [(t, "0xc") for t in (6.0, 9.0, 12.0, 15.0, 18.0, 21.0, 24.0)]
    events = [(t + 0.06, "0xc", n, n) for n, t in enumerate((6.0, 9.0, 12.0, 15.0, 18.0), 1)]
    ok, rows = judge_window(presses, events + [(21.35, "0xc", 6, 6), (24.06, "0xc", 7, 7)], 10.0, 22.9, 2.0)
    assert ok and len(rows) == 7 and "in the handshake: 0.35 s (a later try)" in rows[5], rows
    ok, rows = judge_window(presses, events + [(21.42, "0xc", 6, 6), (24.06, "0xc", 7, 7)], 10.0, 21.4, 2.0)
    assert ok and "in the handshake: 0.42 s (kept to the handshake's end)" in rows[5], rows
    ok, rows = judge_window(presses, events[:3] + [(15.35, "0xc", 4, 4)] + events[4:]
                            + [(21.06, "0xc", 6, 6), (24.06, "0xc", 7, 7)], 10.0, 21.4, 2.0)
    assert not ok and "in the window: 0.35 s (a later try)" in rows[3], rows
    ok, rows = judge_window(presses, events + [(24.06, "0xc", 7, 7)], 10.0, 21.4, 2.0)
    assert not ok and rows[5].endswith("in the handshake: never came"), rows
    print("self-test passed")


def main():
    if "--self-test" in sys.argv:
        self_test()
        return
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    sub = parser.add_subparsers(dest="what", required=True)
    for name in ("clicks", "soak"):
        p = sub.add_parser(name)
        p.add_argument("fiber")
        p.add_argument("devices", nargs="+")
        p.add_argument("--every", type=float, default=5.0)
        if name == "clicks":
            p.add_argument("--count", type=int, default=20)
        else:
            p.add_argument("--hours", type=float, required=True)
            p.add_argument("--report-every", type=float, default=10.0, help="minutes between progress lines")
            p.add_argument("--events", help="a file here to keep every event in, as it is fetched")
    p = sub.add_parser("set")
    p.add_argument("fiber")
    p.add_argument("device")
    p = sub.add_parser("pairing")
    p.add_argument("fiber")
    p.add_argument("clicker")
    p.add_argument("pairer")
    p.add_argument("--count", type=int, default=30)
    p.add_argument("--every", type=float, default=2.0)
    p.add_argument("--wait", type=float, default=10.0, help="seconds of open window before the node asks to join")
    p = sub.add_parser("restarts")
    p.add_argument("fiber")
    p.add_argument("device")
    p.add_argument("--count", type=int, default=3)
    args = parser.parse_args()
    if args.what == "clicks":
        ok = run_clicks(args.fiber, args.devices, args.count, args.every)
    elif args.what == "soak":
        ok = run_clicks(args.fiber, args.devices, 0, args.every, log_every=args.report_every * 60,
                        until=time.time() + args.hours * 3600, keep=args.events)
    elif args.what == "set":
        ok = run_set(args.fiber, args.device)
    elif args.what == "pairing":
        ok = run_pairing(args.fiber, args.clicker, args.pairer, args.count, args.every, args.wait)
    else:
        ok = run_restarts(args.fiber, args.device, args.count)
    print("passed" if ok else "FAILED")
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
