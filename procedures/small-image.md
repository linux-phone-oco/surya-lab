# What surya's first small image holds

The image of [first-start-from-memory.md](first-start-from-memory.md), said whole. It starts Linux, answers over USB, keeps itself alive only
while the lab machine asks for it, and restarts. It mounts nothing and writes nothing. It is packed by `rust-script --force
procedures/pack-small-image.rs` (the released tools read through a link kept out of git: `ln -s ~/.local/share/devlab/xiaomi-surya/tools
build/tools`) as `boot-surya-small.img`, whose sha256 is device.toml's `image_sha256`. Written 2026-12-23; nothing here has started on
the phone.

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
| busybox, static, arm64 (`[static_builds.busybox]`) | the shell and the small tools |
| `qcom-wdt.ko` | loaded **first**: until then nothing watches the start |
| `libcomposite.ko`, `u_ether.ko`, `usb_f_ecm.ko` | the network over USB. ECM, the one network lab-tools' init raises; the old system's ramdisk raises NCM with this kernel, so **ECM is not seen on surya yet** |
| `u_serial.ko`, `usb_f_acm.ko` | a serial line beside it: the words of the start, if the network does not come |
| `lpoco-lease-petter` and `restart2` (restart with the word `bootloader`), in `/bin` | lab-tools' releases, by sha256; the petter is started by the init, bounds in first-start-from-memory.md |
| `/etc/image-name`, `init` | the image's name, asked by the run; the order below |

The modules are the ones built with the kernel (`modules.tgz` in the same folder), kept as `.zst`: the ramdisk's busybox hands them to the
kernel as they are (seen in the emulated start). **Nothing else of the USB path is a module:** the controller, both PHYs, clocks,
regulators, interconnect and the role switch are built in. No firmware is in it: display and touch are built in too and may complain of
theirs; that is no finding. The storage driver is built in as well, so the partitions show in `/dev`: `init` has no line that mounts or
opens one.

## What init does, in this order

It is `lpoco bringup initramfs init` from `[boot.gadget]`, so this is what that tool writes today:

1. `/proc`, `/sys`, `/dev`, and `surya-small: up, kernel ...` to the kernel log, which the phone keeps over a restart (ramoops, `0x9d800000`).
2. The modules, `qcom-wdt` first; once it is loaded the petter is started (`[[boot.start]]`), and the init restarts the phone if it ever
   ends. Where the module is not listed or does not load, the petter is started after the list all the same.
3. The gadget: its own USB name and serial, **not** the old system's (`18d1:d001`, `postmarketOS`), so the lab machine sees which one is there.
4. The network, at **172.16.44.1**. Not 172.16.42.1: the old system answers there, and a phone that fell back must never look like a start
   that worked. It gives the lab machine 172.16.44.2.
5. A shell on the network (telnet, no password), open to the cable only, and on the serial line. It says nothing by itself: the run asks for
   the kernel's release, `/etc/image-name` and the uptime.

**Lacking in the generated init** (docs' items `init-says-ready-without-usb0`, `bringup-image-smaller-gaps`): a number on each step's log
line; it says `telnetd on ...` and `ready` also when the network did not come up, so nothing the run reads rests on `ready`.

## The petter's line

As agreed (docs' item `lease-petter-shared`), its values those of device.toml `[procedures.surya-start-from-memory]`:

    /bin/lpoco-lease-petter --window 180 --hard-limit 900 --lease-ahead 120 --lease /run/surya/lease \
        --watchdog /dev/watchdog0 --watchdog-driver qcom_wdt

No `--root`: this image enters no root. `/proc`, `/sys` and `/dev` are mounted before it starts, and a petter that ends must be followed
by the init's own restart on the same line. It reads the driver from sysfs before it opens the watchdog (opening arms it); another name,
and nothing is opened. `qcom_wdt` is our kernel module's name, not yet read on the phone. Unguarded, it does not read the lease at all:
the boot ends at `--window`, unless a watchdog is taken first on a later beat.

It says which on the kernel log, at every change and once a minute, and **the last of the two is the truth**:

    lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog
    lpoco-lease-petter: UNGUARDED: <why> - no watchdog guards the boot and the lease is not read: ...

## What the run reads

- from the image: that it answered, after how many seconds, the release `7.1.0-sm7150-calls+`, the kernel's complaints and log, and when
  init began
- the watchdog: the petter's last line in the kernel log. Guarded says that the petter holds that watchdog and pets it, **not** that its
  bite has reset this phone. Unguarded, another driver than `qcom_wdt`, and neither line (not known) are findings of their own
- after the restart, from the old system: whatever `/sys/fs/pstore` holds of that boot. **No words are kept over this restart**
  (seen empty on 2026-12-23, after our sysrq restart and after the old system's own): the program says so and keeps what is
  there if anything is. The image's log is therefore taken over its shell before it is let go or restarted, and during the
  hold, and kept on the lab machine.

## What is checked without the phone, and what is not

`procedures/pack-small-image.rs` checks the header against the table above and that two packings from nothing are the same bytes. The
ramdisk was started with this kernel on an emulated arm64 machine (research `surya-small-image-emulated`): the six modules load, the two
gadget functions and the gadget's names are made, nothing of the storage is mounted. Not shown there, only by the phone: the bootloader
taking the image, our device tree, the watchdog, the USB controller and so the network and the shell. Started by the init from the packed
image on an emulated machine with no watchdog, the petter wrote `UNGUARDED` within seconds, restarted at its window by itself, and the init
restarted when it was killed (research `surya-petter-started`); the guarded way was tried on another emulated machine (research
`surya-petter-emulated`, which names what was not tried). None of that is the phone's watchdog.

## What is still missing

Nothing to pack. What is left is the run with the phone: first-start-from-memory.md, "The keeper's run".
