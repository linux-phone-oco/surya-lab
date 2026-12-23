# How surya's start from memory comes back by itself

The plan for the first half of step 9 (item `surya-bare-root-first-boot`): surya's own small image, started from memory with
`fastboot boot`, its lease held and let go. A keeper runs it. What walleye has proven is taken over, so that a person holds a
key only as the last resort. Written 2026-12-23 from the records of both phones. Run once on surya that day (research
`surya-first-from-ram`): the image started from memory, was guarded and came back.

## Which phone is spoken to

The phone is reached by its serial on the cable (`fastboot -s fcbd04b4`, `[fastboot]` in device.toml), which finds it when two are
plugged in. Before anything is started or written the bootloader is asked: `product` must be `surya`, which shows that the serial in the
file is the right phone's; its `serialno` stops the run only when it names another phone. The battery is read too (below).
`lpoco lab fastboot boot` checks the serial alone today (docs' item `fastboot-asks-the-product`), so the start asks the product itself.

## The layers, in the order they act

| # | What brings the phone back | When | Shown on walleye | On surya |
|---|---|---|---|---|
| 1 | the lab machine ends the start: a clean restart by command | the run is over, or a check failed | every run | ssh or telnet over USB, the same |
| 2 | the image restarts the phone itself when the lab machine no longer renews its lease | host, cable or session gone | runs 36 and 38: held by the lease, back within 71 s of the last renewal, no hand | carries over: the petter is a static program and asks nothing of the phone but a watchdog and the kernel log |
| 3 | a hard limit no lease can pass | a run that hangs while its lease is renewed | 900 s | the same number |
| 4 | a panic ends in a restart | kernel fault | `panic=5` | `panic=5`, and `panic_on_rcu_stall` as well: surya's half-alive hang was one stuck processor, and only this catches it |
| 5 | the processor's watchdog bites | the petter or the whole kernel is stuck | the petter feeds it and leaves it to bite | **in part**, below |
| 6 | a person holds the power key | nothing above acted; asked afterwards, at a time that suits them | not needed in runs 36 and 38 | the last resort |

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
| the old system answers after a restart | 240 s, and after a start also the 900 s the image may live; then the run ends on (f) |

Walleye's run 43 lost its start because the host set its own address 3 s late: the first contact waits for the host's
address, not only for the USB device.

`rust-script --force procedures/start-from-memory.rs` does all of this, with the values of device.toml
`[procedures.surya-start-from-memory]`.

## The way to fastboot from the old system

`systemctl reboot --reboot-argument=bootloader` restarted surya's old system into itself (2026-12-23, research
`surya-word-misses-abl`). The run sends the phone with lab-tools' released `restart2` instead, which hands the word
`bootloader` to reboot(2) RESTART2; walleye reaches its bootloader so. **Not yet tried on surya.** One root script on the
old system does it, each step a check that ends the way with nothing restarted:

1. the boot id is read;
2. `restart2` is put into `/run` (tmpfs, `restart2_to`), and its sha256 on the phone is the declared one (`restart2_sha256`);
3. its dry run says `restart2: dry run: sync, then reboot(RESTART2, "bootloader")`;
4. the disks are synced, the file systems made read-only through sysrq (`s`, then `u`), and the root read back as read-only
   from `/proc/mounts`;
5. PMIC register 0x88f, the reboot reason, is read from the regmap (kept; where it cannot be read, that is said);
6. a unit of its own runs `restart2 --command bootloader` 3 s later, so that all that was read arrives first. Should
   `restart2` come back and the lab machine never speak again, the unit restarts the phone plainly after 150 s.

Where a check fails with the root already read-only, the old system is restarted plainly. Where the phone does not show in
fastboot within 60 s, the old system is waited for and asked again: the same boot id is a phone that did not restart (with
what `restart2` said, and a plain restart so that it is not left read-only), another one a phone that restarted into its old
system once more; 0x88f is read again. Either way the run ends on (b) with no start made. What is read is kept in
`to-fastboot.txt` and `to-fastboot-after.txt`.

Should the word stay in the register, the phone would come to fastboot at each restart. The run says it where it sees it:
told to restart, it is in fastboot again.

## The keeper's run

A keeper runs it, under the phone's lease and the go (item `surya-small-image-started`); no person is at the machine and nothing
asks one (decision `2026-12-23-surya-runs-its-own-phone-steps`). Where a bound runs out, the run says what it saw and ends.

**One start, the one with the lease let go.** The first start, restarted by command, passed on 2026-12-23 (research
`surya-first-from-ram`) and is not made again: a second one would need a second trip to fastboot by a way not yet proven, and a run
that reaches fastboot once must try the lease. What the first start read (the kernel's complaints and log, when init began) this
one reads too.

**What is there before:** surya on the cable, at its FASTBOOT screen or on its old system; the image and `restart2` with their sums
(`~/.local/share/devlab/xiaomi-surya/small-image/` and `tools/`); `lpoco --version` 0.63.0 or newer; the dry run from main.

**The one command**, from a checkout of main:

    lpoco lab keeper take surya-keeper && rust-script --force procedures/start-from-memory.rs; lpoco lab keeper release surya-keeper

**Measured before anything is sent or started**, by reading only: the lease is `surya-keeper`'s. On the old system the phone's device
tree names surya and its batteries' lowest `voltage_now` is at least `[health] battery_floor_mv`. In fastboot the serial is there,
`product` is `surya`, `battery-voltage` is at least the same floor (3700 mV, walleye's value, **not measured** on either phone)
and `battery-soc-ok` is not `no`. A voltage that is not said stops nothing and is in the report.

**The words of a restart are not kept.** On 2026-12-23 the old system's pstore was empty after our image's sysrq restart and after its
own restart, though both kernels name the same ramoops region. The image's log is therefore taken over its shell as soon as it
answers, at each look during the hold (`kernel-log-at-NNNs.txt`) and before it is told to restart, and kept on the lab machine.
The old system's pstore is read all the same; where there are words, the run says so and keeps them.

**How long:** about 7 minutes when everything answers. Where nothing comes back the run waits as long as an image can live and
the old system may take (900 s + 240 s).

**How it ends.** The last lines are `OUTCOME (x)` and `NEXT (x)`; the same, with what was seen and where the phone is left, is
`outcome.txt` in the run's folder, `~/.local/share/devlab/xiaomi-surya/start-from-memory/DATE/`. The letter is read from that line or from `outcome.txt`, not from the command's exit status.
Where several fit one run, the first of **f, h, d, g, e, i, c, b, a** is the outcome (procedures/steps/src/ending.rs).

| Letter | What happened | How it is decided | The phone is left |
|---|---|---|---|
| a | the lease held past the window and let go, the image restarted itself, the old system back | the image stopped answering between 60 and 150 s after the renewals were stopped, past its window, and the old system answered | on its old system |
| b | `restart2` did not bring the phone to fastboot: no start was made | no fastboot serial within 60 s of the script's end, and the old system answered again; its boot id says whether it restarted | on its old system; no second try |
| c | started, but the petter says UNGUARDED: the lease was not tried | the petter's own line; nothing is renewed and the image ended at its window | on its old system |
| d | refused, with the bootloader's words | `fastboot boot` gave the bootloader's words | its words are kept, then `fastboot reboot` sends it to its old system to charge |
| e | it left fastboot and the image was not seen | no answer as itself on 172.16.44.1, and the old system (or the fastboot screen) came | on its old system |
| f | nothing answers within all bounds | neither the old system, nor the phone in fastboot, nor the image | nothing more is sent; the report says what was seen last and when. The lane coordinator is told; the author is asked for one key press when it suits him |
| g | a condition not met: the start it was for was not made | the lease, the image file, `restart2` (the file, its sum on the phone, its dry run), the read-only root, the lab's programs, the serial, the product or the battery | on its old system where it is shown to be surya under the lease; otherwise nothing is sent to it |
| h | the image outlives its window or its lapsed lease | it still answered after the window (unguarded), after the lease lapsed, or after every limit | it was told to restart; no other start |
| i | a start was made and did not go as planned: the image ended sooner than it should, or the run was cut short | it stopped answering before its window or sooner than the lease can lapse, the lease lapsed while being renewed, the phone went to fastboot after a restart, or the run was stopped | on its old system; the run's folder is read; no other start |

A phone told to restart from its fastboot screen that comes back to it is said in the report's last line but one
(`The phone: ...`), under whichever letter the run has.

Nothing is written to a partition by us in any of these: what a stop does to the old system's own file system is a sync and
a read-only remount. If the lab machine is lost on the way:
- while the image runs, it restarts by itself (at its window of 3 minutes, or at most 15 minutes where a lease was being kept) and the
  phone comes back to its old system;
- while the old system is being sent to fastboot, it restarts by itself (3 s after the script, or plainly 150 s later), and a
  phone at its FASTBOOT screen waits there: a keeper sends `fastboot -s fcbd04b4 reboot`;
- a start that hangs before the image's watchdog petter runs has only the power key, the last resort.

## Both ways after the question

**It starts from memory** (seen on 2026-12-23). The image answers, says its kernel, and restarts. Left is the start with the lease
let go on purpose, to see layer 2 on surya. Only then the Debian root, still from memory.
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
