# The start with the lease let go: what was measured

surya-keeper's run of 2026-12-23 from main dac261c, outcome (a) (test run 20261223-145653). Numbers and the program's
own lines only; the run's folder stays on the lab machine (`~/.local/share/devlab/xiaomi-surya/start-from-memory/2026-12-23-2/`).
Times are the lab machine's clock, UTC. **Read** is from the program, the image's log or the lab machine's kernel log;
**inferred** is worked out from those.

## The way to fastboot (read)

| What | Value |
|---|---|
| program started | 14:56:53 |
| `restart2 --command bootloader` handed to its unit (`to-fastboot.txt` written; the unit acts 3 s later) | 14:57:03.9 |
| old system's USB gadget gone | 14:57:12.3 |
| fastboot on USB | 14:57:14.8, about 11 s after the script answered |
| boot id before | d75596f8-0113-442f-b78b-b777569a711d |
| dry run | `restart2: dry run: sync, then reboot(RESTART2, "bootloader")` |
| fuse's watchdog | `/dev/watchdog0` of the old system |
| root | read-only, read back |
| PMIC 0x88f before | `088f: 00` |
| PMIC 0x88f after | not kept: the program reads it again only where fastboot is not reached |

## The battery, as each side said it (read)

Old system, before: `qcom_qg 3831818`, capacity 44, lowest 3831 mV. Bootloader: `battery-voltage 3813 mV`,
`battery-soc-ok yes`, at the lease step and before the start. Floor 3700 mV.

## The start (read)

| What | Value |
|---|---|
| fastboot left | 14:57:26.7 |
| image on USB (`1d6b:0104`) | 14:57:33.5 |
| answered | 0 s after `fastboot boot` returned, 8 s after its kernel began: surya-small 7.1.0-sm7150-calls+ |
| petter | `GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog` at 5.2 s of uptime, again at 65, 125, 185 and 245 s |
| lease | taken at 8 s; written 9 times; no longer renewed from uptime 249 s |
| image stopped answering | 95 s after the renewals stopped (program); its USB gadget gone 15:03:08.4 |
| old system on USB | 15:03:20.4, 12 s later; once more gone and back at 15:03:31-32 |
| program ended, old system answering ssh | 15:04:05 |
| pstore of the old system | empty |
| image's log | two `WARNING` lines in `drivers/clk/clk.c` (1188, 1048), both also in the first run's log; no RCU stall or oops |

## Inferred

- The last renewal was near uptime 248 s (9 writes 30 s apart from 8 s), so the deadline was near 338 s. The kernel
  began near 14:57:29 by the log files' times, which puts the USB gadget's end near uptime 339 s: the petter's restart at the
  lapsed deadline.
- The second drop of the old system's gadget, 1.2 s long, is too short for a restart: the gadget set up anew.
- The image's petter opened the watchdog a few seconds before the 30 s fuse would have run out. So this run does not
  show whether the fuse stays armed in the bootloader, where a phone would wait in fastboot longer than the fuse.
