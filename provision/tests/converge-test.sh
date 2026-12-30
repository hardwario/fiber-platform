#!/bin/bash
# The converge test (`just check-converge`), in a container with systemd running. The release to
# install is in /dist (`just release`). Runs as root.
#
#   1. install and apply, through the installer, with a seed: Mosquitto comes up
#   2. apply again: nothing changes
#   3. apply with the network taken away: it passes, as nothing needs installing
#   4. a role made to fail: the others end ok, the apply ends "partly", the service tries again
#      and then ends ok; the installer ends with 20 for it
#   5. a restart needed: the installer ends with 10 (with FIBER_NO_REBOOT=1)
#   6. the base role on a FAT boot partition: the stock config.txt becomes the expected file,
#      a second apply changes nothing, a file edited by hand gets its block back, fiber doctor
#      names a bad line, and turning the base off takes the block away
#   7. Mosquitto's listener for the network with the seed's login; a changed password stays;
#      MQTT over TLS with the same login, its certificate made again near its end and for a new
#      name by the timer's service, and closed again
#   8. Node-RED behind the seed's login, with the flow to start from and the dashboard behind
#      the same login; a second apply changes
#      nothing; only the expected ports listen; then the agent through Mosquitto against a
#      simulated south bridge, with the board's commands, and its last will
#      In between: an install of Node-RED and the dashboard that a power cut left half done is put
#      right, and a node of the owner's stays; and Node-RED runs on while its next version
#      downloads, also when that fails or is stopped (T84)
#   9. ChirpStack: at no moment does its API answer to admin/admin; the seed's login works; Redis
#      on loopback; the API key kept; the concentrator daemon and its udev rule there; a gateway
#      made up here reaches it through the Gateway Bridge on UDP 1700; a second apply changes
#      nothing
#  10. the agent's service with the base, against the simulated south bridge and a made-up
#      1-Wire tree: it runs as the user fiber-agent without capabilities, holds the port, feeds its
#      watchdog, shows a thermometer, its failing and its going, takes a message and a
#      backlight, says there is no buzzer, and a second apply changes nothing; then the
#      footprint: every path the platform added is a package's, its own, or listed; then the
#      examples (docs/examples.md): the shell, Python, Rust and the Node-RED flows
#  11. an update to a test release, a rollback, and an update to the current release; the agent
#      is restarted on each new program; turning it off takes fiber/status offline
#  12. an uninstall leaves only what packages own, and data
set -euo pipefail

say() { printf '\n### %s\n' "$*"; }
fail() {
    printf 'FAILED: %s\n' "$*"
    journalctl -u fiber-platform-apply --no-pager | tail -n 30 || true
    tail -n 60 /var/log/fiber/platform.log 2> /dev/null || true
    exit 1
}

# expect <status> <command...>: the command must end with that status.
expect() {
    local want=$1 got=0
    shift
    "$@" || got=$?
    [ "$got" -eq "$want" ] || fail "'$*' ended with $got, not $want"
}

# wait_for <seconds> <command...>: until the command succeeds.
wait_for() {
    local deadline=$((SECONDS + $1))
    shift
    until "$@"; do
        [ "$SECONDS" -lt "$deadline" ] || return 1
        sleep 1
    done
}

# pinned <name>: the version the installed release pins (provision/ansible/versions.yml).
pinned() {
    local version
    version=$(sed -n "s/^  $1: \"\(.*\)\"\$/\1/p" /opt/fiber/current/provision/ansible/versions.yml)
    [ -n "$version" ] || fail "versions.yml pins no $1"
    printf '%s' "$version"
}

# Every path on the system but those that change on their own, sorted (the footprint test).
# Debian's daily timers (dpkg-db-backup, apt-daily) write /var/backups and /var/lib/apt's
# daily_lock and periodic when they fire during a run (CI at 06:08 UTC, 2026-12-06).
snapshot() {
    find / -xdev \( -path /proc -o -path /sys -o -path /dev -o -path /run -o -path /tmp -o -path /var/tmp \
        -o -path /var/cache -o -path /var/lib/apt/lists -o -path /var/log -o -path /dist -o -path /tests \
        -o -path /srv -o -path /root -o -path /boot/firmware -o -path /var/backups \
        -o -path /var/lib/apt/daily_lock -o -path /var/lib/apt/periodic \) -prune -o -print | sort
}

VERSION=$(sed -n 's/^VERSION="\(.*\)"$/\1/p' /dist/install.sh)
export FIBER_RELEASE_URL=http://127.0.0.1:8000
(cd /dist && exec python3 -m http.server 8000 --bind 127.0.0.1 > /dev/null 2>&1) &
wait_for 10 curl -fs -o /dev/null http://127.0.0.1:8000/install.sh || fail "the web server did not start"
wait_for 60 systemctl is-system-running --quiet --wait || true
# The owner's login, as FIBER Setup makes it with its suggested name: no role may touch it.
useradd -m -s /bin/bash fiber
# In /root, which the snapshot leaves out: systemd mounts a new /tmp while it starts.
snapshot > /root/before.txt

say "1. Install and apply, with a seed"
mkdir -p /boot/firmware
cat > /boot/firmware/fiber-seed.yaml << 'SEED'
schema: 1
components: {mosquitto: true, chirpstack: false}
login: {user: pi, password: "a secret"}
SEED
FIBER_NO_REBOOT=1 bash /dist/install.sh | tee /tmp/install.out
[ "$(fiber version)" = "$VERSION" ] || fail "fiber version is not $VERSION"
grep -q '^mosquitto: up, ' /tmp/install.out || fail "the install did not bring Mosquitto up"
grep -q '^chirpstack: off' /tmp/install.out || fail "the install did not turn ChirpStack off"
systemctl is-active --quiet mosquitto || fail "Mosquitto does not run"
systemctl is-enabled --quiet mosquitto || fail "Mosquitto does not start with the FIBER"
grep -q '127.0.0.1:1883 ' < <(ss -ltnH) || fail "Mosquitto does not listen on 127.0.0.1:1883"
! grep -q '0.0.0.0:1883 ' < <(ss -ltnH) || fail "Mosquitto listens on the network"
mosquitto_sub -h 127.0.0.1 -t fiber/test -C 1 -W 5 > /tmp/sub.out &
sub=$!
sleep 1
mosquitto_pub -h 127.0.0.1 -t fiber/test -m hello
wait "$sub" || true
[ "$(cat /tmp/sub.out)" = hello ] || fail "a message did not go through Mosquitto"
[ ! -e /var/lib/fiber/platform/pending ] || fail "pending is still there after a whole apply"
fiber platform status | tee /tmp/status.out
grep -q '^mosquitto   on          ok, ' /tmp/status.out || fail "status does not show Mosquitto ok"
[ -f /boot/firmware/fiber-platform-status.json ] || fail "the status was not copied to the boot partition"
[ -f /boot/firmware/fiber-platform.log ] || fail "the log was not copied to the boot partition"

say "2. Apply again: nothing changes"
fiber platform apply | tee /tmp/apply.out
grep -q '^mosquitto: up, nothing changed$' /tmp/apply.out || fail "the second apply changed something"
grep -q '^common: up, nothing changed$' /tmp/apply.out || fail "the second apply changed something in common"

say "3. Apply with the network taken away"
# The link going down takes the default route with it; it is put back afterwards.
default_route=$(ip route show default | head -n 1)
ip link set eth0 down
expect 0 fiber platform apply
ip link set eth0 up
# shellcheck disable=SC2086 # the route is words for ip
ip route replace $default_route

say "4. A role made to fail: the others end ok, and the service tries again"
echo mosquitto > /run/fiber/platform/fail-on-purpose
expect 20 fiber platform apply
fiber platform status > /tmp/status.out || true
grep -q '^mosquitto   on          failed, .*fails on purpose' /tmp/status.out || fail "status does not show the failure: $(cat /tmp/status.out)"
grep -q '^chirpstack  off         ok, ' /tmp/status.out || fail "the other component did not end ok"
[ -e /var/lib/fiber/platform/pending ] || fail "pending is gone after a partly apply"
rm /run/fiber/platform/fail-on-purpose
wait_for 120 test ! -e /var/lib/fiber/platform/pending || fail "the service did not try again"
expect 0 fiber platform status

say "4b. The installer ends with 20 when the apply is partly done"
echo mosquitto > /run/fiber/platform/fail-on-purpose
expect 20 env FIBER_NO_REBOOT=1 bash /dist/install.sh
rm /run/fiber/platform/fail-on-purpose
wait_for 120 test ! -e /var/lib/fiber/platform/pending || fail "the service did not try again"

say "5. A restart needed: the installer ends with 10"
touch /run/fiber/platform/restart-needed
expect 10 env FIBER_NO_REBOOT=1 bash /dist/install.sh
rm /run/fiber/platform/restart-needed

say "6. The base role, on a FAT boot partition: the stock config.txt gets the block"
truncate -s 64M /tmp/boot.img
mkfs.vfat -n bootfs /tmp/boot.img > /dev/null
mount -o loop /tmp/boot.img /boot/firmware
mkdir /boot/firmware/overlays
cp /tests/fixtures/config.txt.stock /boot/firmware/config.txt
fiber platform enable base
expect 10 fiber platform apply
cmp /boot/firmware/config.txt /tests/fixtures/config.txt.expected || fail "config.txt is not the expected file"
cmp /boot/firmware/config.txt.fiber-original /tests/fixtures/config.txt.stock || fail "the copy of the original is not the stock file"
[ -s /boot/firmware/overlays/fiber-ds2482.dtbo ] || fail "the overlay is not in /boot/firmware/overlays"
grep -qx i2c-dev /etc/modules-load.d/fiber.conf || fail "i2c-dev is not loaded at the start"
getent group gpio i2c spi > /dev/null || fail "the groups are missing"
rm /run/fiber/platform/restart-needed

say "6b. Apply again: nothing changes, no restart needed"
fiber platform apply | tee /tmp/apply.out
grep -q '^base: up, nothing changed$' /tmp/apply.out || fail "the second apply changed the base"

say "6c. A config.txt edited by hand gets its block back; fiber doctor names the bad line"
sed -i '/^dtoverlay=uart4$/d' /boot/firmware/config.txt
echo 'dtparam=spi=on' >> /boot/firmware/config.txt
expect 10 fiber platform apply
cat /tests/fixtures/config.txt.expected > /tmp/expected
echo 'dtparam=spi=on' >> /tmp/expected
cmp /boot/firmware/config.txt /tmp/expected || fail "the block did not come back as it was"
rm /run/fiber/platform/restart-needed
expect 1 fiber doctor > /tmp/doctor.out
# shellcheck disable=SC2016 # the backticks are in the text, not a command
grep -q '^FAIL  config.txt, line [0-9]*: `dtparam=spi=on` turns on SPI0' /tmp/doctor.out || fail "fiber doctor did not name the line: $(cat /tmp/doctor.out)"
grep -q '^ok    config.txt has the FIBER block$' /tmp/doctor.out || fail "fiber doctor did not see the block"

say "6d. Turning the base off takes the block away"
fiber platform disable base
expect 10 fiber platform apply
cat /tests/fixtures/config.txt.stock > /tmp/expected
echo 'dtparam=spi=on' >> /tmp/expected
cmp /boot/firmware/config.txt /tmp/expected || fail "the block is still in config.txt"
[ ! -e /boot/firmware/overlays/fiber-ds2482.dtbo ] || fail "the overlay is still there"
rm /run/fiber/platform/restart-needed
umount /boot/firmware

say "7. Mosquitto's listener for the network, with the login from the seed"
sed -i 's/^    lan: false/    lan: true /' /etc/fiber/platform.yaml
expect 0 fiber platform apply
listening() { ss -ltnH | awk '{print $4}'; }
grep -qE '^(0\.0\.0\.0|\*|\[::\]):1884$' < <(listening) || fail "Mosquitto does not listen on 1884 for the network: $(listening)"
grep -qx '127.0.0.1:1883' < <(listening) || fail "Mosquitto does not listen on 127.0.0.1:1883"
! grep -qE '^(0\.0\.0\.0|\*|\[::\]):1883$' < <(listening) || fail "port 1883 is open to the network"
[ "$(stat -c '%U %a' /etc/mosquitto/fiber-passwd)" = "mosquitto 600" ] || fail "the password file is not Mosquitto's alone"
! mosquitto_pub -h 127.0.0.1 -p 1884 -t fiber/test -m x 2> /dev/null || fail "port 1884 takes a message without a login"
mosquitto_pub -h 127.0.0.1 -p 1884 -u pi -P "a secret" -t fiber/test -m x || fail "port 1884 refuses the login from the seed"

say "7b. A password the owner changes stays changed"
mosquitto_passwd -b /etc/mosquitto/fiber-passwd pi "another secret"
systemctl restart mosquitto
expect 0 fiber platform apply
mosquitto_pub -h 127.0.0.1 -p 1884 -u pi -P "another secret" -t fiber/test -m x || fail "the changed password was set back"
! mosquitto_pub -h 127.0.0.1 -p 1884 -u pi -P "a secret" -t fiber/test -m x 2> /dev/null || fail "the old password works again"

say "7c. MQTT over TLS: port 8883 with the FIBER's certificate and the same login"
name=$(hostname -s)
crt=/etc/mosquitto/certs/fiber-server.crt
key=/etc/mosquitto/certs/fiber-server.key
# The client connects by name, as on a network with mDNS; /etc/hosts is the container's own.
cp /etc/hosts /root/hosts.saved
echo "127.0.0.1 $name.local fiber-renamed.local" >> /etc/hosts
sed -i 's/^    tls: false/    tls: true /' /etc/fiber/platform.yaml
expect 0 fiber platform apply
grep -qE '^(0\.0\.0\.0|\*|\[::\]):8883$' < <(listening) || fail "Mosquitto does not listen on 8883 for the network: $(listening)"
grep -qE '^(0\.0\.0\.0|\*|\[::\]):1884$' < <(listening) || fail "port 1884 closed when TLS was turned on"
[ "$(stat -c '%U %a' /etc/fiber/secrets/mqtt-ca.key)" = "root 600" ] || fail "the authority's key is not root's alone"
[ "$(stat -c '%U %G %a' "$key")" = "root mosquitto 640" ] || fail "Mosquitto's key is readable by others"
systemctl is-enabled --quiet fiber-mqtt-cert.timer || fail "the certificate's timer is not turned on"
systemctl is-active --quiet fiber-mqtt-cert.timer || fail "the certificate's timer does not run"
tls() { mosquitto_pub -p 8883 --cafile /etc/fiber/mqtt-ca.crt -t fiber/test -m x "$@"; }
tls -h "$name.local" -u pi -P "another secret" || fail "port 8883 refuses the login over TLS"
! tls -h "$name.local" 2> /dev/null || fail "port 8883 takes a message without a login"
! tls -h "$name.local" -u pi -P "a secret" 2> /dev/null || fail "port 8883 takes the old password"
! tls -h 127.0.0.1 -u pi -P "another secret" 2> /dev/null || fail "port 8883 is trusted by an address the certificate does not name"
! mosquitto_pub -h 127.0.0.1 -p 8883 -u pi -P "another secret" -t fiber/test -m x 2> /dev/null ||
    fail "port 8883 takes MQTT without TLS"
mosquitto_pub -h 127.0.0.1 -p 1884 -u pi -P "another secret" -t fiber/test -m x || fail "port 1884 stopped working beside TLS"
# What Mosquitto serves, as a client sees it: <seconds> it still has.
served_for() {
    openssl s_client -connect 127.0.0.1:8883 -servername "$name.local" < /dev/null 2> /dev/null |
        openssl x509 -noout -checkend "$1" > /dev/null
}

say "7d. Apply again: nothing changes"
fiber platform apply | tee /tmp/apply.out
grep -q '^mosquitto: up, nothing changed$' /tmp/apply.out || fail "the second apply changed Mosquitto"

say "7e. A certificate near its end is made again by the timer's service, and Mosquitto serves it"
openssl req -new -key "$key" -subj /CN=old -addext "subjectAltName=DNS:$name.local" 2> /dev/null |
    openssl x509 -req -CA /etc/fiber/mqtt-ca.crt -CAkey /etc/fiber/secrets/mqtt-ca.key -days 30 \
        -copy_extensions copy -out "$crt" 2> /dev/null
systemctl restart mosquitto
! served_for $((60 * 86400)) || fail "the short certificate was not put in place"
cp /etc/fiber/mqtt-ca.crt /root/mqtt-ca.crt.before
systemctl start fiber-mqtt-cert.service
wait_for 10 served_for $((800 * 86400)) || fail "Mosquitto does not serve a new certificate"
cmp -s /etc/fiber/mqtt-ca.crt /root/mqtt-ca.crt.before || fail "the authority changed: the clients' copy no longer works"
tls -h "$name.local" -u pi -P "another secret" || fail "port 8883 refuses the login after the new certificate"

say "7f. A renamed FIBER gets a certificate for its new name"
hostname fiber-renamed
systemctl start fiber-mqtt-cert.service
grep -q 'DNS:fiber-renamed.local' < <(openssl x509 -in "$crt" -noout -ext subjectAltName) ||
    fail "the certificate is not for the new name: $(openssl x509 -in "$crt" -noout -ext subjectAltName)"
wait_for 10 tls -h fiber-renamed.local -u pi -P "another secret" || fail "port 8883 refuses the new name"
hostname "$name"
systemctl start fiber-mqtt-cert.service
tls -h "$name.local" -u pi -P "another secret" || fail "port 8883 refuses the name given back"

say "7g. Without TLS, port 8883 closes and the timer stops; the certificates stay"
sed -i 's/^    tls: true /    tls: false/' /etc/fiber/platform.yaml
expect 0 fiber platform apply
! grep -qE ':8883$' < <(listening) || fail "port 8883 still listens"
! systemctl is-enabled --quiet fiber-mqtt-cert.timer || fail "the certificate's timer is still turned on"
! systemctl is-active --quiet fiber-mqtt-cert.timer || fail "the certificate's timer still runs"
[ -s /etc/fiber/mqtt-ca.crt ] && [ -s "$crt" ] || fail "the certificates were removed"
cat /root/hosts.saved > /etc/hosts

say "8. Node-RED: its editor asks for the login, and behind it is the flow to start from"
fiber platform enable node-red
expect 0 fiber platform apply
systemctl is-active --quiet nodered || fail "Node-RED does not run"
wait_for 60 curl -fs -o /dev/null http://127.0.0.1:1880/auth/login || fail "Node-RED does not answer on port 1880"
grep -q '"type":"credentials"' < <(curl -fs http://127.0.0.1:1880/auth/login) || fail "Node-RED's editor does not ask for a login"
[ "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:1880/flows)" = 401 ] || fail "the flows can be read without the login"
token=$(curl -fs -d client_id=node-red-admin -d grant_type=password -d scope='*' -d username=pi \
    --data-urlencode 'password=a secret' http://127.0.0.1:1880/auth/token |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["access_token"])') || fail "Node-RED refuses the login from the seed"
grep -q '"fiber-in"' < <(curl -fs -H "Authorization: Bearer $token" http://127.0.0.1:1880/flows) || fail "the flow to start from is not there"
[ "$(stat -c '%U %a' /var/lib/node-red/settings.js)" = "nodered 640" ] || fail "settings.js is readable by others"
grep -qF "\"version\": \"$(pinned node_red)\"" /usr/lib/node_modules/node-red/package.json ||
    fail "Node-RED is not the pinned version"
# The dashboard (D20): the pinned version, its page in the flow, and the same login.
grep -qF "\"version\": \"$(pinned node_red_dashboard)\"" \
    /var/lib/node-red/node_modules/@flowfuse/node-red-dashboard/package.json ||
    fail "the dashboard is not the pinned version"
grep -q '"fiber-ui-page"' < <(curl -fs -H "Authorization: Bearer $token" http://127.0.0.1:1880/flows) ||
    fail "the dashboard's page is not in the flow to start from"
dashboard() { curl -s -o /dev/null -w '%{http_code}' "$@" http://127.0.0.1:1880/dashboard/thermometers; }
wait_for 30 test "$(dashboard -u 'pi:a secret')" = 200 || fail "the dashboard does not answer with the login: $(dashboard -u 'pi:a secret')"
[ "$(dashboard)" = 401 ] || fail "the dashboard answers without the login: $(dashboard)"
[ "$(dashboard -u pi:fiber)" = 401 ] || fail "the dashboard takes another password"
# npm's downloads are not kept (217 MB on a FIBER, 2026-11-19).
no_npm_rest() {
    local rest
    for rest in /var/lib/fiber/platform/{npm-cache,node-red-new} /var/lib/node-red/{.fiber-npm-cache,.fiber-dashboard,.npm} /root/.npm; do
        [ ! -e "$rest" ] || fail "the install left $rest ($(du -sh "$rest" | cut -f 1))"
    done
}
no_npm_rest

say "8b. Apply again: nothing changes"
fiber platform apply | tee /tmp/apply.out
grep -q '^node-red: up, nothing changed$' /tmp/apply.out || fail "the second apply changed Node-RED"
grep -q '^mosquitto: up, nothing changed$' /tmp/apply.out || fail "the second apply changed Mosquitto"

say "8b, cut off. An install that a power cut left half done is put right by the next apply"
# As a power cut near the end of npm's run leaves them: packages missing, files empty that were not on the
# disk yet, our marks gone, and the file that says an install of the dashboard has begun (T84). A node of
# the owner's is there too, and has to be there after it.
modules=/usr/lib/node_modules/node-red/node_modules
own=/var/lib/node-red/node_modules
dashboard_dir=$own/@flowfuse/node-red-dashboard
(cd /var/lib/node-red && runuser -u nodered -- env HOME=/var/lib/node-red npm install --no-audit --no-fund \
    --cache /tmp/npm-own node-red-node-random@0.4.1) || fail "the owner's node could not be installed"
rm -rf /tmp/npm-own
files() { (cd "$1" && find . -type f ! -name .package-lock.json -print0 | sort -z | xargs -0 sha256sum); }
files "$modules/.." > /tmp/node-red.files
files "$own" > /tmp/own.files
grep -q ' ./node-red-node-random/' /tmp/own.files || fail "the owner's node is not among the files"
rm -rf "$modules/express" /usr/bin/node-red
rm "$modules/../fiber-installed" "$dashboard_dir/fiber-installed"
truncate -s 0 "$modules/../package.json" "$modules/../red.js" "$own/socket.io/package.json"
find "$dashboard_dir/dist" "$own/socket.io-parser" -type f -name '*.js' -exec truncate -s 0 {} +
touch /var/lib/fiber/platform/dashboard-installing
fiber platform apply | tee /tmp/apply.out
[ -e /usr/bin/node-red ] || fail "Node-RED has no command after the repair"
files "$modules/.." > /tmp/node-red.now
diff /tmp/node-red.files /tmp/node-red.now > /tmp/diff.out || fail "Node-RED was not put right: $(head -n 4 /tmp/diff.out)"
files "$own" > /tmp/own.now
diff /tmp/own.files /tmp/own.now > /tmp/diff.out ||
    fail "the dashboard or the owner's node was not put right: $(head -n 4 /tmp/diff.out)"
[ ! -e /var/lib/fiber/platform/dashboard-installing ] || fail "the dashboard's install still counts as under way"
no_npm_rest
wait_for 60 curl -fs -o /dev/null http://127.0.0.1:1880/auth/login || fail "Node-RED does not answer after the repair"
fiber platform apply | tee /tmp/apply.out
grep -q '^node-red: up, nothing changed$' /tmp/apply.out || fail "the apply after the repair changed Node-RED"

say "8b, update. Node-RED runs on while its next version downloads, also when that fails or is stopped"
# As an update begins: the version in place is not the one wanted. First without the network.
node_red_answers() { curl -fs -o /dev/null http://127.0.0.1:1880/auth/login; }
node_red_pid() { systemctl show --property=MainPID --value nodered; }
node_red_download="downloading Node-RED $(pinned node_red | sed 's/\./\\./g')"
downloading() {
    fiber platform status > /tmp/status.out || true
    grep -qE "^Apply    running: step [0-9]+ of [0-9]+, node-red, $node_red_download( \([0-9]+ min\))?$" /tmp/status.out
}
echo 1.0.0 > "$modules/../fiber-installed"
files "$modules/.." > /tmp/node-red.old
pid=$(node_red_pid)
default_route=$(ip route show default | head -n 1)
ip link set eth0 down
fiber platform apply > /tmp/apply.out 2>&1 &
apply_pid=$!
wait_for 60 downloading || fail "status does not show the download: $(cat /tmp/status.out)"
grep -q '"what": "Node-RED ' /run/fiber/platform/status.json || fail "status.json does not have the download"
code=0
wait "$apply_pid" || code=$?
[ "$code" -eq 20 ] || fail "an apply without the network ended with $code, not 20: $(cat /tmp/apply.out)"
grep -qE "^node-red: $node_red_download$" /tmp/apply.out || fail "apply does not name the download: $(cat /tmp/apply.out)"
grep -qE "^node-red: failed: $node_red_download: npm error code E" /tmp/apply.out ||
    fail "the failure does not name the download: $(cat /tmp/apply.out)"
! grep -q '"download"' /run/fiber/platform/status.json || fail "status.json still has a download"
# Then with it: the service tries again by itself, and npm is stopped in the middle, as at its limit.
ip link set eth0 up
# shellcheck disable=SC2086 # the route is words for ip
ip route replace $default_route
wait_for 60 downloading || fail "the service did not try again: $(cat /tmp/status.out)"
node_red_answers || fail "Node-RED does not answer while its next version downloads"
# The container has no pkill. npm's title is `npm install node-red@5.0.12`.
npm_pid=$(grep -lE '^npm install node-red@' /proc/[0-9]*/cmdline 2> /dev/null | cut -d / -f 3 | head -n 1)
[ -n "$npm_pid" ] || fail "there is no npm to stop"
kill -KILL "$npm_pid"
stopped() {
    fiber platform status > /tmp/status.out || true
    grep -qE "^node-red .*failed, .*: $node_red_download: stopped before it was done$" /tmp/status.out
}
wait_for 30 stopped || fail "status does not say that the download was stopped: $(cat /tmp/status.out)"
files "$modules/.." > /tmp/node-red.now
diff /tmp/node-red.old /tmp/node-red.now > /tmp/diff.out || fail "a stopped download changed Node-RED: $(head -n 4 /tmp/diff.out)"
[ "$(node_red_pid)" = "$pid" ] || fail "Node-RED was restarted before its next version was there"
wait_for 300 test ! -e /var/lib/fiber/platform/pending || fail "the update did not end"
expect 0 fiber platform status
files "$modules/.." > /tmp/node-red.now
diff /tmp/node-red.files /tmp/node-red.now > /tmp/diff.out || fail "Node-RED is not whole after its update: $(head -n 4 /tmp/diff.out)"
[ "$(node_red_pid)" != "$pid" ] || fail "Node-RED was not restarted after its update"
wait_for 60 node_red_answers || fail "Node-RED does not answer after its update"
no_npm_rest

say "8c. Only the expected ports listen: 1880 (Node-RED), 1883 (loopback), 1884 (with a login)"
ports=$(listening | sed 's/.*://' | sort -un | grep -vx 8000 | tr '\n' ' ')
[ "$ports" = "1880 1883 1884 " ] || fail "these ports listen: $ports"

say "8d. The agent, through Mosquitto, against a simulated south bridge on a pseudo-terminal"
socat pty,raw,echo=0,link=/tmp/south-sim pty,raw,echo=0,link=/tmp/south-agent &
socat_pid=$!
wait_for 10 test -e /tmp/south-agent || fail "socat made no pseudo-terminals"
fiber south-simulator /tmp/south-sim &
simulator_pid=$!
FIBER_SOUTH_PORT=/tmp/south-agent fiber agent > /tmp/agent.log 2>&1 &
agent_pid=$!
agent_answers() { fiber status > /tmp/status.out 2>&1 && grep -q '^South       running' /tmp/status.out; }
wait_for 30 agent_answers || fail "fiber status: $(cat /tmp/status.out); the agent: $(cat /tmp/agent.log)"
cat /tmp/status.out
grep -qE '^South       running 0\.1\.0, image 0x[0-9a-f]{8} \(the one carried\)$' /tmp/status.out ||
    fail "fiber status does not show the south bridge running the image the agent carries"
grep -qE '^Power       PoE, input 1[12]\.[0-9]{2} V, battery 4\.[01][0-9] V$' /tmp/status.out || fail "fiber status does not show the power"
grep -q '^Ports       1 2 3 4 5 6 7 8 on$' /tmp/status.out || fail "fiber status does not show the ports"
# Two ports: two requests from one command, each with its own id.
[ "$(fiber ports off 3 4)" = "Ports       1 2 5 6 7 8 on, 3 4 off" ] || fail "fiber ports off 3 4"
grep -q '"power":false' < <(mosquitto_sub -h 127.0.0.1 -t fiber/ports/3 -C 1 -W 5) || fail "fiber/ports/3 does not say off"
[ "$(fiber ports on)" = "Ports       1 2 3 4 5 6 7 8 on" ] || fail "fiber ports on"
fiber leds amber port2 --blink 500 500
leds=$(fiber leds) || fail "fiber leds ended with $?"
grep -q '^port2       set$' <<< "$leds" || fail "fiber leds does not show port2 set"
fiber leds auto
expect 1 fiber leds yellow port2
firmware=$(fiber firmware) || fail "fiber firmware ended with $?"
grep -q '^South       running' <<< "$firmware" || fail "fiber firmware"
# The south bridge falls silent: what needs it is refused and changes nothing (D40).
kill -STOP "$simulator_pid"
south_silent() { fiber status > /tmp/status.out 2>&1 && grep -q '^South       silent' /tmp/status.out; }
wait_for 15 south_silent || fail "fiber status does not show the south bridge silent: $(cat /tmp/status.out)"
fiber ports off 3 2> /tmp/ports.err && fail "fiber ports off 3 worked without a south bridge"
grep -q 'the south bridge does not answer; nothing was changed' /tmp/ports.err || fail "fiber ports off 3: $(cat /tmp/ports.err)"
kill -CONT "$simulator_pid"
wait_for 15 agent_answers || fail "the south bridge does not come back: $(cat /tmp/status.out)"
grep -q '^Ports       1 2 3 4 5 6 7 8 on$' /tmp/status.out || fail "the refused request changed the ports: $(cat /tmp/status.out)"
kill "$agent_pid"
agent_gone() {
    local code=0
    fiber status > /dev/null 2>&1 || code=$?
    [ "$code" -eq 4 ]
}
wait_for 40 agent_gone || fail "the last will did not come"
expect 4 fiber status
kill "$simulator_pid" "$socat_pid" 2> /dev/null || true

say "9. ChirpStack: at no moment does its API answer to admin/admin"
login() { python3 /tests/chirpstack-login.py "$@" 2> /dev/null || echo "no answer"; }
rm -f /tmp/default-login-answered /tmp/watch-stop
(
    while [ ! -e /tmp/watch-stop ]; do
        [ "$(login admin admin)" = ok ] && touch /tmp/default-login-answered
        sleep 0.2
    done
) &
watcher=$!
# A password shorter than 8 characters, as FIBER Setup suggests one: ChirpStack refuses it, and
# the component fails with a message that says what to do. Nothing has started ChirpStack yet.
cp /etc/fiber/secrets/login.json /tmp/login.json
printf '{"user": "pi", "password": "fiber"}' > /etc/fiber/secrets/login.json
fiber platform enable chirpstack
code=0
fiber platform apply > /tmp/apply.out 2>&1 || code=$?
[ "$code" -eq 20 ] || fail "an apply with a short password ended with $code, not 20: $(cat /tmp/apply.out)"
grep -q '^chirpstack: failed: ChirpStack needs a password of at least 8 characters' /tmp/apply.out ||
    fail "a short password did not say so: $(cat /tmp/apply.out)"
! systemctl is-active --quiet chirpstack-sqlite || fail "ChirpStack started without its password"
cp /tmp/login.json /etc/fiber/secrets/login.json
expect 0 fiber platform apply
seed_login_works() { [ "$(login admin "a secret")" = ok ]; }
wait_for 60 seed_login_works || fail "ChirpStack does not take the login from the seed"
touch /tmp/watch-stop
wait "$watcher" || true
[ ! -e /tmp/default-login-answered ] || fail "ChirpStack answered to admin/admin"
[ "$(login admin admin)" != ok ] || fail "ChirpStack takes admin/admin"
systemctl is-active --quiet chirpstack-sqlite || fail "ChirpStack does not run"
systemctl is-enabled --quiet chirpstack-sqlite || fail "ChirpStack does not start with the FIBER"
systemctl is-active --quiet redis-server || fail "Redis does not run"
! grep -qE '^(0\.0\.0\.0|\*|\[::\]):6379$' < <(listening) || fail "Redis listens on the network"
[ "$(stat -c %a /etc/fiber/secrets/chirpstack-api-key)" = 600 ] || fail "the API key is not root only"
grep -q '^eyJ' /etc/fiber/secrets/chirpstack-api-key || fail "the API key is not a token"
[ ! -e /run/fiber/platform/chirpstack-password ] || fail "the password file was left behind"
daemon=/opt/fiber/concentratord/$(pinned concentratord)/chirpstack-concentratord-sx1302
[ -x "$daemon" ] || fail "the concentrator daemon is not there"
[ "$("$daemon" --version)" = "chirpstack-concentratord-sx1302 $(pinned concentratord)" ] ||
    fail "the concentrator daemon does not run here: $("$daemon" --version 2>&1)"
[ -f /etc/udev/rules.d/99-fiber-rak5146.rules ] || fail "the udev rule for the card is not there"
! systemctl is-enabled --quiet chirpstack-mqtt-forwarder || fail "the forwarder starts without the card"
# The forwarder is started by a path unit once the daemon's command socket is there, and the
# daemon brings that unit; udev starts the daemon only.
[ "$(systemctl show -P LoadState fiber-mqtt-forwarder.path)" = loaded ] || fail "the forwarder's path unit is not loaded"
[ "$(systemctl show -P Triggers fiber-mqtt-forwarder.path)" = chirpstack-mqtt-forwarder.service ] ||
    fail "the path unit does not start the forwarder"
grep -q '/run/fiber-concentratord/command' < <(systemctl show fiber-mqtt-forwarder.path) ||
    fail "the path unit does not watch the daemon's command socket"
grep -qw fiber-mqtt-forwarder.path < <(systemctl show -P Wants fiber-concentratord) ||
    fail "the concentrator daemon does not bring the forwarder's path unit"
grep -q 'SYSTEMD_WANTS}+="fiber-concentratord.service"$' /etc/udev/rules.d/99-fiber-rak5146.rules ||
    fail "the udev rule starts more than the concentrator daemon"
# udev starts the daemon while the boot is still on its way, so starting it must not loop with the
# boot's own targets (the path unit's default ordering did, on a FIBER). systemd-analyze breaks such
# a loop as the boot does: it says so, and ends with 0.
order=$(systemd-analyze verify --man=no fiber-concentratord.service basic.target 2>&1)
! grep -q 'ordering cycle' <<< "$order" || fail "starting the concentrator daemon at the boot loops: $order"
# No udev and no card here: the steps for a card that is in already start nothing.
for unit in fiber-concentratord fiber-mqtt-forwarder.path chirpstack-mqtt-forwarder; do
    ! systemctl is-active --quiet "$unit" || fail "$unit runs without a card"
done

say "9a. A gateway on the network reaches ChirpStack through the Gateway Bridge, on UDP 1700"
systemctl is-active --quiet chirpstack-gateway-bridge || fail "the Gateway Bridge does not run"
systemctl is-enabled --quiet chirpstack-gateway-bridge || fail "the Gateway Bridge does not start with the FIBER"
udp_listening() { grep -qE '^(0\.0\.0\.0|\*|\[::\]):1700$' < <(ss -lunH | awk '{print $4}'); }
wait_for 10 udp_listening || fail "the Gateway Bridge does not listen on UDP 1700 for the network"
# A gateway made up here sends a frame until ChirpStack has it, under the region's prefix. Then
# ChirpStack refuses the gateway, which it does not know (seen on a FIBER: "Getting gateway
# meta-data failed ... Object does not exist").
since=$(date '+%Y-%m-%d %H:%M:%S')
gateway_heard() {
    [ "$(python3 /tests/udp-gateway.py 127.0.0.1 1700 0f1be00000000001)" = ok ] || return 1
    sleep 1
    grep -q 'Message received from gateway .*topic=eu868/gateway/0f1be00000000001/event/up' \
        < <(journalctl -u chirpstack-sqlite --since "$since" --no-pager)
}
wait_for 20 gateway_heard ||
    fail "ChirpStack did not get the gateway's frame: $(journalctl -u chirpstack-gateway-bridge --since "$since" --no-pager)"

# A power cut can leave the daemon's program there but empty (T84): the next apply unpacks it again.
truncate -s 0 "$daemon"
expect 0 fiber platform apply
[ "$("$daemon" --version)" = "chirpstack-concentratord-sx1302 $(pinned concentratord)" ] ||
    fail "an empty concentrator daemon was not unpacked again"

say "9b. Apply again: nothing changes"
fiber platform apply | tee /tmp/apply.out
grep -q '^chirpstack: up, nothing changed$' /tmp/apply.out || fail "the second apply changed ChirpStack"

say "10. The agent's service, with the base, against a simulated south bridge"
mount -o loop /tmp/boot.img /boot/firmware
# The simulated south bridge on a pseudo-terminal, and a drop-in in /run that points the service
# at it and allows it (a pseudo-terminal is no device class the unit allows). A watchdog of 3 s,
# so that a loop that does not feed it shows.
mkdir -p /run/fiber-test
socat pty,raw,echo=0,link=/run/fiber-test/south-sim pty,raw,echo=0,link=/run/fiber-test/south-agent &
socat_pid=$!
wait_for 10 test -e /run/fiber-test/south-agent || fail "socat made no pseudo-terminals"
fiber south-simulator /run/fiber-test/south-sim &
simulator_pid=$!
# A made-up 1-Wire tree, as Linux shows the DS2482's eight buses: one probe, on port 3.
for n in 1 2 3 4 5 6 7 8; do
    mkdir -p "/run/fiber-test/w1/w1_bus_master$n"
    echo 'not found.' > "/run/fiber-test/w1/w1_bus_master$n/w1_master_slaves"
done
mkdir -p /run/fiber-test/w1/w1_bus_master3/28-0000034a5b1c
echo 28-0000034a5b1c > /run/fiber-test/w1/w1_bus_master3/w1_master_slaves
echo 21437 > /run/fiber-test/w1/w1_bus_master3/28-0000034a5b1c/temperature
mkdir -p /run/systemd/system/fiber-agent.service.d
cat > /run/systemd/system/fiber-agent.service.d/fiber-test.conf << 'UNIT'
[Service]
Environment=FIBER_SOUTH_PORT=/run/fiber-test/south-agent FIBER_W1_DEVICES=/run/fiber-test/w1
DeviceAllow=char-pts rw
WatchdogSec=3s
UNIT
systemctl daemon-reload
fiber platform enable agent
expect 10 fiber platform apply
rm /run/fiber/platform/restart-needed
systemctl is-enabled --quiet fiber-agent || fail "the agent does not start with the FIBER"
[ "$(getent passwd fiber | cut -d: -f6,7)" = /home/fiber:/bin/bash ] || fail "the agent role changed the login fiber"
# The restart the menu asks for (D23): only the agent may ask, and the watch hands it on. A
# drop-in in /run makes the restart a mark, as a container cannot restart.
systemctl is-active --quiet fiber-restart.path || fail "the restart's watch does not run"
mkdir -p /run/systemd/system/fiber-restart.service.d
printf '[Service]\nExecStart=\nExecStart=/usr/bin/touch /run/fiber-test/restarted\n' \
    > /run/systemd/system/fiber-restart.service.d/fiber-test.conf
systemctl daemon-reload
[ "$(stat -c %U:%a /run/fiber-agent)" = fiber-agent:700 ] || fail "/run/fiber-agent is not the agent's alone"
runuser -u fiber-agent -- sh -c 'echo restart > /run/fiber-agent/restart'
wait_for 10 test -e /run/fiber-test/restarted || fail "the restart's watch did not hand the request on"
wait_for 5 test ! -e /run/fiber-agent/restart || fail "the restart's request was left behind"
rm -r /run/systemd/system/fiber-restart.service.d /run/fiber-test/restarted
systemctl daemon-reload
# The user fiber-agent is there now: the pseudo-terminal becomes its.
chown fiber-agent "$(readlink -f /run/fiber-test/south-agent)"
wait_for 30 agent_answers || fail "fiber status: $(cat /tmp/status.out); the agent: $(journalctl -u fiber-agent --no-pager | tail -n 20)"
cat /tmp/status.out
agent_pid=$(systemctl show -p MainPID --value fiber-agent)
[ "$(stat -c %U "/proc/$agent_pid")" = fiber-agent ] || fail "the agent does not run as the user fiber-agent"
grep -q '^CapEff:[[:space:]]*0000000000000000$' "/proc/$agent_pid/status" || fail "the agent has capabilities"
[ -f /etc/fiber/agent.toml ] || fail "the agent's settings file is not there"
# The phone (T29): Bluetooth restarted with the FIBER's settings, and the right for Wi-Fi.
grep -q 'bluetoothd -f /etc/fiber/bluetooth.conf ;' < <(systemctl show -p ExecStart --value bluetooth) ||
    fail "Bluetooth does not have the FIBER's settings: $(systemctl show -p ExecStart --value bluetooth)"
systemctl is-active --quiet bluetooth || fail "Bluetooth does not run"
grep -q '^Client = false$' /etc/fiber/bluetooth.conf || fail "Bluetooth's settings are not there"
[ "$(stat -c %U:%a /etc/polkit-1/rules.d/fiber-agent.rules)" = root:644 ] || fail "the agent has no right for Wi-Fi"
echo '# mine' >> /etc/fiber/bluetooth.conf
fiber firmware chip south 2> /tmp/chip.err && fail "fiber firmware chip ran beside the agent"
grep -q 'is in use by another program' /tmp/chip.err || fail "fiber firmware chip does not see the agent's lock: $(cat /tmp/chip.err)"
thermometer_shown() { fiber thermometers > /tmp/thermometers.out 2>&1 && grep -q "^Port 3      28-0000034a5b1c  $1\$" /tmp/thermometers.out; }
wait_for 15 thermometer_shown "21.44 °C" || fail "fiber thermometers: $(cat /tmp/thermometers.out)"
grep -q '"temperature":21.44' < <(mosquitto_sub -h 127.0.0.1 -t fiber/thermometers/28-0000034a5b1c -C 1 -W 5) ||
    fail "fiber/thermometers/28-0000034a5b1c does not have the reading"
# The probe gives no readings: after three rounds, no reading.
: > /run/fiber-test/w1/w1_bus_master3/28-0000034a5b1c/temperature
wait_for 45 thermometer_shown "no reading" || fail "fiber thermometers: $(cat /tmp/thermometers.out)"
# Unplugged, and gone from Linux: gone.
echo 'not found.' > /run/fiber-test/w1/w1_bus_master3/w1_master_slaves
no_thermometers() { fiber thermometers > /tmp/thermometers.out 2>&1 && grep -q '^No thermometers\.$' /tmp/thermometers.out; }
wait_for 15 no_thermometers || fail "fiber thermometers: $(cat /tmp/thermometers.out)"
# The front panel: a message and the backlight on MQTT; no buzzer in a container.
fiber display message 'Hello\nFIBER' --seconds 600
fiber display backlight 30
display_shown() {
    fiber display > /tmp/display.out 2>&1 && grep -q '^Message     Hello / FIBER$' /tmp/display.out &&
        grep -q '^Backlight   30 %$' /tmp/display.out
}
wait_for 5 display_shown || fail "fiber display: $(cat /tmp/display.out)"
fiber display clear
fiber buzzer beep double 2> /tmp/beep.err && fail "fiber buzzer beep worked without a buzzer"
grep -q 'the buzzer is not there' /tmp/beep.err || fail "fiber buzzer beep: $(cat /tmp/beep.err)"
[ "$(systemctl show -p MainPID --value fiber-agent)" = "$agent_pid" ] || fail "the agent was restarted (by its watchdog?)"
fiber platform apply | tee /tmp/apply.out
grep -q '^agent: up, nothing changed$' /tmp/apply.out || fail "the second apply changed the agent"
grep -q '^# mine$' /etc/fiber/bluetooth.conf || fail "the second apply wrote Bluetooth's settings again"

say "10b. The footprint: every path the platform added is a package's, its own, or listed"
snapshot > /root/after.txt
python3 /tests/footprint-check.py /root/before.txt /root/after.txt /opt/fiber/current/provision/footprint.yaml ${FOOTPRINT_REPORT:+--report} ||
    fail "the platform wrote paths that the footprint does not list"

say "10c. The examples (docs/examples.md), against the agent"
# A probe on port 3 again, below the alarm's limit of 30 °C.
echo 28-0000034a5b1c > /run/fiber-test/w1/w1_bus_master3/w1_master_slaves
echo 21437 > /run/fiber-test/w1/w1_bus_master3/28-0000034a5b1c/temperature
wait_for 15 thermometer_shown "21.44 °C" || fail "fiber thermometers: $(cat /tmp/thermometers.out)"
message_shown() { fiber display > /tmp/display.out 2>&1 && grep -qF "Message     $1" /tmp/display.out; }
# The command line: a request and its answer; without a buzzer the answer says no.
/examples/shell/request.sh display.message '{"text":"From the shell","seconds":60}' > /tmp/example.out ||
    fail "request.sh: $(cat /tmp/example.out)"
grep -q '"ok":true' /tmp/example.out || fail "request.sh printed: $(cat /tmp/example.out)"
message_shown "From the shell" || fail "fiber display: $(cat /tmp/display.out)"
expect 1 /examples/shell/request.sh buzzer.beep
# Python, with Debian's paho-mqtt, as a user installs it.
DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends python3-paho-mqtt > /dev/null
python3 /examples/python/request.py display.message '{"text":"From Python","seconds":60}' > /tmp/example.out ||
    fail "request.py: $(cat /tmp/example.out)"
message_shown "From Python" || fail "fiber display: $(cat /tmp/display.out)"
expect 1 python3 /examples/python/request.py buzzer.beep
timeout 5 python3 /examples/python/thermometers.py > /tmp/example.out 2>&1 || true
grep -qx '28-0000034a5b1c on port 3: 21.44 °C' /tmp/example.out || fail "thermometers.py: $(cat /tmp/example.out)"
# Rust, built for the FIBER: the readings, and the alarm above 30 °C.
: > /tmp/rust.out
fiber-thermometers-example 30 > /tmp/rust.out 2>&1 &
rust_pid=$!
wait_for 10 grep -qx '28-0000034a5b1c on port 3: 21.44 °C' /tmp/rust.out || fail "the Rust example: $(cat /tmp/rust.out)"
# Node-RED: the three flows beside the starter flow, through its API. What they ask the agent for
# is read on fiber/cmd.
python3 /tests/node-red-deploy.py pi 'a secret' /examples/node-red/thermometer-alarm.json \
    /examples/node-red/button-beep.json /examples/node-red/tower-nodes.json
mosquitto_sub -h 127.0.0.1 -t fiber/cmd -W 120 > /tmp/cmd.out &
cmd_pid=$!
# A hold of enter, as the agent says it, until the flow (connecting to the broker) asks for a beep.
beep_asked() {
    mosquitto_pub -h 127.0.0.1 -t fiber/buttons/event -q 1 -m "{\"buttons\":[\"enter\"],\"gesture\":\"hold\",\"ts\":$(date +%s)}"
    sleep 1
    grep -q '"id":"node-red-[^"]*","op":"buzzer.beep","params":{"pattern":"beep"}' /tmp/cmd.out
}
wait_for 30 beep_asked || fail "the button flow asked for nothing: $(cat /tmp/cmd.out)"
# A TOWER node, as the agent publishes it (there is no radio here): its name on its retained topic,
# then clicks of its button, each with a new frame counter, until the flow asks for its message and
# a double beep.
tower_node=fiber/radio/nodes/0x1a2b3c4d
mosquitto_pub -h 127.0.0.1 -t "$tower_node" -q 1 -r \
    -m '{"addr":"0x1a2b3c4d","stack":"tower","name":"button:0","kind":"button"}'
clicks=0
click_asked() {
    clicks=$((clicks + 1))
    mosquitto_pub -h 127.0.0.1 -t "$tower_node/event/button" -q 1 \
        -m "{\"value\":\"click\",\"count\":$clicks,\"counter\":$clicks,\"ts\":$(date +%s)}"
    sleep 1
    grep -q '"id":"node-red-[^"]*","op":"display.message","params":{"text":"button:0\\nclicked","seconds":5}' /tmp/cmd.out &&
        grep -q '"id":"node-red-[^"]*","op":"buzzer.beep","params":{"pattern":"double"}' /tmp/cmd.out
}
wait_for 30 click_asked || fail "the TOWER flow asked for nothing: $(cat /tmp/cmd.out)"
wait_for 5 message_shown "button:0 / clicked" || fail "fiber display: $(cat /tmp/display.out)"
mosquitto_pub -h 127.0.0.1 -t "$tower_node" -q 1 -r -n
# Above the limit: the alarm flow puts a message on the display and asks for the alarm, and the
# Rust example asks for it too.
echo 31500 > /run/fiber-test/w1/w1_bus_master3/28-0000034a5b1c/temperature
wait_for 30 message_shown "Port 3: 31.5 °C / above 30 °C" || fail "fiber display: $(cat /tmp/display.out)"
wait_for 10 grep -q '"id":"node-red-[^"]*","op":"buzzer.beep","params":{"pattern":"alarm"}' /tmp/cmd.out ||
    fail "the alarm flow did not ask for the alarm: $(cat /tmp/cmd.out)"
wait_for 10 grep -q '"id":"rust-[^"]*","op":"buzzer.beep","params":{"pattern":"alarm"}' /tmp/cmd.out ||
    fail "the Rust example did not ask for the alarm: $(cat /tmp/rust.out)"
wait_for 10 grep -q '^The agent answers: .*the buzzer is not there' /tmp/rust.out || fail "the Rust example: $(cat /tmp/rust.out)"
kill "$rust_pid" "$cmd_pid" 2> /dev/null || true
wait "$rust_pid" "$cmd_pid" 2> /dev/null || true
fiber display clear

say "11. An update to a test release, and a rollback"
export FIBER_RELEASES_URL=http://127.0.0.1:8000/test/releases
FIBER_NO_REBOOT=1 fiber platform update | tee /tmp/update.out
[ "$(readlink /opt/fiber/current)" = "releases/$VERSION-update-test" ] || fail "the update did not make the test release current"
[ "$(readlink /opt/fiber/previous)" = "releases/$VERSION" ] || fail "the release before is not previous"
grep -q "^Updating from release $VERSION to $VERSION-update-test" /tmp/update.out || fail "the update did not say what it does"
status=$(fiber platform status) || fail "fiber platform status ended with $?"
grep -q "^Release  $VERSION-update-test, " <<< "$status" || fail "status does not show the test release"
agent_program() { readlink "/proc/$(systemctl show -p MainPID --value fiber-agent)/exe"; }
[ "$(agent_program)" = "/opt/fiber/releases/$VERSION-update-test/bin/fiber" ] ||
    fail "the agent does not run the new program, but $(agent_program)"
FIBER_NO_REBOOT=1 fiber platform rollback | tee /tmp/rollback.out
[ "$(readlink /opt/fiber/current)" = "releases/$VERSION" ] || fail "the rollback did not go back"
[ "$(readlink /opt/fiber/previous)" = "releases/$VERSION-update-test" ] || fail "the rollback did not keep the other release"
grep -q '^Done' /tmp/rollback.out || fail "the rollback did not apply"
[ "$(agent_program)" = "/opt/fiber/releases/$VERSION/bin/fiber" ] ||
    fail "the agent does not run the program it was rolled back to, but $(agent_program)"
update=$(fiber platform update --to "$VERSION") || fail "fiber platform update --to $VERSION ended with $?"
grep -q "is the current one already" <<< "$update" || fail "an update to the current release did something"
unset FIBER_RELEASES_URL

say "Turning the agent and the base off: the agent stops, and its last will says so"
fiber platform disable agent base
expect 10 fiber platform apply
rm /run/fiber/platform/restart-needed
! systemctl is-active --quiet fiber-agent || fail "the agent still runs"
! systemctl is-enabled --quiet fiber-agent || fail "the agent still starts with the FIBER"
! systemctl is-enabled --quiet fiber-restart.path || fail "the restart's watch still starts with the FIBER"
wait_for 10 agent_gone || fail "fiber/status does not say the agent is offline"
[ -f /etc/fiber/agent.toml ] || fail "the agent's settings are gone"
[ ! -e /etc/systemd/system/bluetooth.service.d ] || fail "Bluetooth still has the FIBER's settings"
grep -q 'bluetoothd ;' < <(systemctl show -p ExecStart --value bluetooth) || fail "Bluetooth was not read again"
systemctl is-active --quiet bluetooth || fail "Bluetooth does not run any more"
[ ! -e /etc/polkit-1/rules.d/fiber-agent.rules ] || fail "the agent still has the right for Wi-Fi"
umount /boot/firmware
kill "$simulator_pid" "$socat_pid" 2> /dev/null || true
# socat takes its links away as it ends: wait for it before the directory goes.
wait "$simulator_pid" "$socat_pid" 2> /dev/null || true
rm -r /run/systemd/system/fiber-agent.service.d
rm -rf /run/fiber-test
systemctl daemon-reload

say "Turning ChirpStack, Node-RED and Mosquitto off stops them, and keeps their settings"
fiber platform disable chirpstack node-red mosquitto
expect 0 fiber platform apply
! systemctl is-active --quiet chirpstack-sqlite || fail "ChirpStack still runs"
! systemctl is-active --quiet chirpstack-gateway-bridge || fail "the Gateway Bridge still runs"
! systemctl is-enabled --quiet chirpstack-gateway-bridge || fail "the Gateway Bridge still starts with the FIBER"
! systemctl is-active --quiet redis-server || fail "Redis still runs"
expect 0 fiber platform apply
! systemctl is-active --quiet mosquitto || fail "Mosquitto still runs"
! systemctl is-enabled --quiet mosquitto || fail "Mosquitto still starts with the FIBER"
! systemctl is-active --quiet nodered || fail "Node-RED still runs"
[ -f /etc/mosquitto/conf.d/fiber.conf ] || fail "Mosquitto's settings are gone"
[ -f /var/lib/node-red/settings.js ] || fail "Node-RED's settings are gone"

say "12. An uninstall leaves only what packages own, and data"
expect 1 fiber platform uninstall
fiber platform uninstall --yes | tee /tmp/uninstall.out
for gone in /opt/fiber /etc/fiber /var/lib/fiber /usr/local/bin/fiber /etc/systemd/system/fiber-platform-apply.service \
    /etc/systemd/system/fiber-agent.service /etc/systemd/system/fiber-restart.path; do
    [ ! -e "$gone" ] || fail "$gone is still there"
done
grep -q '^  sudo apt purge ' /tmp/uninstall.out || fail "the uninstall did not print how to purge the packages"
grep -q '^  sudo userdel fiber-agent$' /tmp/uninstall.out || fail "the uninstall did not say how to take the user fiber-agent off"
snapshot > /root/uninstalled.txt
python3 /tests/footprint-check.py /root/before.txt /root/uninstalled.txt /footprint.yaml --uninstalled ||
    fail "the uninstall left paths behind"

say "Every converge test passed"
