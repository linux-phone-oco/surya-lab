# procedures - what a keeper runs on the phone

Every program here is one whole run; their steps are in the one crate `steps/`, tested without the phone.

`first-start-from-memory.md`, `small-image.md`: the plan of the first start of our own, and what its image holds.

`first-root-from-memory.md`: the course and the letters of the run that enters the Debian root.

`road-to-the-wipe.md`: what must be shown before Debian is written to the phone, each point with its item, its proof and who does it.

`root-write.md`: a write of the root, what surya is left with at each moment of it, the day's commands and the way back.

`first-write.md`: the same for the first write, which also put D on `boot`, kept as that day's page.

`rehearse-the-write.rs`: by a keeper: the first write rehearsed on the phone, on a disk in its memory, every real block
device read-only; `--stage good` on the phone, `cut` and `lapse` on the virtual machine only, where the same course runs
(tests/write-on-virtual-disks).

`write-day.rs`: the write day's checks around image-install's run, by a keeper, under the phone's lease:
`--stage folder`, `folder-back`, `back`, `home`, `before`, `compare`, `after`, `prove`, `leave`, `health`, `reboot`; it
writes nothing itself. On the day it is run as one file built with the lock the virtual runs had (root-write.md, the
day's commands), not with `rust-script`.

`check-host.rs`: on the lab machine, no phone and no lease, before one is taken: the first steps of the two starts from
memory, run for real (the declared files, the pinned image-install's plan and dry run of them, the programs and keys):
`rust-script --force procedures/check-host.rs`. A `--dry-run` of a start checks none of this.

`start-root-from-memory.rs`: by a keeper, under the phone's lease: the root started from memory, read, its health check run,
restarted by the word and left in fastboot; nothing is written: `rust-script --force procedures/start-root-from-memory.rs`.

`pack-small-image.rs`: on the lab machine, no phone: the three small images (the second enters a pushed root, the third
shows the way to fastboot), each
packed twice from the kept kernel; one kept with its declared sum is left alone:
`rust-script --force procedures/pack-small-image.rs`.

`repack-proven-equal.rs`: on the lab machine, no phone: the gate on a new `lpoco bringup`. The small images are packed
again with the version device.toml pins, by the same steps, into a scratch folder that is removed after; exit 0 only when
each is byte for byte the one its start declares. The host's `lpoco` must be that version; the released tools and the kernel's files are read from the folders device.toml names, so any checkout will do. The
declared folders are not written. It asks nothing of the network where the static busybox is in the store:
`procedures/repack-proven-equal.rs`.

`start-from-memory.rs`: by a keeper, under the phone's lease, with the phone at its fastboot screen or on its kept Debian (from there
it is sent to fastboot by `restart2` or the word to D): our small image started from memory once, held past its window by a lease, the lease let go,
the kept Debian seen back, as itself; nothing is written and no person is asked; each ending has a letter: `rust-script --force procedures/start-from-memory.rs`.

`way-to-fastboot.md`, `show-the-way-to-fastboot.rs`: by a keeper, under the phone's lease: our image started from memory
with the old system in place finds no root of ours and reaches fastboot by the word, three times in a row; nothing is
written: `rust-script --force procedures/show-the-way-to-fastboot.rs`. With `--stage default` it starts D, the default
boot image, which `pack-small-image.rs --stage default` packs once its lab-tools releases are pinned.

`pack-root.rs`: on the lab machine, no phone: the Debian root and its images packed by the pinned osfact (built twice,
equal): `rootfs.img`, `boot.img` (the second small image) and `root.tar.gz`, the root as it is pushed
into the phone's memory, asked against its composition and against touching the storage, kept with their sums in
`~/.local/share/devlab/xiaomi-surya/root/VERSION/`, VERSION the start of image-set.json's sha256, and their install
planned by the pinned image-install (`install.toml`, never run): `rust-script --force procedures/pack-root.rs`;
`--stage parts` builds nothing (CI). It needs the small images packed first. The root for the phone carries the health check and keeps
the phone awake; it is given to a phone by the lane coordinator's go only.

`way-back-to-the-kept-image.rs`, `.md`: the reflash of the system surya had before Debian, from the lab machine, one
command: `rust-script --force procedures/way-back-to-the-kept-image.rs` checks the files; `--stage` reads the phone or
writes `boot`, or `userdata` and `boot`.

`read-off-before-the-wipe.rs`: by a keeper with the phone on USB, everything only the phone holds read off it; it only
reads: `rust-script --force procedures/read-off-before-the-wipe.rs`.
Entry files are run with `--force`: rust-script does not see a change in `steps/` and would run an older build (the
write day is the exception: one built file, root-write.md).

`--stage hour` holds the root for an hour and `--stage lapse` lets its lease lapse; `rust-script --force procedures/compare-starts.rs` holds the last three starts of the declared root against each other. `--stage hang` and `--stage hang-control` make the root's restart hang, to see what ends it, with the part `hung-restart-ends` and without it (the proven root). `--stage rebind` binds the touch driver 2000 times under load, and `--stage rebind-control` does it up to 400 times on the old kernel, which must fault for the test to say anything (item surya-touch-fault-fixed; judged in procedures/steps/src/root_rebind.rs).
