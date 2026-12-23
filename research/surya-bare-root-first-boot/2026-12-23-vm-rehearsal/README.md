# The root's start rehearsed with the files that go to the phone (2026-12-23)

`procedures/start-root-from-memory.rs`, run whole in a virtual machine with the released image-install 0.1.0 and exactly
the phone's files: `boot-surya-root.img` d1b32c25e960de0612efffe6ae7ed54f79a1c5b54b8633a257e87fe0448e9bd9 (its ramdisk
booted as it is, with its petter lpoco-lease-petter 9f8bacebc59466122eec47c5459dded4ee4d4c0b8bf07d70dd538a67c4fab894),
`root.tar.gz` 7f90ec9c029238921a55cfebbe93d1a99e5a7b8483e5fb9170c648c8c01348e2 (set 0efddbdceda9), surya's kernel.
`prep.sh LAB-WORKTREE` makes the lab copy and the overlay, `run.sh NAME program|lapse` runs it.

## What differs from the phone, all of it the machine's

- an e1000 card named `usb0` and a PCI serial port as `/dev/watchdog0` under the driver name `qcom_wdt`
  (`petter-wrapper`, laid over the ramdisk; it then starts the released petter); QEMU 11.1.2 `-M virt`,
  `-cpu cortex-a76 -smp 4`, emulated, under `nice -n 19 ionice -c 3` on a machine its owner was using (load 10 to 50);
- `bin/fastboot` and `bin/lpoco` stand in for the bootloader, the phone's lease and the old system;
- waits widened in the lab copy's `device.toml`, so in the plan: the image's shell 240 s (60: no USB controller, the
  init waits 60 s for one), the root's sshd 200 s (90), the check 280 s (180). The lease, the push's wait and every
  other value are the phone's.

## What was seen

- **The program, whole** (`outcome.txt`, `root.txt`, `health.txt`): the files accepted, the push after GUARDED and the
  log's reader, unpacked in 35 s of the run, handed over, systemd `running` with no failed unit, nothing from `/dev`
  mounted, no swap, the petter's last word GUARDED, the health check run and its report kept, the root restarted by
  command, the old system (stand-in) back. It ends **(n)**, not (a), only because the health check ends 1.
- **The health check's fails**, all of hardware the machine lacks: panel, backlight, vibrator, NFC, USB role and
  gadget, the console on `ttyMSM0`, the PMIC, the buttons, the RTC, battery, charger, thermal zones, ramoops, the
  SoC's watchdog; with the three known gaps (fingerprint, both cameras), which the check counts apart. Passing:
  the wake lock and its service, storage untouched, no failed units.
- **The lease let lapse** (`lapse-console.txt`, image-install alone, `after = "stay"`, the same plan): the root entered,
  nothing renewed it any more, and the petter restarted the machine at 220 s of its uptime ("the lease lapsed at
  219 s with no renewal"), the hand-over having been asked at 108 s: the deadline reached 111 s past it.
- **One run ended (j)** before these: with `-cpu max` (pointer authentication emulated) on the busy host the unpack
  line did not end in image-install's own 60 s, which no setting widens; the machine was still unpacking. A host-side
  timing: the phone unpacks in 3 s (research `surya-unpack-time`).

Not shown: the USB gadget, the real watchdog, `restart2`, the bootloader, the phone's speed, any health line on the phone.
