# What surya's Debian root must show when it first starts, in a virtual machine

Step 4 and the second half of step 7 of docs' research `surya-on-debian`: read this before a start, and mark each line from what the
root itself says. Written 2026-12-23, before any start; the first one was the same day (below). The machine is qemu's, with Debian's own arm64 kernel: it shows
what Debian adds, not surya's kernel, firmware or drivers.

The root: trixie as of `snapshot.debian.org` 20261218T000000Z, the day osfact's trial roots were built from (docs research
`osfact-debian-root-built-without-docker`); from testing (`forky`) only `tqftpserv` 1.3-1, `iio-sensor-proxy` 3.9-1, `libssc2` 0.4.4-2.1 and
`rmtfs` 1.3-1. Surya's packages and files as [README.md](README.md) and [../rootfs/README.md](../rootfs/README.md) say.

## Before it starts, read from the image

| Must hold | Why |
|---|---|
| no `/etc/ssh/ssh_host_*` | Debian makes them when `openssh-server` is installed, so a packed root would carry the same keys to every phone |
| `/etc/machine-id` empty | the same reason |
| no password hash that lets anyone in; the lab's public key in place | login is by key |
| `qbootctl`, `NetworkManager-wait-online` off, `qrtr-tools` not there | rootfs/README.md says why |
| package versions equal the pinned list | the root is the one that was built |
| the firmware package only in images kept on the lab machine | it may not be passed on, so a root on CI goes without it |

## The first start

| Must show | Read by |
|---|---|
| it comes up by itself, and by when | `systemctl is-system-running --wait`: `running`, or `degraded` with every failed unit in the list below |
| host keys made now | `sshd-keygen.service` ran before `ssh.service`; the three key files are dated this start |
| login by the lab's key works; by password it is refused | ssh from outside, both tried |
| our units | `surya-call-uplink`: active. `surya-audio-heal`: ended well, saying `no adsp remoteproc`. `hexagonrpcd-adsp-sensorspd`: skipped, its device is absent, **not failed** |
| Debian's units with our setting | `q6voiced` was started with `hw:0,6` |
| the sensor files' writable copy | `/var/lib/hexagonrpcd-sensors` is there, owned by `fastrpc` (only with the firmware package) |
| the cable | `usb0` is 172.16.44.1 and the lab machine gets its address: after how many seconds each. NetworkManager lists `usb0` as unmanaged; `systemd-networkd-wait-online` holds nothing |
| the way-back settings | `kernel.panic` 5, `kernel.panic_on_rcu_stall` 1 |
| the health report is written | by the one command `lpoco-health` over ssh, once the root has come up (nothing schedules it yet: item `surya-health-scheduled`); `/var/lib/lpoco-health/latest.jsonl`. A part the root has not says `skip`; what the root should have can fail |
| nothing can write the boot partition | the command line holds no `mobile.model=`, and `osfact verify --root` finds our empty `zz-qcom-bootimg` |

Units that fail in the machine, seen at both starts: `tqftpserv`, because Debian's cloud kernel has no QRTR at all (so nothing of the modem's
services is tested there), and `qcom-modem-setup` (waits 45 s for a modem). `rmtfs` stays inactive (its memory device is absent) and
`q6voiced` runs. Any other failed unit is a finding.

## Seen so far

### The lab's own trial root (2026-12-23)

Packed by `procedures/pack-root.rs` from `parts/`: core, way-back, lab/usb-access - **a trial, not for the phone**, which
carries the health check from its start. Line by line in research
`surya-bare-root-packed/2026-12-23`. It came up `running` with no failed unit, its keys and machine id were made at the
first start and kept at the second, two copies side by side differed, the key let in and a password did not, `usb0` was
172.16.44.1 and the lab machine had its address 23 s after power-on (17 s at the second start), the way-back settings
held, nothing could write the boot partition. Not in this root, so not asked: our units, `q6voiced`, the sensor copy,
NetworkManager, the empty `zz-qcom-bootimg`. The health report came from the package and the lab's files put in by hand
after the start, and does **not** hold: 35 of 82 say `fail` for hardware the machine has not, and the service ends
failed. The root needed `udev` named: osfact's Debian does not carry it.

### The lab's trial root entered from memory (2026-12-23, pack `c6120bb17c78`)

`root.tar.gz` unpacked into a tmpfs and entered by `switch_root`, as the phone will take it; parts core, way-back,
lab/usb-access, kernel, no-storage - **a trial, not for the phone**: no health check. Research
`surya-root-enters-ram`. The second start here is a new machine from the same archive: in memory there is no same disk.

| Line | Mark |
|---|---|
| no ssh host keys in the image | holds |
| machine-id empty | holds |
| no password hash; the lab's key in place | holds |
| `qbootctl`, `NetworkManager-wait-online` off, `qrtr-tools` not there | holds: none of the three packages is in this root |
| versions equal the pinned list | holds, 126 of 126 |
| the firmware package only on the lab machine | not in this root |
| comes up by itself | holds: `running`, no failed unit, 75.9 s after power-on (51 s of them the unpack, emulated) |
| host keys made now | holds |
| the key lets in, a password does not | holds |
| our units | not in this root |
| `q6voiced` with `hw:0,6` | not in this root |
| the sensor files' copy | not in this root |
| the cable | holds: `usb0` 172.16.44.1, the lab machine's address after 72.8 s (second start 126.1 s, a busier host); wait-online masked; NetworkManager not in this root |
| the way-back settings | holds: `kernel.panic` 5, `kernel.panic_on_rcu_stall` 1 |
| the health report is written | **not asked**: no health check in this root |
| nothing can write the boot partition | holds: no `mobile.model=`; our empty `zz-qcom-bootimg`; no `qcom-phone-utils`, no `mkbootimg` |
| two copies differ | holds for two starts: other host keys and machine id |

Also asked, since nothing of the storage may be touched: `findmnt` has no source under `/dev/`, `/proc/swaps` is empty,
the GPT generator is masked, `pm8916_wdt` is blacklisted.

### The trial roots of osfact's builder

Twice on 2026-12-23, roots osfact packed from trial parts carrying our files (docs research
`debian-root-first-start-in-a-virtual-machine`). In the second, the whole root with our two packages, every line of this page held but one, and of the
two lists below too: the health report says `fail` for hardware the machine has not (docs item
`lpoco-health-says-skip-for-hardware-a-machine-has-not`). The host keys needed a fix in osfact, on its way to a release. The lab machine's address
came 24.6 s after power-on, under emulation.

Not shown by any virtual start: the modem's services, a real USB gadget, the cable while Wi-Fi is being joined, and everything of the phone.

Missing for a real root: osfact takes no package that is only a file on the lab machine (docs item
`osfact-takes-a-package-the-lab-keeps-to-itself`). The trial's root names 127.0.0.1 as a source, so it is not to be used on a phone.

## The second start, same disk

The same host keys and machine id; the same units; a second health report beside the first. A file put by hand in
`/var/lib/hexagonrpcd-sensors/sensors/persist/registry/registry` is still there.

## Two copies of one image

Started side by side, their host keys and machine ids differ.
