# How surya's Debian root is started from memory

The course and the letters of the run that enters the Debian root (item `surya-bare-root-first-boot`, design: research
`surya-way-into-root`). Nothing is written to the phone. A keeper runs it. `procedures/start-root-from-memory.rs` is
NOT WRITTEN yet: it waits on lab-tools' hand-over in the generated init and on the shared values below.

## The course

1. On the lab machine, all of it before anything is sent (the fuse of the way to fastboot may stay armed in the
   bootloader): the second image, `restart2` and the packed set are the declared ones; image-install's plan is made,
   its dry run speaks only `fastboot -s fcbd04b4 boot` and `reboot`, has no slot step and `after = "stay"`.
2. The lab machine has the programs and the key.
3. The lease is held; surya is at its fastboot screen or goes there from its old system by `restart2`
   (first-start-from-memory.md).
4. In fastboot: surya by its product and serial, the battery enough. Then at once, nothing slow between:
5. `image-install run now`: `fastboot boot` of `boot-surya-root.img` (NOT YET: pack-root still takes the small image), the lease from the first answer of its shell, the
   root pushed, checked, unpacked into memory and handed over to. Its receiver is to wait (NOT YET) for the petter's `GUARDED` line
   before it listens, so nothing is pushed to an unguarded image. The run follows the kernel log from the first answer
   (below) and takes the lab machine's own USB log.
6. Over ssh, the lease renewed before each question: `systemctl is-system-running --wait`, failed units, the lines of
   debian/first-start.md, `findmnt` with no `/dev` source, `/proc/swaps` empty, the petter's last word.
7. The root restarts by command; the old system must come back.
8. The last lines and `outcome.txt` give the letter, what was seen and where the phone is.

## What tells us when Debian dies early

The kernel log is read over the cable from the image's first answer on: in its shell,
`setsid nc -l -p 9002 < /dev/kmsg &`, and the lab machine reads that port into `kernel-stream.txt`. Shown in a
virtual machine with surya's own kernel, ramdisk and root (research `surya-kmsg-outlives-the-switch`): the sender
outlives `switch_root`, systemd's start, a restart of the root's network and a failed unit, and ends at systemd's
shutdown. It carries the kernel's and the petter's lines and systemd's early words; with
`printk.devkmsg=on systemd.journald.forward_to_kmsg=1` on the command line also journald's. A panic's first lines got
through in the machine; on surya's USB gadget that is not known. `netconsole` is not in surya's kernel.

`usb.txt`: the lab machine's kernel log of the run (the gadget seen, gone, back).

## How it ends

Where several fit one run, the first of **f, h, d, g, b, e, c, j, k, l, m, i, n, a** is the outcome
(procedures/steps/src/root_ending.rs, which also says what to read and what follows). A letter the start from memory
has means the same here.

| Letter | What was seen | The phone is left |
|---|---|---|
| a | the root up as it should be, restarted by command, the old system back | on its old system |
| b | `restart2` did not bring it to fastboot: no start | on its old system |
| c | the petter says UNGUARDED: no lease holds the image | on its old system once the window ends |
| d | refused, with the bootloader's words | at fastboot, then sent to its old system |
| e | it left fastboot and the image was not seen | on its old system |
| f | nothing answers within all bounds | nothing more is sent |
| g | a condition not met: no start | where it was |
| h | the image or root outlives its window or lapsed lease | told to restart |
| i | cut short, or an end none of these names | on its old system |
| j | the root was not put into memory: push, sum or unpack | on its old system (the way back) |
| k | no hand-over to the root's init | on its old system (the way back) |
| l | handed over, Debian does not answer | on its old system once the lease lapses |
| m | Debian answers, but ended sooner than the run ended it (lease not renewed) | on its old system |
| n | Debian up but not as it should be | restarted by command |

A phone that leaves fastboot, or is found restarted, about 30 s after `restart2` was sent fits the fuse of the way to
fastboot (it lights 3 s after the script and bites 30 s on); the run says so under its letter. Whether the fuse stays
armed in the bootloader is not known.

A refused `lpoco lab keeper take surya-keeper` is no fault by itself: `lpoco-host follow now` on the lab machine can
hold a phone's lease for under a minute. Take it again a minute later.

## Numbers seen (research surya-lease-lapse)

11 s from `restart2` to fastboot on USB; the image answers 8 s after its kernel began; the old system's USB is back 12 s
after the image's gadget left.
