# What surya's first small image holds

The image of [first-start-from-memory.md](first-start-from-memory.md), said whole, so that it can be packed as soon as osfact makes a boot
image without a root (its landing 3). It starts Linux, answers over USB, keeps itself alive only while the lab machine asks for it, and
restarts. It mounts nothing and writes nothing. Written 2026-12-23; nothing here has started on the phone.

## The boot image

| Part | Value | Where it is from |
|---|---|---|
| format | Android, header version 0, page 4096, base 0; kernel `0x8000`, ramdisk `0x1000000`, tags `0x100` | the header of the U-Boot image the phone starts today, read from its own `boot` |
| kernel | `Image.gz` 6375f99d, 12.4 MB (29.9 MB unpacked) | `~/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/`, research `surya-kernel-topics-built` |
| device tree | the Huaxing one, ed6fce64, appended to the kernel; it carries `qcom,msm-id` 0x16d and `qcom,board-id` 0x22, by which the bootloader takes it | the same folder |
| command line | `clk_ignore_unused panic=5 sysctl.kernel.panic_on_rcu_stall=1 ignore_loglevel` | walleye's, and surya's own hang (research `2026-11-18-resume-stall-how-it-stands`) |
| signature footer | none | the phone's `vbmeta` has verification switched off (flags 3) |

Two things that stop a mainline kernel on other phones are out of the way, read from the phone's own partitions (read-off 2026-12-23):
`dtbo` is empty, every byte zero, so nothing is laid over our device tree; `vbmeta` asks for no check.

## The ramdisk

| In it | Why |
|---|---|
| busybox, static, arm64 | the shell and the small tools |
| `qcom-wdt.ko` | loaded **first**: until then nothing watches the start |
| `libcomposite.ko`, `u_ether.ko`, `usb_f_ncm.ko` | the network over USB; NCM, because the old system's ramdisk raises just that with this kernel on this phone |
| `u_serial.ko`, `usb_f_acm.ko` | a serial line beside it: the words of the start, if the network does not come |
| `lpoco-lease-petter`, and the tool that restarts with a word (`bootloader`) | lab-tools' shared parts, made from walleye's; bounds in first-start-from-memory.md |
| `init` | the order below |

The modules are the ones built with the kernel (`modules.tgz` in the same folder), unpacked from `.zst`. **Nothing else of the USB path is a
module:** the controller, both PHYs, clocks, regulators, interconnect and the role switch are built in. No firmware is in it: display and touch are
built in too and may complain of theirs; that is no finding. The storage driver is built in as well, so the partitions show in `/dev`: `init` has no
line that mounts or opens one.

## What init does, in this order

1. `/proc`, `/sys`, `/dev`, and a first line to the kernel log, which the phone keeps over a restart (ramoops, `0x9d800000`).
2. `qcom-wdt`, then the petter with its window and `--watchdog /dev/watchdog0`; it logs which watchdog it holds. If the watchdog is missing it says so,
   and the start still ends by its window.
3. The gadget: its own USB name and serial, **not** the old system's (`18d1:d001`, `postmarketOS`), so the lab machine sees which one is there.
4. The network, at **172.16.44.1**. Not 172.16.42.1: the old system answers there, and a phone that fell back must never look like a start that worked.
   It gives the lab machine its address.
5. A shell on the network, open to the cable only; it says the kernel's release, the image's name and the seconds since the start.

Every step says its number in the log, as walleye's does, so that a start that stops says where.

## What the run reads

- from the image: that it answered, after how many seconds, the release `7.1.0-sm7150-calls+`, the watchdog's name and time, the kernel's
  complaints, and the time until step 2, the only stretch nothing watches
- after the restart, from the old system: the last start's words in `/sys/fs/pstore`, also when the image never answered

## What must be there before it is packed

| Needed | Whose | State |
|---|---|---|
| a boot image without a root, from a declaration | osfact, landing 3 | not landed |
| the petter and the restart tool, released | lab-tools (docs' items `lease-petter-shared`, `reboot-to-a-word-shared`); surya does not build walleye's meanwhile | agreed 2026-12-23, not released |
| an `init` made from a declaration (`lpoco-bringup initramfs init`), or ours by hand | lab-tools; walleye's research `walleye-generated-init-gaps` names what it lacks | to be looked at when the petter is there |
| a run that knows both addresses and asks product and serial first | surya | not begun |

It can be checked without the phone: the ramdisk under an emulated machine as far as the petter's restart, the header against the table above, and
two packings with equal bytes.
