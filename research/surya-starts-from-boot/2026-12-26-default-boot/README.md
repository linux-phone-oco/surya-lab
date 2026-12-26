# D started from storage on virtual disks

2026-12-26, on the lab machine, no phone. `tests/write-on-virtual-disks starts`: D's ramdisk as packed, the kernel of
the pack (proven/3) in QEMU, disks laid out as surya's, `userdata` holding what the case says. Not there: the
bootloader, UFS, the USB gadget (a stand-in holds its place) and the real watchdog.

`init-as-packed.txt` is D's `/init`, taken from the packed ramdisk.

| Case | `userdata` | Ended | Guest s | Entered | Bytes written to `userdata` |
|---|---|---|---|---|---|
| unclean | our root, not cleanly unmounted | the word | 112 | no | 0 |
| other-label | a root under another label | the word | 112 | no | 0 |
| old-system | the old system's partition table | the word | 112 | no | 0 |
| no-init | our root without `/sbin/init` | the word | 112 | no | 0 |
| word-keeps-d-out | a good root, the lab machine says the word | the word | 67 | no | 0 |
| init-crashes | our root, PID 1 ends | a panic, no word | 126 | yes | 0 |
| init-hangs | our root, PID 1 never ends | the word | 304 | yes | 0 |
| good-root, proven root 85369a0387bc | as it is | **the word, at the window** | 304 | yes | 0 |
| without-sshd, root with `up` | sshd masked | the word | 304 | yes | 0 |
| good-root, root with `up` | as it is | stays up, Debian's sshd answering, past the window and past 4500 s | 4701 | yes | 0 |
| good-root, the packed root with `up` (24b0ede369cb) | as it is | **runs on**, sshd answers (watched 900 s, research `surya-part-up-packed`) | 900 | yes | 0 |

The root with `up` is 85369a0387bc and the part `up`, built by pack-root as far as its step 13 and not kept as a pack
(sha256 of `rootfs.img` `bd101c1a970575ff51772239f5b1a935f3933ff42e75f33620a0b4150000ab93`). `init-hangs` ran on the
proven root: it ends at the window as every root without a renewer does.

**Found.** Nothing in the proven root renews the petter's lease, so D on storage falls back at its window. The write
waits for the root's half (item `surya-part-up`).
