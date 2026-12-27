# The first write, moment by moment

Where surya is left if it restarts without our word at any moment of the first write (points 3 and 4 of the gate in
`road-to-the-wipe.md`), and why `boot` is written before `userdata`. Asked by the Top on 2026-12-24; read against what is
true on 2026-12-27. Nothing of the write has run. A key pressed by a person is the last resort, never a step.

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
- **The root**: set `24b0ede369cb` (`[images.surya-root]` `root_sha256` is its `rootfs.img`'s), with the part `up`: the
  root itself writes the petter's lease while it is well, so D on storage is not thrown to fastboot at its window.

**Why `boot` first.** `userdata` first would leave U-Boot in `boot` standing on a cleared or half-written system: its
menu waits for a key and serves no USB (read in the image on the phone and in its source; not seen). With D there first,
every unplanned restart lands in an image that goes to fastboot by itself when it finds no whole root.

## Order: D into `boot` first, then `userdata`

| | Moment | An unplanned restart lands | Brought back by | What is lost by then |
|---|---|---|---|---|
| 0 | D started from MEMORY, nothing written | what `boot` holds (U-Boot, then the old system) | itself | nothing |
| 1 | `boot` being written (14 MB, a second or two) | fastboot (see "a cut while boot is written" below) | write `boot` again | nothing |
| 2 | `boot` holds D, `userdata` still the old one | D, finds no root of ours, fastboot by the word | go on | nothing |
| 3 | `userdata` cleared or half written | D, finds no whole root, fastboot by the word | W again, write again | the old `userdata` |
| 4 | `userdata` written behind its first block, being read back; first block not yet written | D, finds no root of ours, fastboot by the word | write again | the same |
| 5 | `userdata` whole, **not proven at the end** (cut in the second read-back) | **D would enter it** | the lab machine answers D's wait with `bootloader`; then see below | the same |
| 6 | both written and read back | D and Debian | itself, or fastboot by the word | the same |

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

**Not shown:** D entering a root on the real storage (virtual disks only), a start with no lab machine on the cable,
sleep, a plain reboot and a power-off under D.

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

## The day's commands, and what they lack

The released `image-install` 0.3.0 writes **one partition a run**: each run starts W from memory, writes, reads back and
leaves W holding until its lease lapses; W then restarts plainly, the bootloader starts `boot`, and D, finding no root,
goes to fastboot. So between the two runs surya starts from `boot` for the first time, with the old `userdata` still
whole (moment 2). The keeper holds surya's lease, and every fastboot call goes by the serial `fcbd04b4`.

1. surya at its fastboot screen, the battery well over the floor, the gate's six points said by the coordinator and the
   Top.
2. `image-install plan now --device device.toml --set DAY/image-set.json`: makes `DAY/install-write.toml`; nothing on the
   phone.
3. `image-install run now --plan DAY/install-write.toml --partition boot --dry-run`, read line by line.
4. The same without `--dry-run`: **writes `boot`** (D, 14 MB).
5. Wait: W lapses, surya starts D from `boot`, D reaches fastboot by the word. Where it does not, the list above.
6. `... --partition userdata --dry-run`, read line by line.
7. The same without `--dry-run`: **clears `userdata` and writes the root image** (512 MiB). The point of no return.
8. Wait: W lapses, D from `boot` enters Debian; the lab machine sees ssh at 172.16.44.1 and reads the health check.

**Missing for the day** (nothing of this exists yet; it is made and reviewed before the day):

- `[install.partition_write]` in device.toml for `boot` and `userdata` (the writer W, the lease, `userdata`'s size from the
  read-off, `discard`, the ext4 label, and what `way_back_files` names now that the way back is our own images);
- the day's folder `DAY` with `image-set.json`: D as `boot`, the root's `rootfs.img` as `rootfs`, its `root.tar.gz`. The
  set a pack makes names W as `boot` and is not it;
- the reading that `dtbo` is all zero and `vbmeta`'s flags are 3, and the sums of the partitions that stay untouched
  before and after: no program makes them;
- the day's `wait`, set from the speed the rehearsal measures on the real storage (reading only). Two read-backs of
  512 MiB must fit in it: at the rehearsal's 300 s that needs 3.4 MiB/s. The send has its own, `send_wait`: at 300 s
  the storage must take 1.7 MiB/s;
- a `health` run on the written system, and the record of the write.

**Not rehearsed on the phone:** the tool's own `fastboot boot` of W, the second run's start after the first, and the real
storage's write speed, discard and flush.
