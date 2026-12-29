# How surya's Debian root is started from memory

The course and the letters of the run that enters the Debian root (item `surya-bare-root-first-boot`, design: research
`surya-way-into-root`). Nothing is written to the phone. A keeper runs it:

    lpoco lab keeper take surya-keeper && rust-script --force procedures/start-root-from-memory.rs; lpoco lab keeper release surya-keeper

It is run as it stands, never under `nice` or idle I/O: the host's lease writes must not wait for the machine's other
work. The program says its nice value and ends on (g) if it is above 0.

It gives no phone a start unless three things are so, and says which is not under (g): the second image is declared by
its sum (`[procedures.surya-start-root-from-memory] image_sha256`); its init hands over (`[procedures.surya-pack-small-image]
root_hand_over = "yes"`, which writes lab-tools' `[boot] hand_over` into the declaration the second image's init is made
from and nowhere else: device.toml never holds the key); and the packed root carries `lab/health`. A root without the
health check is a trial, and no phone is given one. After a change to the image or the root: pack-small-image, the sum,
pack-root, then `set` and `root_sha256`. Rehearsed whole in a virtual machine with the phone's own files (research
`surya-root-start-rehearsed`).

## The course

1. On the lab machine, all of it before anything is sent (the fuse of the way to fastboot may stay armed in the
   bootloader): the second image, its init, the pushed root and its composition are the declared ones; image-install's
   plan is made, its dry run speaks only `fastboot -s` the declared serial, `boot`, `reboot` and the reading `getvar`, has no slot step and
   leaves the root up.
2. The lab machine has the programs and the key.
3. The lease is held; surya is at its fastboot screen or goes there from its kept Debian, by `restart2` or the word to D
   (first-start-from-memory.md).
4. In fastboot: surya by its product and serial, the battery enough. Then at once, nothing slow between:
5. `image-install run now`: `fastboot boot` of the second image, the lease from the first answer of its shell, the
   root pushed, checked, unpacked into memory and handed over to. Its receiver waits for the petter's `GUARDED` line
   before it listens, so nothing is pushed to an unguarded image. The run follows the kernel log from the first answer
   (below) and takes the lab machine's own USB log.
6. Over ssh, the lease renewed before each question: the root is given the lab machine's time (`date -u -s`; it has no
   clock of its own) and says it back; then `systemctl is-system-running --wait`, failed units, the lines of
   debian/first-start.md, `findmnt` with no `/dev` source, `/proc/swaps` empty, no block device with a sector written
   or discarded (asked again before the restart, `written.txt`; above 0 is (n) by the device's name, and no further run
   until it is explained), the petter's last word.
7. The root's health check: its own timer starts it once, 120 s after the kernel began (part `health/suite`); the run
   starts none beside it and waits for that one (at most 360 s, the lease renewed at each look). Its
   report kept as `health.txt`. Its own verdict counts: a `fail` line it holds against the phone is (n), a test not
   measured is not.
8. `--stage storage` only, before the way out: the storage is read, nothing on it is mounted or written (below).
9. The way out: `restart2 --command bootloader`, by the root's own `/usr/bin/restart2` where its composition has
   `boot/restart-word` (its dry run asked first; where it fails the run says so and sends no other). Into a root without
   the part the released `restart2` (its sum is device.toml's) is put, in `/run`, its sha256 checked there. The run says
   which of the two it used. The run passes only when
   surya, by its serial and `product`, shows in fastboot sooner than the lease could have lapsed (115 s). It is LEFT
   there: the run sends no `fastboot reboot`, so the Debian on its storage does not start. (A start the bootloader
   refuses, d, is still sent home by image-install itself.)
   This ends a plain run, `hour`, `storage` and the rebind stages. `--stage lapse` and the hang stages end without the
   word, since that is what they show, and end in the kept Debian, through D.
10. The last lines and `outcome.txt` give the letter, what was seen and where the phone is.

## The lease across the hand-over, in numbers

The image's petter keeps the furthest deadline it has read, in its own memory, so what was written before the
hand-over still holds the boot after it, though the root's `/run` starts empty; until 180 s of uptime the window holds
it whatever is written. The root's own lease is `[install.lease.surya-root]`: reach 115 s (the petter refuses more than
`--lease-ahead` 120), period 10 s. The small image's start keeps its own values. A root with the part `up` writes its
own lease 600 s ahead, which this petter refuses (`lease not taken` in `kernel-stream.txt`): only the run's writes hold
the root, so a run that stops renewing is followed by the lapse whatever the root does (`procedures/steps/tests/up.rs`).
The run's write is one ssh question: a root that no longer answers gets none and lapses by itself; one that is unwell
but answers is held until the run ends it. The two share the one file, and the petter takes what stands there when it
looks, every 2 s: the root's refused write wipes out a run's write that came just before it (2026-12-28, an `hour` run
ended (m) so). So every stage that waits asks again after the lease's period (10 s, far short of the part's 30 s): no
wait lets the run's writes stay in step with the part's, and the petter takes one far within the reach. Two writers remain; lab-tools' petter is to say its reach so that `up` asks
for no more.
Under D's line, `--lease-ahead` 660, the root's lease is taken: there the run writes none and `default-lapse` makes the
root unwell.

| From | To | Seconds | Known by |
|---|---|---|---|
| the image's shell answers | the root pushed (97 MB) and its sum read | 3.3 + 0.63 | measured on the old system (research `surya-unpack-time`); the image pushes by `nc` and its CPU frequency is not measured, so inferred there |
| | unpacked into memory (265 MB) | 3.15; 6.8 on the six little cores, 8.6 on one | the same |
| the hand-over asked | the root's init starts | 3 and `switch_root` | lab-tools `bringup/src/handover/pid1.sh` |
| the image's last write | the hand-over | at most 11: the period and one write | image-install 0.1.0 `src/lease.rs` |
| the hand-over | the deadline runs out | at least 104 (115 less those 11), and never before 180 s of uptime | from the two above |
| the hand-over | the root's sshd answers | at most 90, or the run ends (k or l) | `[install.root_connection] wait` |
| sshd answers | the first write in the root is taken | at most one failed write and one write | below |

After the hand-over is asked, the writer goes over ssh on its very next beat, and tries the image's shell only while it
is still open. One failed write is over in 5 s where nothing answers (ssh's `ConnectTimeout`), and in at most 10 s for
each of its two tries (`WRITE_S`), so the first one after the hand-over can outlast the period; the beat is fixed, so
the next follows at once. At the very worst the first write in the root lands 21 s after sshd answers: an sshd that
answers within 83 s of the hand-over keeps the lease, later than that it lapses at or after 104 s (l, the kept Debian
back). How long surya's Debian takes to its sshd is not known: it is the one tight part. In an emulated machine the
whole userspace start was 43 s.

The start program writes the same reach before each question (each at most 60 s) and asks again every period (10 s)
wherever it waits: the health check, the hour, the storage look, and each batch of rebinds. The second image's hard limit is 4500 s of uptime (`root_hard_limit`: its root is held for an hour; the small
image's stays 900 s). The run without a hold: the root pushed, unpacked and handed over to by about 30 s,
sshd within 90 s, `is-system-running` within 180 s, the root read within 60 s, the health check waited for 360 s, its
report within 60 s, the restart asked within 60 s: 840 s with every one of them at its bound, and up
to 80 s more where the health check's last look is slow too: all far short of the limit. A run that outlives it: the
petter then restarts the phone, and the kept Debian is back (h or m).

## What tells us when Debian dies early

The kernel log is read over the cable from the image's first answer on: in its shell,
`setsid nc -l -p 9002 < /dev/kmsg &` (its standard input is also why the hand-over does not end it), and the lab machine
reads that port into `kernel-stream.txt`. Shown in a virtual machine with surya's own kernel, ramdisk and root (research
`surya-kmsg-outlives-the-switch`): the sender outlives `switch_root`, systemd's start, a restart of the root's network
and a failed unit, and ends at systemd's shutdown. It carries the kernel's and the petter's lines, systemd's early words
and, through the root's part `lab/words-to-the-kernel-log`, journald's. A panic's first lines got through in the
machine; on surya's USB gadget that is not known. `netconsole` is not in surya's kernel.

`usb.txt`: the lab machine's kernel log of the run (the gadget seen, gone, back).

`--stage hour` also judges the cable at the hour's end (`cable.txt`): the link stayed up, the lab machine's address on
it stayed, and the phone answers over it. Read from the lab machine's NetworkManager journal from the moment the link
that was up when the hold began, from its first moment up: the link leaving `activated`, its carrier coming back, a
`no lease` or another address (the lab machine's own, compared with what it was when the hold began) is (n), and so is a
journal that does not show the link coming up, or a new connection with no end of the old one ("cannot be told", never
"kept"). Today the lab machine's address comes
from the image's `udhcpd` for 3600 s, and the root's `dnsmasq` grants its renewal only with `dhcp-authoritative`
(part `lab/usb-access`); with an address fixed on the lab machine the journal has no lease line, and the link alone is
judged.

## The storage, a stage of its own

    lpoco lab keeper take surya-keeper && rust-script --force procedures/start-root-from-memory.rs --stage storage; lpoco lab keeper release surya-keeper

One start. A script in the root's `/run`, bounded at 720 s, keeps `storage.txt` in the run's folder: the UFS health
(`health_descriptor`: `life_time_estimation_a` and `_b`, `eol_info`), the UFS error counters and dmesg lines, and, of
the partition with PARTLABEL `userdata`, required read-only (`blockdev --getro`), through a read-only loop device:
`dumpe2fs -h` and `e2fsck -n -f` of its second inner partition, each with its exit status. What it finds is written
into the outcome and ends no letter. The proven root 85369a0387bc carries the programs it needs.

## D's petter line, from memory

D takes no pushed root, so what its petter line does under Debian is shown on the second image's kind with that line
(`boot-surya-default-root.img`: window 300 s, no hard limit, `--fall-back bootloader`; `[procedures.surya-default-boot]`
`root_image`), the proven root pushed to it from a set made beside the pack. A root that ends there leaves surya in
FASTBOOT by the word; nobody has to act, and the next run starts from there. What is read goes to
`start-default-root-from-memory/DATE/`, apart from the runs `compare-starts.rs` judges.

Under these stages the letters' places differ from the table below: a root left to its lease or window (l, m, p) is
in fastboot, not on its kept Debian. It is on its kept Debian where the word is lost (o) or the root was never entered
(j, k).

    lpoco lab keeper take surya-keeper && rust-script --force procedures/start-root-from-memory.rs --stage default-lapse; lpoco lab keeper release surya-keeper

| Stage | What is done | Expected, and where the phone is |
|---|---|---|
| `default-lapse` | the lease is renewed no more | fastboot by the word, no sooner than the lease reaches (or at the window, where later) |
| `default-kill` | the petting process of the two is killed | the other one restarts at once by the word: fastboot. A lost word ends on (o), surya on its kept Debian. Killing the waiting parent instead is not a stage: the word may be lost with it |
| `default-hour` | the `hour` stage held 4600 s, past the old hard limit of 4500 s | the root still up, then restarted by the word into fastboot |

Each is one start. Where one fails before the root ends, the run leaves surya on its kept Debian, as the other stages do.

## How it ends

Where several fit one run, the first of **f, h, d, g, b, e, c, j, k, l, m, o, p, i, n, a** is the outcome
(procedures/steps/src/root_ending.rs, which also says what to read and what follows). A letter the start from memory
has means the same here.

| Letter | What was seen | The phone is left |
|---|---|---|
| a | the root up as it should be, restarted by the word into fastboot (or let lapse, `--stage lapse`, the kept Debian back) | in fastboot (lapse, hang: on its kept Debian) |
| b | `restart2` did not bring it to fastboot: no start | on its kept Debian |
| c | the petter says UNGUARDED: no lease holds the image | on its kept Debian once the window ends |
| d | refused, with the bootloader's words | on its kept Debian: image-install 0.3.0 sends `fastboot reboot` itself when the boot fails |
| e | it left fastboot and the image was not seen | on its kept Debian |
| f | nothing answers within all bounds | nothing more is sent; by hand: hold volume down and power until the screen says FASTBOOT, on the cable |
| g | a condition not met: no start | where it was. Where it is image-install's own battery floor that refuses (ours is asked just before), its way back sends `fastboot reboot` and D starts, told nothing by it |
| h | the image or root outlives its window or lapsed lease | told to restart |
| i | cut short, or an end none of these names | where the outcome says |
| j | the root was not put into memory: push, sum or unpack | on its kept Debian (the way back) |
| k | no hand-over to the root's init | on its kept Debian (the way back) |
| l | handed over, Debian does not answer | on its kept Debian once the lease lapses |
| m | the root from memory answered, then ended sooner than the run ended it (lease lapsed, or restarted) | on its kept Debian |
| n | Debian up but not as it should be | restarted by the word, left in fastboot |
| o | the word was given and the kept Debian came | on its kept Debian |
| p | the word was not given: `restart2` not put or not run in the root, or run and nothing restarted | where the outcome says: its kept Debian, or the root until the lease lapses |

A phone that leaves fastboot, or is found restarted, about 30 s after `restart2` was sent fits the fuse of the way to
fastboot (it lights 3 s after the script and bites 30 s on); the run says so under its letter. Whether the fuse stays
armed in the bootloader is not known.

A refused `lpoco lab keeper take surya-keeper` is no fault by itself: `lpoco-host follow now` on the lab machine can
hold a phone's lease for under a minute. Take it again a minute later.

## Numbers seen (research surya-lease-lapse)

11 s from `restart2` to fastboot on USB; the image answers 8 s after its kernel began; the old system's USB is back 12 s
after the image's gadget left.

## A candidate beside the proven root

A change to the proven root is one new part, with no run in `[[composition.part]]`, or one package of ours at a newer
version (`[package_files.debian.*]`, its release's sum): one change. `procedures/pack-root.rs` packs it into
a folder of its own; the proven root's folder stays. Then device.toml names it beside the proven one, and the proven
root's `set` and `root_sha256` stay as they are:

    [procedures.surya-start-root-from-memory]
    candidate_set = "~/.local/share/devlab/xiaomi-surya/root/FOLDER"   # the folder the pack printed
    candidate_root_sha256 = "SHA256"                                   # of its root.tar.gz
    candidate_must_pass = "console-readable"                           # the added part's `health`, or the row of the changed package
    candidate_composition_sha256 = "SHA256"                            # of the set's usr/share/osfact/composition
    candidate_packages_sha256 = "SHA256"                               # of its usr/share/osfact/packages
    candidate_kernel_release = "RELEASE"                               # uname -r
    candidate_kernel_version = "VERSION"                               # uname -v
    candidate_kernel_build_id = "HEX"                                  # of its vmlinux (readelf -n)

While the keys are there, a start starts the candidate. `procedures/compare-starts.rs` wants its three starts to agree
among themselves, and holds each of their reports against the proven root's first one: no test worse (one that was not measured and is gone is said, not held against), the `must_pass`
checks pass. Each line of each of its reports must say what it was written on as the last five keys declare it, with
`root` `{"kind":"memory"}` (`proof.rs`, `not_said`; lab-tools health/README.md, "What a report was written on"). A
changed package's row (`piece-package-NAME`) passes whatever version it holds: the version is held by the packages sum.
A new kernel warning is a fail of `boot-warnings`. A candidate that passes takes the place of the proven
root's `set`, `root_sha256` and `rootfs_sha256` (the sum of its `rootfs.img`, what a next write takes), its part gets
its run, and the keys go. **What is on the phone does not move with it:** `[procedures.surya-on-userdata]`,
`write.toml`'s way-back file for `userdata` and `[own_system]` name the set last written; only the
change that records a write moves them (tests in `procedures/steps` hold the way back to `surya-on-userdata`).
**The same change renews what a visitor reads first:** the summary `debian-on-surya` says `The proven root is FOLDER.` and what it shows (`ikb summary
--about debian-on-surya --says ...`, then `ikb compose`); `procedures/steps/tests/how_it_stands.rs` (CI, `make verify`)
fails while it does not. `[images.surya-root]` `root_sha256` is
another thing: the packer holds a pack's rootfs.img to it and no run reads it, so it is the candidate's from the pack on.
The boot image is the same: its kernel and ramdisk are laid out from `[procedures.surya-pack-small-image]`, not from the
root's packages. A rule for every phone belongs in lab-tools' judge (docs item one-flow-to-the-default, piece 4), which is
not there yet.
