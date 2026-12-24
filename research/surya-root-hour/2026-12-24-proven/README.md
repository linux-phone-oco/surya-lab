# proven/1 on the corrected root: three starts that agree, one of them an hour, and the lapse

surya-keeper's runs of 2026-12-24, set `858939dabcc5`, root.tar.gz `71388a07`, boot image `d6096c40`, kernel
`int/surya/proven/fd78d17954a8/1` (7.1.0-sm7150-proven-1), under a go of 03:03 CET. The run folders
(`2026-12-24-6` to `-9`) stay on the lab machine. All four ended (a) with no sector written.

| Run | Checkout | Report | pass / known / not measured / fail |
|---|---|---|---|
| 1, start | 66f2aa9 | 20261224-020640 | 41 / 3 / 16 / 0 |
| 2, start | e90a4e6 | 20261224-021500 | 41 / 3 / 16 / 0 |
| 3, the hour, start | e90a4e6 | 20261224-021928 | 41 / 3 / 16 / 0 |
| 3, the hour, end | e90a4e6 | 20261224-032008 | 41 / 3 / 16 / 0 |
| 4, the lapse | e90a4e6 | 20261224-032431 | 41 / 3 / 16 / 0 |

Between 66f2aa9 and e90a4e6 (#621) neither a declared value nor the start program changed. From run 3 on main had
moved and the clone was held at e90a4e6, the program run with `SHARED_CLONE_OK=1`.

**The part `stays-as-built`**, unproven in the declared composition, was shown by run 20261224-020640 and held in every
run after it: `root-stays-as-built` pass, "active timers beyond the health check's and systemd's /tmp cleaning: none".
Also new against the root before: `sshd-takes-no-password` pass ("passwordauthentication no,
kbdinteractiveauthentication no, permitrootlogin without-password") and `piece-package-lpoco-health` pass, 0.65.6,
where `piece-packages` was not measured (apk).

**compare-starts** (`compare-starts.txt`): runs 1 to 3 agree.

**The hour** (`held.txt`, 61 notes; start / middle / end): uptime 148 / 1971 / 3763 s; memory noted 5135176 / 5132464 /
5132024 kB; hottest zone 37.0 / 37.0 / 37.1 C; battery 29.1 / 29.9 / 30.2 C, 95 / 97 / 98 %, 4.351 / 4.363 / 4.383 V,
charging. Highest 37.2 C (pm6150) at 3278 s. No line of the end's health differs from its start's. A password login
was refused to root and to a made-up user, `Permission denied (publickey)` (`logins.txt`, addresses taken out); the
key worked throughout. After 200 s of uptime only systemd's /tmp cleaning started by itself (909 s), and the end's
health check, which the run asks for. From 03:28 to 03:31, inside the hour, the lab machine ran agents on half its
cores; no line shows an effect.

**The lapse** (`petter-lapse.txt`): the petter fell back 115.4 s after the last lease write ("the lease lapsed at 244 s
with no renewal"); the old system's kernel about 125 s after it (inferred from its uptime against the lab clock).

**Kernel log, error and above**: 75, 77, 950 (the hour) and 98 lines; in run 2 one kind not seen in run 1,
`Bluetooth: hci: Frame reassembly failed`, not seen in the hour's log. Against the root before, the kinds
`pam_env: Unable to open env file` and `systemd-networkd-wait-online: Timeout` are gone.

Not shown: sound and calls, which no check on Debian covers; the watchdog's bite.
