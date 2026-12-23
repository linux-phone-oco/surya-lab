# surya's Debian root started from memory, the first time: what was measured

surya-keeper's run of 2026-12-23 from main ac83a71, `procedures/start-root-from-memory.rs`, outcome (a), all 9 steps
passed (test run 20261223-195612). Files: boot.img `d1b32c25`, root.tar.gz `7f90ec9c` (pack `0efddbdceda9`). One run.
The go was opened by the lane coordinator (given to the keeper as "2026-12-23 21:00 CET, for this one run"; the program
took the lease at 20:56:11 CET by the lab machine's clock). It is used. The run's folder stays on the lab machine
(`~/.local/share/devlab/xiaomi-surya/start-root-from-memory/2026-12-23/`); here are numbers, the program's own lines
and `health.txt` as the phone wrote it. **Read** is from those files; **inferred** is worked out from them.

## Times (lab machine's clock, CET)

The install log and the kernel log carry their own clocks; they are placed on the lab's by the file's time and the
ssh sessions seen in both, so a second or two either way (inferred).

| What | Time | From |
|---|---|---|
| lease taken, program running | 20:56:11 | read |
| `restart2` handed over to its unit (`to-fastboot.txt`) | 20:56:20 | read |
| old system's USB gone, fastboot on USB | 20:56:27.4, 20:56:29.8 | read |
| fastboot left (`fastboot boot`) | 20:56:38.1 | read |
| the image's gadget on USB, the image answering | 20:56:44.3, about 20:56:46.5 | read, inferred |
| push of root.tar.gz (97430387 bytes, 3.4 s), sum checked | about 20:56:47-52 | read |
| unpack into tmpfs (3.3 s) | about 20:56:52-55 | read |
| hand-over asked; `switch_root` said in the kernel log at uptime 16.87 s | about 20:56:55; 20:56:56 | read |
| systemd's first line (uptime 20.14 s) | about 20:56:59.5 | read |
| sshd listening (uptime 24.07 s); it answered the program (9 s after the hand-over was asked) | about 20:57:03.5; 20:57:05 | read |
| `systemctl is-system-running --wait`: `running`; startup 3.97 s of userspace | 20:57:05 | read |
| first lease write in the root | between uptime 26 and 27 s | inferred: no line names it |
| health check's report line (uptime 29.8 s), about 3 s after it was started | about 20:57:09 | read, inferred |
| the program's look that fetched the report (one 20 s wait after the start) | about 20:57:27 | read |
| restart asked (uptime 47.6 s); kernel's last words (49.8 s); gadget gone | 20:57:27; 20:57:29.6 | read |
| old system's USB back; once more gone and back | 20:57:41.3; 20:57:52.6-53.8 | read |
| old system answering ssh, program ended | 20:57:56 | read |

## The petter, the cable and the log across the hand-over (read)

- Petter: `GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog` at uptime 4.71 s; lease taken at 8 s, held until 121 s;
  `entered the root` at 12.73 s. In the root its last word is still that `GUARDED` line (root.txt, uptime 26 s).
  No later petter line.
- USB: the host saw one gadget from 20:56:44 to 20:57:29, so it stayed through `switch_root`. In the root,
  `systemd-networkd` found `usb0` up with carrier at 22.1 s and ssh ran over it.
- The kernel log stream went on after the switch, up to `systemd-shutdown: Syncing filesystems` at 49.8 s.

## Battery, as each side said it (read)

Old system before: `qcom_qg 4000568`, capacity 61, lowest 4000 mV. Bootloader: `battery-voltage 3980 mV`,
`battery-soc-ok yes`. The root (health): capacity 61 %, status `Unknown`; `pm8150b-charger=1`. The program's closing
lines repeat the two readings from before; the old system's battery was not read after the run.

## The root against debian/first-start.md

| Line | Seen |
|---|---|
| comes up by itself | holds: `running`, no failed unit |
| host keys made now | `sshd-keygen.service` finished before sshd listened; three key files (root.txt) |
| the key lets in; a password does not | key: holds. A password was not tried (root.txt: no password hash that lets in) |
| the way-back settings | holds: `panic=5 1` |
| nothing under `/dev` mounted, no swap | holds |
| nothing can write the boot partition | the command line holds no `mobile.model=` |
| the cable | `usb0` answered at 172.16.44.1; the lab machine's address was not timed |
| the health report is written | holds |
| our units, `q6voiced`, the sensor copy, NetworkManager | not in this root, not asked |

Every line of root.txt is as wanted: `state=running`, `failed=` empty, `dev=` empty, `swaps=0`, `panic=5 1`, `keys=3`,
`passwords=` empty, `petter=` GUARDED, `up=26`, and the whole file arrived (`@whole`).

## The health report, sorted

`healthy: 35 pass, 3 in known gaps, 18 not measured, 0 fail [conditions: no-network]` (health.txt).

| Line | Sort |
|---|---|
| `reader-exposed` fail: 0 readers; `image-sensor` rear and front fail: 0 bound | the phone's true lack (no driver), declared in device.toml `[health] gaps` |
| `sound-card`, `wifi-interface`, `modem-seen`, `bt-controller`, `touch-device`, `jack-detector`, `motion-and-light`, `sim-ready`, `mobile-data`, `remoteprocs` skip | not carried on purpose: declared absent; this root has no firmware package (the log says adsp, cdsp, touch, GPU, IPA and Bluetooth firmware not found) |
| `default-output` skip (no graphical session), `composed-base`, `root-fills-its-partition` (`/` is tmpfs) skip | not carried on purpose |
| `soc-sleeps`, `suspend-irq-quiet` skip | not measured: no suspend this boot; no threshold declared |
| `piece-packages` skip, and `piece-package-lpoco-health` pass saying `lpoco-health missing` | a check that asks wrongly here: it asks apk only; the package is installed by dpkg (the pack's verify.txt). Item `surya-pieces-on-debian` |
| `console-readable` skip: no `modetest` | the check needs a tool the root does not carry; whether it should is not known |
| `test-layer-quiet` skip: no shell seen | as on any start without a shell |
| `rtc-alarm-present` pass, RTC year 1970; every stamp says 2026-04-13T19:38:11 | the root has no time source: systemd set its built-in epoch. Item `surya-root-clock` |

The filed copy (`tests/results/20261223-195612.jsonl`) is health.txt with `run` and `at` set to the lab machine's time of
the program's start, as the root's clock is wrong, and one line added by the keeper for the start itself
(`debian-root-from-memory`).

## The proof: linux-runs

`linux-runs` passed in the root: kernel 7.1.0-sm7150-calls+, up 28 s. By itself that line passes on any running Linux,
the old system too. That it ran in the Debian root is shown by the rest of the same report and run: `/` is tmpfs, nothing
is mounted from `/dev`, systemd 257.13-1~deb13u1 in the kernel log, another boot id than the old system's.

## Inferred, not shown

- A lapsed lease bringing this root back: not tried here (the root was restarted by command).
- The petter still pets after the switch: no line says so after 12.7 s; the run ended at 49.8 s, inside the image's
  180 s window, so it would not show a petter that stopped.
- How the root behaves past 180 s of uptime.
