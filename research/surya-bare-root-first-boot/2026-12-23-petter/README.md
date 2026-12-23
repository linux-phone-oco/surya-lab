# lpoco-lease-petter v0.1.0 and restart2 on emulated machines

The released binaries (sha256 in device.toml `[procedures.surya-pack-small-image]`), 2026-12-23. No phone. Each boot
is one ignored test of `procedures/steps/src/petter_emulated.rs`, which speaks to the image's telnet shell with this
repository's own reader (`petter.rs`) and lease keeper (osfact 0.48.0); the `.txt` files are what the tests printed,
the petter's kernel-log lines among them.

- `run-surya.sh`, `setup-surya`: our kernel 7.1.0-sm7150-calls+ and the small ramdisk on QEMU 10.0.13 `virt` (Debian
  trixie): no watchdog there, so only the unguarded way and restart2.
- `prepare.sh`, `run-imx.sh`, `setup-imx`: Debian's `linux-image-6.12.122+deb13-arm64` (deb sha256 38ed37c6...6911)
  on QEMU's `imx8mp-evk`, whose watchdog `imx2-wdt` sysfs names (`30280000.watchdog`, no space): the guarded way.
  Debian's kernel has `CONFIG_WATCHDOG_SYSFS`, surya's has not.

| Run | What was seen |
|---|---|
| `unguarded-short`, `unguarded-180`, `unguarded-from-the-image` | UNGUARDED as the contract has it; a lease not read (renewed three times in the 180 s run, written once in the short ones); restart at 125 s and 181 s of uptime (window 125 and 180, beat 2 s); a second kernel start on the serial line |
| `held` | GUARDED with its three fields; held 184 s past its window by the lease; let go, restart at the last deadline |
| `toofar` | a deadline 200 s ahead against `--lease-ahead 120` refused, restart at the window, "no lease was taken" |
| `hard` | renewed all along, restart at the hard limit |
| `wrong` | `--watchdog-driver qcom_wdt` on imx2: UNGUARDED with why, no handle on the node, the petter killed at once, no restart for 150 s |
| `kill` | the petter killed while holding: `watchdog: watchdog0: watchdog did not stop!`, and the emulated watchdog ended the machine within 74 s of the kill (its time: 60 s) |
| `restart2` | `restart2 --command bootloader` restarts the machine at once; the word means nothing there |

Emulated only: no phone's watchdog, its driver's time, or its bite is shown by any of it.

The petter the runs used: sha256 9f8bacebc59466122eec47c5459dded4ee4d4c0b8bf07d70dd538a67c4fab894, taken of the copy
`prepare.sh` installs; restart2 the file packed into the image, sha256 as in device.toml.

Not tried of the petter's contract: a watchdog that turns up after the start (UNGUARDED, then GUARDED), `--root`, a
lease path that is no regular file, a line missing a required option. Printed by the tests but not asserted by them:
no handle on the node, `watchdog did not stop!`, the watchdog's 60 s, the count of lease writes.
