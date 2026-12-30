# The front panel

The LCD (128 x 64 pixels, white backlight), the three buttons beside it (*up*, *enter*, *down*)
and the buzzer. The agent drives them. A program of your own sees the buttons and can put a
message on the display through MQTT ([`mqtt-api.md`](mqtt-api.md)).

**Status: a draft (T20, T21).** The pages are drawn and compared with stored pictures in the
tests. On a FIBER (2026-11-19) the pages show on the LCD, upright, the buttons move through them,
the backlight lights and dims after a minute, and the buzzer sounds. The panel is mounted upside
down, so the driver (`agent/src/agent/lcd.rs`) turns the picture by 180 degrees.

## The pages

Each page has a title bar, white on black: the page's icon and title, and on the right a dot
for each page, the one shown as a filled square.

1. **FIBER:** its name, its first IPv4 address with the size of its network (`10.0.0.108/24`;
   `+1` after it when there are more and it fits), and below a line the
   local time in big digits, with the zone's abbreviation and the day beside it (`CET`,
   `Thu 19 Nov`). The zone is the system's, `/etc/localtime`, which FIBER Setup sets and
   `sudo timedatectl set-timezone` changes; the page follows a change within a second. Without
   one, UTC.
2. **Components:** each component that is on, with a check when its last apply ended `ok`, a
   cross and `failed`, or a ring and how it ended (`skipped`); four at most, the last saying how
   many more there are.
3. **Power:** PoE or battery with its icon, the input voltage in big digits, and a battery
   gauge filled from 3.0 V (empty) to 4.2 V (full) with the voltage, or "No battery" when there
   is no cell (`battery` is `null`).
4. **Thermometers:** each probe's port in a black badge, the end of its id and its temperature;
   four at most. A single probe in big digits; with none, a word on how to plug one in.
5. **Radio** (T26): the radio's personality and channel, or that the north bridge does not
   answer; how many nodes the FIBER knows, of 16; the node heard last, with its strength and the
   time; and where pairing is (the menu).

The pictures are drawn with the HMI crate of the pinned TOWER revision (Spleen fonts in four
sizes) and icons of our own (`agent/src/agent/icons.rs`), and every one is kept as a stored
picture that the tests compare (`agent/src/agent/pictures/`).


## The buttons

- **Up** and **down** go to the page before and after, round the end, as the button goes down.
  Held, they keep going every 0.2 s after 0.8 s.
- **Enter** opens the menu, when it comes up again: a hold of *enter* is something else (in the
  menu it goes back).
- **Every press acts at once,** also when the backlight has dimmed: it lights the backlight on
  the way (D27). The backlight dims to 20 % a minute after the last press or the last client's
  message (or stays at its brightness, when that is lower), and the display stays readable.
- **A press sends a client's message away** and stops a pattern a client asked for (an alarm,
  say): any button, as it goes down. That press does nothing else (D26).
- **Each press clicks** the buzzer (25 ms) as the button goes down. A click alone never sounds
  over a pattern a client asked for.

In the menu, *up* and *down* move, *enter* chooses, and *Back* leaves.

**How fast it answers.** The LCD's controller takes 72 µs for each of its instructions, and a
full picture is 1152 of them: about 83 ms by its datasheet, 91 ms as the agent sends it (measured
on a FIBER, 2026-11-19). The agent therefore sends only the 16-pixel words that changed, row by
row, and turns the page as the button goes down, not when it comes up.

## The menu

From the top: *Pair a node*, *Set up from the phone*, *Forget the phone*, *About*, *Restart*, *Back*. The
menu goes from edge to edge, because *Set up from the phone* takes all 21 characters of a line, and its
scroll bar is one column of pixels on the right. HARDWARIO Manager names that item word for word, in
English: it is not renamed without the app.

- **About:** the versions: the `fiber` program, the south bridge's firmware, the pinned TOWER
  revision. Any button goes back.
- **Pair a node** (T26) opens a pairing window of 60 s, as `radio.pairing_open` does.
- **Restart** asks first ("No" is the first choice), then restarts the FIBER. The agent has no
  right to do that itself: it writes `/run/fiber-agent/restart`, and `fiber-restart.path` has
  the system restart (D23).
- **Set up from the phone** (T29) lets a phone with HARDWARIO Manager put the FIBER on Wi-Fi
  ([`ble.md`](ble.md)): it opens the window below.
- **Forget the phone** (T29) asks first ("No" is the first choice), then removes the bond of the phone
  that paired last (D34). The next time it needs the passkey again. What came of it shows until a press.

## Over the pages

- **An apply that runs** (`fiber platform apply`) shows its progress: the component, a bar, the
  step and the FIBER's address, until it ends. While the component downloads something, the step
  makes room for "downloading" and how many minutes it has taken so far: on a slow connection that
  can be long, and the FIBER does not hang.
- **The window for the phone** shows "Phone setup", the FIBER's name, the time left (`4:32`) and what to do:
  open HARDWARIO Manager. While a phone pairs, the six digits to type into it, big. Once it has
  paired, "Phone connected". The backlight stays lit. A click of *enter* closes the window; *up* and *down*
  do nothing, so that nobody ends it by lighting the display. When it cannot open (Bluetooth does not
  answer), the page says why until a press. It shows over everything else, an apply too: somebody stands
  in front of it with a phone.
- **A pairing window** (from the menu, MQTT or `fiber radio pair`) shows "Pairing", the seconds
  left in big digits, and a word to put the node into pairing mode. Any press closes the window,
  and does nothing else.
- **A node that paired** shows "Paired", its address, and the six-digit code in big digits, to
  compare with the code the node shows (`radio/pairing` has it too). It lights the backlight, and
  stays for 60 s or until a press, which does nothing else.
- **A client's message** (`display.message`, `fiber display message`) lights the backlight as it
  comes, and shows until it is cleared, its time is up, or somebody presses a button: that press
  sends it away and does nothing else (D26, D27). Alarms are the clients' to make (a Node-RED flow, say); the agent shows and sounds what it
  is asked to.
