# The first write, moment by moment

Kept as the first write's page. The stages and the program it names are those of that day; a write now writes the root
alone: `root-write.md`.

Where surya is left if it restarts without our word at any moment of the first write (points 3 and 4 of the gate in
`road-to-the-wipe.md`), and why `boot` is written before `userdata`. Asked by the Top on 2026-12-24; read against what is
true on 2026-12-27, before the write. A key pressed by a person is the last resort, never a step.

**The write was done on 2026-12-28**, by a keeper, with the steps under "The day's commands": `boot` (D, sha256 `679e02ac...`)
at 02:32 and `userdata` (the root set `24b0ede369cb`, its image `7ee72654...`) by 02:41, with `image-install` 0.3.0 and the
day's program built from commit `65175af` (sha256 `04793c6e...`). Both read back equal, the 73 other partitions were as
before, Debian came up from its storage and came back by itself from one restart. What was seen and what was not: research
`surya-first-write-done`. The rest of this page is the reasoning from before the write, and the steps as they stand for
another one; where the day showed something else, the page says so.

**The way back is fastboot and our own images** (the author, 2026-12-27, as surya's coordinator passed it on: nothing of the old system is needed): surya is
brought to fastboot (by the word, or by a hand with Volume Down and Power), and our image is started from memory or
`boot` is written again. Putting U-Boot and the old `userdata` back is no part of the plan and no condition of the day;
the stages `put-back-boot` and `put-back-boot-and-userdata` of `way-back-to-the-kept-image.rs` are not used, and point 4 of
the gate is read as this way back. The kept
files stay where they are.

Only `boot` and `userdata` are written, in that order. `persist`, `modemst1`, `modemst2`, `fsg`, `fsc` and every other
partition stay untouched, and are checked; `dtbo` and `vbmeta` stay as they are.

## What the parts do, and how that is known

- **The U-Boot in `boot` today finds no system: it stands still.** Its built-in commands, read out of the very image on the
  phone (`u-boot-sm7150-xiaomi-surya-huaxing.img`, sha256 `279902a1...`): `bootcmd=bootefi bootmgr; pause; run menucmd`,
  `menucmd=setenv bootcmd run menucmd; bootmenu -1`; the source (sm7150-mainline/u-boot, `board/qualcomm/qcom-phone.env`)
  says the same and why. So: "press any key", then a menu that waits for ever. Fastboot, mass storage and a serial console
  are entries of that menu: a key chooses them. No USB before that. Known by reading, not seen.
- **Qualcomm's bootloader cannot load `boot`: it goes to fastboot.** Its public source (`QcomModulePkg/Application/
  LinuxLoader/LinuxLoader.c`): `LoadImageAndAuth` failing is `goto fastboot`, and `BootLinux` returning falls into the same
  place. surya's own is closed: inferred from its family, not seen.
- **The word `bootloader` by `restart2` brings surya to fastboot**: seen each time from the old system, and from our own
  image three starts of three (2026-12-24, the image that shows the way to fastboot). A restart by the petter's sysrq, by a panic or by the watchdog carries no word: the bootloader then starts `boot`.

## The images

- **W**, the writer: the second small image (device.toml `[procedures.surya-start-root-from-memory]` `image`, sha256
  `image_sha256`), started from memory. It writes; it is never written. Its petter restarts plainly, with no word.
- **D**, the default's boot image (`[procedures.surya-default-boot]` `image`, `image_sha256`): finds our root on
  `userdata` by label, enters it, and when there is none, or it does not say in time that it is up, restarts by the word
  `bootloader`. It goes to `boot`.
- **The root**: set `24b0ede369cb` (`[procedures.surya-start-root-from-memory]` `rootfs_sha256` is its `rootfs.img`'s), with the part `up`: the
  root itself writes the petter's lease while it is well, so D on storage is not thrown to fastboot at its window.

**Why `boot` first.** `userdata` first would leave U-Boot in `boot` standing on a cleared or half-written system: its
menu waits for a key and serves no USB (read in the image on the phone and in its source; not seen). With D there first,
every unplanned restart lands in an image that goes to fastboot by itself when it finds no whole root.

## Order: D into `boot` first, then `userdata`

| | Moment | An unplanned restart lands | Brought back by | What is lost by then |
|---|---|---|---|---|
| 0 | W started from MEMORY, `boot`'s first block not yet cleared | W restarts plainly: what `boot` holds (U-Boot, then the old system) | the word while W is still up; after that, where the old system hangs, a hand (Volume Down and Power) | nothing |
| 1 | `boot` being written (14 MB, a second or two) | fastboot (see "a cut while boot is written" below) | write `boot` again | nothing |
| 2 | `boot` holds D, `userdata` still the old one | D, finds no root of ours, fastboot by the word | go on | nothing |
| 3 | `userdata` cleared or half written | D, finds no whole root, fastboot by the word | W again, write again | the old `userdata` |
| 4 | `userdata` written behind its first block, being read back; first block not yet written | D, finds no root of ours, fastboot by the word | write again | the same |
| 5 | `userdata` whole, **not proven at the end** (cut in the second read-back) | **D would enter it** | the lab machine answers D's wait with `bootloader`; then see below | the same |
| 6 | both written and read back | D and Debian | itself, or fastboot by the word | the same |

**When moment 0 ends** (read in image-install 0.3.0). Before anything on the storage changes, image-install checks the
phone and stages the image's first MiB in W's memory; its first write clears `boot`'s first block. Until then the `boot`
run can end in a restart into the old system, which may hang and take a hand; nothing is lost:

- a failed check of that run, or a refused `fastboot boot` of W: image-install restarts the phone itself, plainly (its
  own line for a plan of writes, or `fastboot reboot`), and nothing comes in ahead of it;
- the tool killed, or hung and then stopped (Ctrl-C), the lab machine alive: `write-day.rs --stage leave` brings W to
  fastboot by the word, at once (how long W stays: "The lease during the write");
- the lab machine dead: W restarts when its lease has lapsed and its window is over.

It concerns the `boot` run alone: once D is in `boot`, the same restart leads to fastboot.

### If you find the phone standing there

- **What it looks like:** the old system's start stands still on the screen, or U-Boot's menu waits for a key. The lab
  machine sees neither fastboot nor ssh.
- **Nothing is lost and nothing presses:** `boot` and `userdata` are as before, and surya can lie there until somebody
  has a moment.
- **The keys:** hold Volume Down and Power together until the screen says FASTBOOT, then let go. Nothing else is to be
  done; the lab goes on from there.

The keeper, seeing this, sends nothing more, releases the lease and reports. Known by sight: the old system has hung on
this phone with a hand needed. Known only by reading: that U-Boot stops at its menu (its built-in commands), and these
keys leading to FASTBOOT (the maker's key combination; no record here of it tried on this surya).

**A cut read-back means one of two things** (read in image-install 0.3.0's `procedure`; its report says which). One
deadline, `wait`, covers the flush, the read-back of everything behind the first block, the writing of the first block
and a second read-back of the whole.

- Cut before the first block was written: the partition reads as no image. D goes to fastboot by the word; write again.
- Cut after it: the partition is whole and was read back once, but is not proven. The tool cannot clear it, since the
  phone did not answer, and when W's lease lapses D would enter that root (or, for `boot`, start). What we do: the lab
  machine answers D's wait with `bootloader`, W is started from memory, and the tool's own `proof` line (reading only, in
  its report and `install.log`) decides: equal, it counts; different or unheard, the partition is written again.

The point of no return is the clearing of `userdata` alone, and by then `boot` holds an image seen on this phone to end
in fastboot by itself. What makes the table true:

1. **D goes to fastboot by the word when it finds no root of ours**: shown on the phone for D's own bytes, three runs of
   three boots from memory, nothing written (research `surya-default-on-phone`).
2. **`boot`'s first block is written last.** The writer clears it, writes and syncs the rest, reads it back, then writes
   the first block: at every moment the partition holds a whole image or none.
3. **`userdata`'s first MiB is written last**, in the same way: the label D looks for exists only on a whole root. A
   broken root behind a good label is the petter's to end (D's petter line under Debian, shown from memory: the hour
   held, a lapse and a killed petter reached fastboot, research `surya-default-on-phone`).
4. **D that restarts without a word in a circle** (a root that panics: `panic=5` carries no word) is caught by the lab
   machine: D waits some seconds on its USB network for the lab's "stay" before it enters the root. Without a lab machine
   it would go on in a circle.
5. D hanging before its petter runs is caught by nobody: only the power key. The bytes in `boot` are those seen starting
   from memory; that is what stands against it.

**Not shown** (since 2026-12-28 D has entered the root on the real storage and one plain reboot came back): a start with no
lab machine on the cable, a start from switched off,
sleep and a power-off under D.

## An ordinary power-off or restart of the written Debian

It must behave as what it is: it never ends in fastboot. The word is given only where a start gives up.

- **`reboot` in Debian.** systemd stops the services, then stops every process, signals it and lets it go on, so the
  petter and the init's left-over wrapper die together and neither restarts by the word (read in systemd's
  `killall.c`, not shown on the phone). The kernel restarts, the bootloader starts `boot`, D waits and enters the root.
  One way it would still end in fastboot: a shutdown that takes longer than the lease has left; the part `up` writes a
  lease of 600 s, so a shutdown begins with at least 570 s. A second: after the petter has died the
  watchdog it held runs on, and Debian's systemd (257.13, read upstream) opens it for the reboot and asks for its
  default of 10 minutes; this watchdog holds 32 s at most (`qcom-wdt.c` at fd78d17954a8: 0xFFFFF ticks, over the 32000 Hz sleep clock our
  device tree declares; the phone's own sysfs does not say it), so systemd is refused and disarms it:
  a reboot that hangs after that hangs for good. So the default root sets `RebootWatchdogSec=30s` (part
  `parts/hung-restart-ends.toml`; the refusal and the 30 s held are shown in a virtual machine with the same driver,
  research `surya-hung-restart-vm`, nothing yet on the phone).
- **`poweroff`.** Systemd never takes the watchdog at a power-off (the same source): from the petter's death, at the
  final kill after the services have stopped, the phone has under 30 s to be off, or the watchdog resets it and the
  power-off becomes a restart. How long surya needs for that stretch is not measured; the nearest there is: in the
  runs from memory of 2026-12-24 that ended by `reboot`, the gadget left the bus 0.2-0.3 s after the last line of
  systemd-shutdown the lab machine read, give or take 1 s - a reboot of a root in RAM, not a power-off and not a
  root on storage. With the cable in, the bootloader starts `boot` again, telling the kernel it is charging
  (`androidboot.mode=charger`, read in Qualcomm's source): D does not read that today and would enter Debian, so a
  power-off with the cable in would be a restart. Whether D has to honour it is open. It no longer comes before the
  write (2026-12-26): Debian starts again and is reachable.
- **Our root on storage is never written by a start:** its node is set read-only before it is mounted `ro,noload`
  (without that, a read-only mount may still clean up orphan inodes), under a tmpfs overlay.
- **A reboot word left behind.** After each start by the word the next `fastboot reboot` reached the old system; that
  an ordinary restart later does not end in fastboot for an old word has not been looked at by itself.

What would show these from memory is not built; they are under "Not shown" above.

D's own petter line is shown from memory by `start-default-root-from-memory` runs (`first-root-from-memory.md`).

## The one thing no start from memory shows: the bootloader starting our image from `boot`

**Known, from the phone.** `boot` holds U-Boot today (the partition's first 630784 bytes, read off, are the way back's
file, sha256 `279902a1...`), and the bootloader starts it at every start of the old system. That image (`lpoco bringup
image info`) is header version 0, page 4096, kernel at `0x8000`, ramdisk `0x1000000`, tags `0x100`, an empty command
line, no ramdisk, the device tree appended to the kernel, `msm_id` `0x16d`. Ours has the same header, addresses and
`msm_id`, and differs in its command line, its ramdisk and its size (15 MB). Started by `fastboot boot`, our kernel
reports after our command line the bootloader's own words (`androidboot.verifiedbootstate=orange`, the serial, the
panel) and no `root=` (the kernel logs of the starts from memory).

**Known, from Qualcomm's public source** (`QcomModulePkg`, tag `LA.UM.9.1.c25` of
git.codelinaro.org/clo/la/abl/tianocore/edk2; which tag Xiaomi built from is not known, and its bootloader is closed):

- `fastboot boot` and a start from `boot` both go through `LoadImageAndAuth` (`avb/VerifiedBoot.c`), then `BootLinux`
  (`BootLib/BootLinux.c`). From memory, `boot` is not read or hashed, and recovery is never chosen.
- The header's load addresses are not used on either path (`UpdateBootParams`). The appended device tree is chosen by
  `msm-id`, `board-id` and `pmic-id` the same way (`DeviceTreeAppended`); `dtbo` is looked at on both, and ours is all
  zero. The header's command line comes first, the bootloader's words after it (`UpdateCmdLine.c`).
- Unlocked and without slots, an image from `boot` that `LoadImageAndAuth` or `BootLinux` refuses ends in fastboot, with
  no screen that waits. Verified boot tolerates a wrong or missing signature when unlocked, and with `vbmeta`'s flags at
  3, as read off, no hash is looked at.

**So, inferred:** the image proven by `fastboot boot` starts the same from `boot`. **Not known:** that Xiaomi's build
does what the public source does; what it does with a `boot` it refuses. The write checks before it starts that `dtbo`
is still all zero and `vbmeta`'s flags still 3.

### When the first start from `boot` goes wrong

1. D starts, finds no root of ours in the old `userdata`, and restarts by the word: fastboot, and the write goes on.
2. The bootloader refuses D: it is in fastboot by itself (inferred above). `boot` is looked at, D written again.
3. D goes round in circles, or nothing is seen: the lab machine answers D's wait with `bootloader`. Where D never serves
   the wait, a hand holds volume down and power until the screen says FASTBOOT.
4. In fastboot the lab machine asks `product` (`surya`) and `serialno` (`fcbd04b4`), then starts our image from memory
   or writes `boot` again.

## A plain restart that stays, and why the phone is still reachable

Some restarts carry no word, whatever is built: the watchdog's bite, a kernel panic (`panic=5`), a device shutdown that
hangs and is ended by sysrq or the bite, and a restart whose word the bootloader or a kernel without a reboot-mode
driver drops. The bootloader then starts `boot`, which is D again. The phone is reachable because that next start goes
through D's wait for the lab machine's "stay" before it enters the root, and there the lab machine sends it to
fastboot. That holds only with the lab machine on the cable and watching; with none, D goes on in a circle and each
circle passes the wait again, so it is reachable as soon as the lab machine is there.

**What fails before that wait, every time, is a loop only the power key ends.** The wait comes after these, and nothing
else may be put before it:

| Before the wait | Fails as | What makes it as good as impossible |
|---|---|---|
| the bootloader reading `boot` | it goes to fastboot (inferred): no loop | the first block written last, the partition read back |
| the bootloader handing over to our kernel from `boot` | a hang or a restart | **not shown by any start from memory**: only the first write shows it; from fastboot D is started from memory or `boot` is written again |
| the kernel up to the init: our command line, device tree, built-in drivers, UFS among them | panic (a circle) or hang (no watchdog yet) | the same bytes as the image proven by its starts from memory and the hour; nothing changes it after |
| the init: its mounts, `qcom-wdt` and the petter, the USB modules and gadget, `usb0`'s address, the DHCP server | the lab never sees the wait | the same starts; the image carries no shell, no telnet and no module but the watchdog's and the USB path's; the finder is started without waiting for any of them |
| the USB controller not coming up (the init waits up to 60 s for it) | the lab cannot reach the wait, and D goes on into the root | the same starts; where the root is then whole the phone runs; where it is not, the word sends it to fastboot |
| the storage not answering | the finder says `unread` after its wait and the word sends it to fastboot | a read that hangs in the kernel is ended only by the watchdog: a circle that still passes the wait |

So the condition for the write is: D's own starts from memory, with exactly the bytes that go to `boot`, each seen to
serve the wait to the lab machine. A change to D after those starts is a new D.

## A cut while `boot` is written

Moment 1 holds only with a writer that leaves no believed header over a broken body. **Qualcomm's public source says**
(`QcomModulePkg`, tag `LA.UM.9.1.c25`; surya's bootloader is Xiaomi's and closed): `LoadImageAndAuth` looks at the
header alone, not at the kernel, and with `vbmeta`'s flags at 3 at no hash. A header over zeros is refused later:
`BootLinux` finds no device tree where the zeros are and returns, and the loader goes on to fastboot. A header over a
body with bytes changed in the middle of the gzip stream may also decompress (no checksum of the stream is checked) and
be jumped into: then the phone restarts or hangs until Volume Down is held at power-on. So block 0 has to be cleared
before the rest, written last, and zeroed again when the read-back differs.

The released write does it in that order (lab-tools image-install 0.3.0; it passed two independent reads, and every case of
the harness `tests/write-on-virtual-disks` holds on it, research `surya-write-holds-on-virtual-disks`; moment 1 is its
case `moment-1`). What is left, said by its reader: its check that a file is a boot image looks at the magic alone. And if
the flush or the read-back AFTER block 0 is not heard, `boot` holds a valid header over bytes that were read back before
it, not after: the run ends with a failure and says so, and a restart would start them.

## The lease during the write

The lab machine renews W's lease every 10 s with a reach of 115 s, over a connection of its own beside the write; W's hard
limit is 4500 s. The write: about 512 MB at about 30 MB/s, 20 s, the same again to read it back, and the clearing; the time
is measured in the virtual machine and bounded at a tenth of the hard limit. A lapse in the middle is moment 3:
fastboot, write again. It costs time and nothing else.

**How long a W left alone stays up.** Its petter looks at the lease only after its window, 180 s from W's start
(`device.toml` `[procedures.surya-start-from-memory]` `window`; lab-tools `lease-petter/src/lib.rs`, `beat`): before that it keeps W
up even with a lapsed lease. So W restarts at the later of the two: 115 s after the last renewal, or 180 s after its start.
After a short run the window decides. On 2026-12-28 the whole `boot` run took 22 s, and W went off the network 171 s after
the tool had ended, not within 115 s.

## The day's commands

The released `image-install` 0.3.0 writes **one partition a run**: each run starts W from memory, writes, reads back and
leaves W holding until its lease lapses; W then restarts plainly, the bootloader starts `boot`, and D, finding no root,
goes to fastboot. So between the two runs surya starts from `boot` for the first time, with the old `userdata` still
whole (moment 2). `write-day.rs` holds the checks around the two runs; it writes nothing. The keeper holds surya's lease.

`before` and `compare` have a visit of their own, right before the write; after the baseline surya stays at fastboot
until the write.

**The day's program is one built file**, not `rust-script`: rust-script keeps no lock and resolves the crates anew, so on
the day it could build against ones published hours before, which no run has seen. The file is built from the commit whose
lock the virtual runs had (a later pin on main makes another program), and the go names the file by its sha256. A worktree
at exactly that commit stays untouched until the write is over, since the program finds `device.toml` through the path
fixed when it was built. There:

```text
cargo build --release --locked --manifest-path tests/write-on-virtual-disks/Cargo.toml --bin write-day-as-kept --bin day-before
```

`day-before prove-equal` runs that very file (it takes the one beside itself) on the virtual machine; it is then copied to
`~/.local/share/devlab/xiaomi-surya/write-day-program/SHA12/write-day` (the first 12 of its sha256; never written over).
Each `write-day.rs --stage NAME` below is run as `THAT-FILE --stage NAME`, started from that worktree (the file looks for
`device.toml` from the current folder and ends with exit 2 elsewhere). (`rust-script --force procedures/write-day.rs
--stage NAME --dry-run` stays right while developing.)

1. `write-day.rs --stage folder`: nothing on the phone. The day's folder, image-install's plan, and the two write commands printed.
2. surya at its fastboot screen, the battery well over the floor, the gate's six points said by the coordinator and the
   Top.
3. `write-day.rs --stage before`, then `write-day.rs --stage compare` once: the baseline, and that a restart alone changes nothing in it.
4. `image-install run now --plan DAY/install-write.toml --partition boot --dry-run`, read line by line.
5. The same without `--dry-run`: **writes `boot`** (D, 14 MB).
6. Wait: W lapses, surya starts D from `boot`, D reaches fastboot by the word. Where it does not, the list above.
7. `write-day.rs --stage prove`, once, while `userdata` is still the old one: `compare` covers only a start from memory,
   and a partition the bootloader rewrites at a start from `boot` would otherwise first show in `after`, past the point
   of no return. **It ends with a word and an exit code of its own: "between the two writes, as expected", exit 4.** The program
   says it only with exactly these: `proof boot: equal`; `proof userdata: NOT equal` (read, not unheard); `not equal: none`;
   `vbmeta flags 3: yes`; `dtbo all zero: yes`; and surya in fastboot. It cannot tell the old `userdata` from one half written:
   after a run of 10 the same ending is a failed write. Anything else, "failed" (exit 1) or "all steps passed" (exit 0): the
   day stops here, no step 8. (On 2026-12-28 the program had no such word yet: it ended as failed, and its line said `NOT equal or not heard`.)
8. `... --partition userdata --dry-run`, read line by line.
9. In a second shell, `write-day.rs --stage after`. It waits for D and answers its wait with `bootloader`, however it ends.
10. The same as 8 without `--dry-run`: **clears `userdata` and writes the root image** (512 MiB). The point of no return.
   `after` then compares the sums with the baseline and proves both partitions from W. Only an all-equal result lets
   surya restart into the system; otherwise it stays in fastboot.
11. `write-day.rs --stage health`: the written system runs from `userdata`, is the declared set, and its health check passes:
    status 0, a report, and no test failed but in a gap `device.toml` declares (`[health] gaps`). (On 2026-12-28 the
    program counted those gaps too and ended as failed; the check itself had ended with status 0.)
12. `write-day.rs --stage reboot`, once: one reboot asked of the written system, which comes back by itself, and `health`
    again.

**What proves that surya starts from its storage** is not W's end: it is the plain restart after the proof (step 10; the
bootloader starts `boot`, D finds the root and enters it, `health` sees it running from `userdata`), and the reboot of
step 12. A start from switched off is not shown.

**A run that fails once it has begun to write does not end by itself** (read in image-install 0.3.0). The tool prints
its report, then `holding:`, and keeps W up with its lease written, sending no restart, up to 4500 s of W's uptime.
Read the report first:

- it says **clearing its first block failed too**: the partition may hold a header over bytes that are not the image.
  Do not stop the tool: tell the lane coordinator, while W is still there to repair it from. A restart with such a
  `boot` may hang until Volume Down and Power are held; nothing is lost.
- anything else: stop the tool (Ctrl-C). W's lease is then written no more and W restarts 115 s later, or at 180 s from its
  start where that is later. Go on by the
  list below, at once.

**Where a run is cut** (the report says where):

- `boot`, at any point, `userdata` still the old one: `write-day.rs --stage leave` at once, before W restarts by itself. It refuses
  while a write is running. surya is in fastboot. Then:
  - `boot` never cleared (the tool or W gone before it): moment 0.
  - `boot` cleared or half written: run 5 again.
  - `boot` written, the second read-back cut: `write-day.rs --stage prove`; its line `proof boot:` decides (`userdata`
    is not proven here: exit 4, and surya stays in fastboot). Not equal: run 5 again.
- where the lab machine itself died, nothing can be run: W lapses and restarts plainly, as at moment 0.
- `userdata`, at any point: `after` is beside it. **Stop the tool and do not run `leave`**: W lapses, D starts, `after`
  answers its wait and proves both. Not equal or not heard: run 10 again, with `after` beside it.
- Any run of 5 once `userdata` holds a root: with `after` beside it, and as for `userdata` if it is cut.

**Not settled before the day:**

- `send_wait` and `wait` in `write.toml` `[install.partition_write]` are generous: the rehearsal measured the read and the send
  (research `surya-rehearsal-speeds`), not the write or the flush.
- A partition the bootloader rewrites at a start would show as not equal at `compare`: it is then looked at, never
  passed over.

**Not rehearsed on the phone:** the tool's own `fastboot boot` of W, the second run's start after the first, and the real
storage's write speed, discard and flush.
