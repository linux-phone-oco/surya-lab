# hung-restart-ends on the proven root with touch: three starts that agree, and a restart hung on purpose, with and without the part

surya-keeper's runs of 2026-12-24 and -25, set `2e16307be842`, root.tar.gz `55876ea3`, boot image `d6096c40` (unchanged),
kernel `int/surya/proven/fd78d17954a8/1`, checkout 202b1eb. The run folders (`2026-12-25` to `2026-12-25-5`) stay on the
lab machine. All five ended (a) with no sector written.

| Run | Report | pass / known / not measured / fail |
|---|---|---|
| 1, plain | 20261224-231328 | 49 / 3 / 14 / 0 |
| 2, the hour, start | 20261224-231728 | 49 / 3 / 14 / 0 |
| 2, the hour, end | (`health-hour-end.txt`) | 49 / 3 / 14 / 0 (counted from its lines) |
| 3, plain | 20261225-031449 | 49 / 3 / 14 / 0 |
| 4, `--stage hang`, with the part | 20261225-031906 | 49 / 3 / 14 / 0 |
| 5, `--stage hang-control`, the proven root a98105694984 | 20261225-032342 | 47 / 3 / 14 / 0 |

Against touch's reports, `hung-restart-ends` ("systemd gives the watchdog of a restart: 30s") and its piece-file line are
new and pass; `compare-starts.txt` holds the program's words.

The hangs: a hook put into the running root holds its restart for 60 s.
- With the part (`hang-with-part.txt`): systemd holds the watchdog at 30 s, the watchdog's pretimeout comes 28.3 s after
  the hook began, the phone goes 29 s after it, the line "the sleep is over" never comes.
- Without it (`hang-control.txt`): "Failed to set watchdog hardware timeout to 10min", the sleep runs out at 60 s and the
  phone goes 63 s after the hook began.

The hour was held 3614 s, password logins refused, 61 notes. Memory 5102328 kB at its start, 5105128 kB at its end;
hottest zone without the PMIC's constant 37.4 C at most; battery 30.3 C at most. One of the two read-only looks asked
during the hold was taken (at 458 s of uptime: load 0.00 0.01 0.00); the second was missed while the session was paused.
