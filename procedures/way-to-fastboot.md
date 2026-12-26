# The way to fastboot from our own image

Moment 0 of [first-write.md](first-write.md), and with it moments 2 and 3: our image, started from memory with the old
system in place, finds no root of ours on `userdata` and reaches the bootloader by the word `bootloader`, by itself,
three starts in a row. Nothing is written to the phone; `userdata`'s first 2 KiB are read, from a node first set
read-only. A keeper runs it:

    lpoco lab keeper take surya-keeper && rust-script --force procedures/show-the-way-to-fastboot.rs; lpoco lab keeper release surya-keeper

It asks the phone for nothing beyond that: from its old system it is sent to fastboot by the released `restart2`, as in
the start from memory, and at the end it is restarted to the old system. About 6 minutes when everything answers.

## The image

`boot-surya-word.img`, packed by `rust-script --force procedures/pack-small-image.rs`, sha256 in device.toml
`[procedures.surya-way-to-fastboot]`: kernel proven/1, the small image's petter (window 180 s, so an image that goes
nowhere ends by itself), `restart2`, and lab-tools' `lpoco-root-finder`, which the init starts once the modules are in.
The finder says one line on the kernel log and on `172.16.44.1:9003`, waits there at most 60 s for the word, and runs
`restart2 --command bootloader` whatever it found. So the image reaches fastboot with no lab machine too.

Each start: the line must say `no-root`, `no-ext-filesystem` (the old system's `userdata` begins with a partition
table), no sector written or discarded; then surya's serial shows in fastboot. The kernel log is taken over the image's
shell (`dmesg-N.txt`), the line kept (`line-N.txt`), in `~/.local/share/devlab/xiaomi-surya/way-to-fastboot/DATE/`.

## How it ends

The first that happens ends the run; `outcome.txt` and the last lines say it, what follows and where surya is.

| Letter | What was seen | What follows |
|---|---|---|
| a | three starts: no root of ours, nothing written, fastboot by itself | moments 0, 2 and 3 are shown: recorded on `surya-starts-from-boot` |
| b | from our image the old system came back, not fastboot | the word from our image is not shown; nothing is written until it is |
| c | the image could not read `userdata` | read `line-N.txt` and `dmesg-N.txt` |
| d | the bootloader refused the image | read its words |
| e | fastboot came, the line was not read | whether the image ran is not shown: read `boot-N.txt`, run again |
| f | surya is not seen where it should be: nothing answers, or the old system did not come back | stop, touch nothing: the lane coordinator; the author is asked for one key press |
| g | a condition not met: no start | put it right |
| h | the image did not leave | the petter ends it at its window; no other start |
| i | the run was stopped before its end | run again once it is known why |
| n | the line said something else (a root, another reason, a sector written) | a finding; nothing is written until it is explained |

## D's own starts

The same run, told the default boot image in its place (moment 0 of [first-write.md](first-write.md) for D's own bytes):
This stage begins at the fastboot screen and leaves surya there: nothing starts its old system, and a phone that is
not in fastboot gets nothing sent to it (letter g).

    lpoco lab keeper take surya-keeper && rust-script --force procedures/show-the-way-to-fastboot.rs --stage default; lpoco lab keeper release surya-keeper

`boot-surya-default.img` is packed by `pack-small-image.rs --stage default`, its sha256 in device.toml
`[procedures.surya-default-boot]`: kernel proven/3, the overlay module, lab-tools' init with `[boot.root]`, its petter
(`--window 300 --hard-limit none`, falling back to the bootloader), `restart2` and the finder, and no shell on the cable.
The init calls the finder
itself: it says its line on `172.16.44.1:9003` and takes the word there for 45 s. With the old `userdata` in place it
finds no root, and the image reaches fastboot by the word: by the lab machine's (the finder ends for it) or, unasked, by
the init's own giving up. What is expected of the line, the letters and where surya is left are those above; what is
read goes to `default-boot-way-to-fastboot/DATE/`. A change to D after these starts is a new D, started again.

D has no shell: the run waits past D's window before it calls the phone lost. D's ramdisk and the kernel of the pack
were started from storage in a virtual machine on disks laid out as surya's (`tests/write-on-virtual-disks starts`,
research `surya-default-boot-starts`).

## Not shown by it

Mounting a root and handing over to it, the petter's fall-back carrying the word, and the lab machine's word keeping D
out of a root that is there. The petter's fall-back under D's line is shown with a root pushed into memory:
`start-root-from-memory.rs --stage default-lapse, default-kill, default-hour` ([first-root-from-memory.md](first-root-from-memory.md)).
