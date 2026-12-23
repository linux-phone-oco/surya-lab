# How surya's first start from memory comes back by itself

The plan for the first half of step 9 (item `surya-bare-root-first-boot`): surya's own small image, started once from memory with
`fastboot boot`. It is also where we learn whether this phone's bootloader starts from memory at all; no other step asks that. What
walleye has proven is taken over, so that a person holds a key only when nothing else is left. Written 2026-12-23 from the
records of both phones. Nothing here has run on surya.

## Which phone is spoken to

The phone is reached by its serial on the cable (`fastboot -s fcbd04b4`, `[fastboot]` in device.toml), which finds it when two are
plugged in. Before anything is started or written the bootloader is asked: `product` must be `surya`, which shows that the serial in the
file is the right phone's; its `serialno` stops the run only when it names another phone, and `battery-soc-ok` only when it says `no`.
`lpoco lab fastboot boot` checks the serial alone today (docs' item `fastboot-asks-the-product`), so the start asks the product itself.

## The layers, in the order they act

| # | What brings the phone back | When | Shown on walleye | On surya |
|---|---|---|---|---|
| 1 | the lab machine ends the start: a clean restart by command | the run is over, or a check failed | every run | ssh or telnet over USB, the same |
| 2 | the image restarts the phone itself when the lab machine no longer renews its lease | host, cable or session gone | runs 36 and 38: held by the lease, back within 71 s of the last renewal, no hand | carries over: the petter is a static program and asks nothing of the phone but a watchdog and the kernel log |
| 3 | a hard limit no lease can pass | a run that hangs while its lease is renewed | 900 s | the same number |
| 4 | a panic ends in a restart | kernel fault | `panic=5` | `panic=5`, and `panic_on_rcu_stall` as well: surya's half-alive hang was one stuck processor, and only this catches it |
| 5 | the processor's watchdog bites | the petter or the whole kernel is stuck | the petter feeds it and leaves it to bite | **in part**, below |
| 6 | a person holds the power key | nothing above acted | not needed in runs 36 and 38 | the last resort |

## What does not carry over as it is

| Walleye | Surya | In its place |
|---|---|---|
| two slots: a failed start falls back to the other one, with Android on it | one `boot`, one `userdata` | until the wipe, the storage still holds U-Boot and the old system. Nothing is written for a start from memory, so every restart lands there, and it answers on 172.16.42.1: that is how a run knows it is back |
| after a restart Android answers `adb` | the old system answers ssh | the wait looks for ssh, bounded |
| the watchdog is the last automatic resort | it reset surya on an idle phone (2026-11-19). In a half-alive hang after sleep it warned and did **not** (2026-11-18) | layer 4 for a stuck processor. A hang of all of them is covered by no measurement: that is the PMIC watchdog, which on walleye switched the phone off, so it stays out of this image |
| the watchdog is there from the first moment of the ramdisk | `qcom-wdt` and the USB gadget are modules in surya's kernel | both modules in the ramdisk, the watchdog loaded first. A hang before that has only the power key; the time until then is read from the first start |
| a restart returns every time | in November one restart in about ten froze **after** a clean stop of the old system | the petter restarts by sysrq, which skips the drivers' shutdown, where a sm7150-mainline fix (pull request 66) places a hang like it. The watchdog stays armed behind it. Whether that ends the freeze is not known |

## The bounds

Every wait has an end, and the program says which one ran out. Walleye's numbers are the start; surya's come from the first run.

| Wait | At most |
|---|---|
| the image answers on USB after `fastboot boot` | 60 s, then "not seen", and the image's own window ends the start |
| the image lives without a lease | 180 s |
| a lease reaches ahead | 90 s, renewed every 30 s; the image's petter takes a deadline at most 120 s ahead and never weighs a further one again |
| any start, lease or not | 900 s |
| the old system answers after a restart | 240 s, and only then is the person asked to hold the power key |

Walleye's run 43 lost its start because the host set its own address 3 s late: the first contact waits for the host's
address, not only for the USB device.

`rust-script --force procedures/start-from-memory.rs` does all of this, with the values of device.toml
`[procedures.surya-start-from-memory]`. Until an image whose init starts the petter is built it stops at its first step.
## Both ways after the question

**It starts from memory.** The image answers, says its kernel, and restarts. Then the same again with the lease let go on purpose, to
see layer 2 on surya. Only then the Debian root, still from memory.
Unguarded, by the petter's own line, it does not read the lease: the image ends at its window, and the lease is not tried.

**It refuses.** The bootloader's own words are kept. Writing comes first then, but **not the wipe**: only `boot` is written, with the same small
image. `userdata` keeps the old system, and writing U-Boot back to `boot` brings it back
([way-back-to-the-kept-image.md](way-back-to-the-kept-image.md), the `boot` line alone). Such an image starts itself again on every restart,
so its fall back must go to the **bootloader** (`reboot bootloader`; the device tree declares the mode, not yet seen to work on surya), where
the lab machine reaches the phone without a hand. An image written to `boot` without that is not written at all. The write is a go of the
author's own.

**Neither memory nor `boot`** starts Linux: the disk image behind U-Boot, docs' item `osfact-efi-disk-image`.

## After the wipe there is no old system to land on

This belongs to step 12, and is written here because one slot is what makes it matter: `boot` is then written only with an image
that has already started from memory (or, in the second way, from `boot`), its fall back goes to the bootloader, and the kept
image is on another disk.
