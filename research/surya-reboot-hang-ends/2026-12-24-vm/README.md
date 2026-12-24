# The hung restart rehearsed in a virtual machine: the disarm shown, the bite not (2026-12-24)

`procedures/start-root-from-memory.rs --stage hang` and `--stage hang-control`, run whole on QEMU 11.1.2 `-M virt`
(`-cpu cortex-a76 -smp 4 -m 3072`) in a private network with no way to a phone, with the stand-ins for `fastboot` and
`lpoco` of the rehearsal of 2026-12-23 (research `surya-root-start-rehearsed`). The second image (`boot-surya-root.img` d6096c40), its petter and the kernel
`proven-fd78d17954a8-1` are the phone's.

## What differs from the phone, all of it the machine's

- **The watchdog is surya's driver at surya's limit**, not a stand-in: a node on the machine's device tree
  (`qcom,apss-wdt-sm7150`, `qcom,kpss-wdt`) on a fixed clock of 32000 Hz, its registers a page of RAM at 0xfe000000,
  above what the kernel maps (`mem=3040M`), so `qcom_wdt` binds it, takes at most 32 s and the petter holds it under
  its own driver name. The node: `qemu-system-aarch64 -M virt,dumpdtb=virt.dtb ...`, then `fdtput` a `fixed-clock` and
  `watchdog@fe000000` with `reg = <0 0xfe000000 0 0x1000>`. **It cannot bite**: the writes only stay in memory, where
  QEMU's monitor reads them (`xp /5wx 0xfe000004`: RST, EN, STS, BARK, BITE).
- An e1000 card named `usb0` (one line laid over the ramdisk); no USB gadget.
- **The roots**: the proven 89b0eba624e0 (`hang-control`), and the same with the part's one file and its composition line
  added (`hang`), not a pack of the part; both without kernel modules, locales and docs, or the emulated unpack passed
  image-install's own 60 s on the busy host (load 25 to 50; two runs ended (j) so).
- Waits widened in the lab copy's `device.toml` (the image's shell, the root's sshd, the check).

## What was seen

`lines-part.txt` and `lines-control.txt`: the kernel log as the hook's own sender carried it (the image's sender is
killed at `Sending SIGTERM`, before systemd-shutdown opens the watchdog). `registers-*.txt`: the run second at which
the watchdog's registers changed. `hang-part.txt`, `hang-control.txt`: the stage's own verdict.

- **Without the part**: after the final kill systemd-shutdown opens `qcom_wdt`, says `Failed to set watchdog hardware
  timeout to 10min: Invalid argument`, and EN goes to 0: **disarmed**. The hook's 60 s ran out and the machine
  restarted 62 s after the hook began.
- **With the part**: `Watchdog running with a hardware timeout of 30s.`, EN stays 1 with BITE 0xea600 (30 s), and the
  watchdog is left running (`watchdog did not stop!`) when the hook begins. Nothing here bites, so the sleep ran out and
  the stage said the part did not hold: what it must say of a restart no watchdog ended.
- The petter's own watchdog holds the same registers at 30 s before systemd takes it: the registers alone do not tell
  the two apart, systemd's line does.

Not shown: the bite, the real watchdog's timer, the USB gadget leaving the bus, the phone's speed.
