# surya's root entered from memory in a virtual machine, as the phone would enter it (a trial, not for the phone)

The `root.tar.gz` of the pack `c6120bb17c78` (`procedures/pack-root.rs`; parts core, way-back, lab/usb-access, kernel,
no-storage), sha256 `9043e789...`, 96,968,972 bytes, 264,929,280 unpacked, started twice on 2026-12-23 in qemu 11.1.2 with
Debian's cloud kernel 6.12.122: unpacked into a tmpfs of 1024 MiB and entered by `switch_root` into its own init, the
disk that holds the archive read and never mounted. It shows what Debian and the parts do, nothing of the phone.

Files: `initrd-init.sh` (the machine's own start), `storage.sh` (asked of the first start after `../2026-12-23/first.sh`),
`again.sh` (asked of the second), `first-start.txt` and `second-start.txt` (what the machine answered). The rest is the
earlier harness, `../2026-12-23/`: its `run.sh` and `initrd.sh`, and `fetched.txt` for the two Debian files. To run it, in
a folder `V` outside git: unpack the two files into `V/k/busybox-static` and `V/k/linux-image-cloud`; copy `run.sh`,
`initrd.sh`, `first.sh` and this folder's scripts into `V/s` (`initrd.sh` takes the `initrd-init.sh` beside it);
`sh V/s/initrd.sh V`; the disk is a copy of `root.tar.gz` made a multiple of 512 bytes; `V/s/first-ram.sh` holds the two
lines `. "$V/s/first.sh"` and `. "$V/s/storage.sh"`; then `V=V sh V/s/run.sh V DISK NAME V/s/first-ram.sh`.

## Read from the archive before the start

No ssh host keys, `/etc/machine-id` empty, no password hash, installed versions equal to the pack's list (126 of 126).

## What it showed

| Asked | Seen |
|---|---|
| comes up | `running`, no failed unit; settled 75.9 s after power-on, 51 s of them the unpack under emulation |
| the check of `[install.root]`, as worded | status 0 |
| `findmnt` | `/` is tmpfs; no source under `/dev/` |
| `/proc/swaps` | empty |
| the GPT generator | `systemd` says the file under `/etc` is a mask and the package's generator is masked by it |
| the PMIC watchdog | `blacklist pm8916_wdt` in `modprobe --showconfig` |
| memory | 369 MB used of 1976 MB; `/` 272 MB of 1.0 GB |
| a second start | other host keys and machine id: nothing is kept from a start in memory |

`home.mount` shows in the list of units and is `not-found`: a name something refers to, no unit file.

## Not shown

The phone's kernel, firmware, drivers and USB gadget; the push and the `switch_root` from image-install's telnet shell
(the generated init has no hand-over yet); the petter across the switch; how long the unpack takes on the phone.
