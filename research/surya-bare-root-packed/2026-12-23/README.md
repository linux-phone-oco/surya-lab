# surya's first Debian root starts in a virtual machine (a trial, not for the phone)

The root packed by `procedures/pack-root.rs` from this lab's `parts/` (core, way-back, lab/usb-access), `rootfs.img`
`38f2832a506b9c93...`, 124 packages of Debian's snapshot 20261218T000000Z, started in qemu 11.1.2 with Debian's cloud
kernel 6.12.122: first start, second start of the same disk, two copies side by side. It answers
`debian/first-start.md`. It is not the root for the phone: that one carries the health check from its start.

Files: `run.sh VM DISK NAME COMMANDS` (the start; a private network whose other end plays the lab machine, no root),
`initrd.sh` and `initrd-init.sh` (the machine's own initramfs; it names the network card `usb0` in `/run`, so the root
is as packed), `first.sh`, `after.sh`, `health.sh`, `second.sh`, `side.sh` (what was asked), `*.txt` (what the machine
answered), `fetched.txt` (the two Debian files fetched for the machine, with their sha256). The host's own
`mkinitcpio-busybox` gave the DHCP client; nothing was installed.

## Read from the image before the start

| Must hold | Seen |
|---|---|
| no ssh host keys | none |
| `/etc/machine-id` empty | empty |
| no password hash; the lab's key | none; surya's test-image key |
| `qbootctl`, `NetworkManager-wait-online` off, no `qrtr-tools` | none of the three packages is in this root; `systemd-networkd-wait-online` is masked |
| versions equal the pinned list | the image's dpkg status equals `packages`, 124 of 124 |
| the firmware package only on the lab machine | not in this root |

## The first start

| Must show | Seen |
|---|---|
| comes up by itself | `running`, no failed unit, settled 31.7 s after power-on (emulation) |
| host keys made now | yes: `sshd-keygen` before `ssh`, three keys dated this start |
| key lets in, password does not | yes; `Permission denied (publickey,password)`, no account has a password (sshd still offers password login, Debian's default) |
| our units, Debian's with our setting, the sensor copy | not in this root |
| the cable | `usb0` 172.16.44.1; the lab machine's address after 23.3 s (second start 17.5 s), ssh after 30.7 s; nothing waits for online (`systemd-networkd-wait-online` masked); NetworkManager not in this root |
| way-back settings | `kernel.panic` 5, `kernel.panic_on_rcu_stall` 1 |
| health report written; what needs the phone says not measured | only with the package and `parts/lab/health.toml`'s files put in by hand after the start: written, 30 pass, 35 **fail**, 17 skip - **does not hold** (docs item `lpoco-health-says-skip-for-hardware-a-machine-has-not`), and for the fails `lpoco-health.service` ends failed, so the system reads `degraded` once it has run |
| nothing can write the boot partition | no `mobile.model=`, no `mkbootimg`, no `qcom-phone-utils`, `postinst.d` empty; the empty `zz-qcom-bootimg` is the `calls` part's, not in this root |

## The second start, and two copies

Same host keys and machine id, `sshd-keygen` did not run again, the same units, a second health report beside the first
(timer). Two copies started side by side have different keys and machine ids.

## Found on the way

A root of osfact's `distributions/debian` (0.54.0) has no `udev`: the first pack, without it, gave no device units (the
serial getty timed out), ignored `.link` files and could not load `libkmod`; the machine got no address, as the card
kept its name. `parts/core.toml` names `udev` until osfact's Debian carries it.
