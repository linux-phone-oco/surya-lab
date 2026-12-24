# A lapsed lease ends the Debian root: the old system comes back by itself

surya-keeper's run of 2026-12-24, `start-root-from-memory.rs --stage lapse`, outcome (a), set `f83094bc77fd`, under a
go of 02:13 CET for this one run. The run folder `2026-12-24-5` stays on the lab machine; `petter.txt` is the petter's
lines from the kernel log, `health.txt` the report as the phone wrote it (20261224-011519).

| From the last lease write (root uptime 148.3 s) to | s | How known |
|---|---|---|
| the petter falls back ("the lease lapsed at 263 s with no renewal") | 116.6 | measured, the kernel log's stamps (264.9) |
| the old system's kernel | about 126 (±2) | inferred: its `/proc/uptime` (57.48) against the lab clock, the root's uptime tied to it by the gadget leaving |

Health: 38 pass, 3 known gaps, 17 not measured, 0 fail, no outcome differs from 20261223-235545. No sector written.
Kernel log at error and above: 115 lines against 89, repeats of known kinds, no new kind.

It proves nothing about the root to be written: its sshd still offers passwords (`surya-root-keys-only`), and the new
root is a new sum.
