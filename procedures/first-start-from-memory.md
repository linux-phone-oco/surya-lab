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
`[procedures.surya-start-from-memory]`.

## The visit

One visit, at the lab machine, about **10 to 35 minutes**; an answer you are asked for has no limit of its own.

**Before you go to the machine** (the lab's part, done by an agent): `lpoco --version` is 0.63.0 or newer; the image is there with
its sum (`~/.local/share/devlab/xiaomi-surya/small-image/`); the dry run has been run, so nothing is left to compile.

**You bring and plug**
- surya, charged (more than half), and its USB cable into the lab machine. Unplug nothing else: another phone may stay, in fastboot or not.

**You do, in this order**
1. Bring surya to its bootloader: switch it off, then hold **volume down and power** until the screen says **FASTBOOT**. Leave it on the
   cable.
2. In a terminal on the lab machine, one line:

       cd ~/Projects/linux-phone-oco/surya-lab && git pull --ff-only && rust-script --force procedures/start-from-memory.rs

3. Stay near and leave the terminal open. It prints each step. You are asked for something only when a bound has run out:
   - "hold volume down and power until the fastboot screen is there": between the two starts, if the old system's restart to the
     bootloader does not work (not seen on surya yet). Do it, then answer `ok`.
   - "hold the power key until the phone restarts": only if the old system did not come back within 4 minutes. Do it, then answer `ok`.

   Any other answer is taken as what you saw, and stops the run. The lab machine is held awake by the program.

**How long**

| Part | At least | At most |
|---|---|---|
| the checks before the phone is touched | seconds | 1 min |
| the first start: started, read, restarted, the old system back | 2 min | 12 min |
| back to the bootloader | 15 s | 3 min, and your answer |
| the second start: held past its window, let go, the old system back | 4 min | 20 min |

**How it ends.** Everything read is in `~/.local/share/devlab/xiaomi-surya/start-from-memory/DATE/`.

| You see | What it means | The phone is left |
|---|---|---|
| both starts, then `the report` | started from memory, and the lease held and let go | running its old system |
| stopped at the second start: `the lease was not tried` | started from memory, but no watchdog guards it: a finding, the next step is its driver's name | running its old system |
| stopped: `refused, with the bootloader's words: ...` | this bootloader does not start from memory | at the FASTBOOT screen; hold power about 10 s and it starts its old system |
| stopped: `started but not seen: ...` | the bootloader took the image and it did not answer as itself | running its old system, or at the FASTBOOT screen where the text says so |
| stopped with anything else (the old system or the bootloader did not come, the second start failed on its lease, `fastboot boot` was not seen to leave) | said in the last lines; nothing more is tried | look at the phone, below |

**If the run stopped and the phone does not say where it is:** at the FASTBOOT screen, hold power about 10 s and it starts its old
system. Anything else: wait 15 minutes from the last start (no image lives longer), then, if the old system is not back, hold power
until it restarts. Keep the terminal's text and the run's folder; they are what the lab reads next.

Nothing is written to the phone on any of these. If the terminal or the lab machine is lost on the way:
- while the image runs, it restarts by itself (at its window of 3 minutes, or at most 15 minutes where a lease was being kept) and the
  phone comes back to its old system;
- between the two starts the phone waits at the FASTBOOT screen: hold power about 10 s;
- a start that hangs before the image's watchdog petter runs has only the power key.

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
