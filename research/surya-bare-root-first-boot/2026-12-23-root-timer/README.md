# surya's Debian root from memory, the run with the timer: what was measured

surya-keeper's run of 2026-12-23 from main 2b6f28b, `procedures/start-root-from-memory.rs`, outcome (a), all 9 steps
passed (test run 20261223-210618). Set `2b73dc6f4951`, root.tar.gz `08f53e9d`, boot image `d1b32c25`. The go was
opened by the lane coordinator at 22:06 CET for this one run; it is used. The run's folder stays on the lab machine;
here are numbers and `health.txt` as the phone wrote it.

- **Timer**: `lpoco-health.timer` started at uptime 22.3 s and started the check itself at 121.2 s; finished at
  125.1 s. The start program started none.
- **Report**: 37 pass, 3 known gaps, 18 not measured, 0 fail. Against the first run (20261223-195612) no outcome
  changed; two lines are new, both pass: `clock-measured` and its piece file `clock-rests-on.sh`.
- **Clock**: moved by 21950793 s (1776109091 to 1798059884); `clock-measured`: "measured: set from the lab machine
  at 2026-12-23T21:04:44Z".
- **Storage**: `written.txt` names no device; `storage-untouched`: "mounted from /dev: none; swap: none; 81 block
  devices: none written, all read-only".
- **Kernel log**: no new line from the read-only rule. `dpkg-db-backup` and `e2scrub_all` ran, which the first run
  did not show (inferred: the clock's jump made their daily timers due).
