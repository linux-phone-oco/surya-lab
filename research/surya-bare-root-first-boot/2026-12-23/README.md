# How surya's Debian root is entered from memory, with nothing written to its storage

The design behind item `surya-bare-root-first-boot`, read 2026-12-23 from lab-tools main (0bd66843, image-install's
README), osfact 0.57.0, lease-petter's README and walleye's lab. Nothing here has run.

## The steps of one run

1. surya brought to its FASTBOOT screen by the steps the small image's start already has (`procedures/steps/src/to_fastboot.rs`, `restart2`;
   not yet tried on surya), under the lease and a go (the keeper's; the product is asked
   first: image-install targets the serial and does not ask the product).
2. `image-install run now --plan OUT/install.toml`: `fastboot boot` of the root's boot image; its shell on
   172.16.44.1:23; `nc -l` takes root.tar.gz into the ramdisk's `/tmp` (RAM), sha256 checked on the phone; unpacked into
   `mount -t tmpfs -o size=1024m tmpfs /mm`; the file removed.
3. `switch_root /mm /sbin/init` in the shell; then the check over ssh (`[install.root_connection]`, the lab's test-image
   key `~/lab-material/surya/`): `systemctl is-system-running --wait`, the first-start.md lines, `findmnt`.
4. The end: `after = "way-back"`, `root_command = "reboot"`; `back_on` sees the old system. If the lab machine goes
   quiet, the lease lapses and the petter restarts the phone by itself.

## Why no overlay

image-install's overlay (`[install.partition_root]`) protects a root on a partition. A pushed root is unpacked into a
tmpfs: it is writable, gone at the restart, and needs no lower layer. surya's kernel has `CONFIG_OVERLAY_FS=m`, so an
overlay would add a module to the ramdisk for nothing.

## Size and time

The root's ext4 image holds 257 MB of files (dumpe2fs, root b04c535651c4). root.tar.gz's size is not measured (surya's
pin packs it only with a built ramdisk); it lies in RAM beside the unpacked tree for the unpack, well within 6 GB (the
ramdisk's own tmpfs is half of RAM by default). The push time over surya's USB is not known; walleye's 194 MB took
about 81 s (docs decision `2026-11-28-walleye-modem-push-the-rootfs-compressed`). The petter's lease is kept during
the push, and its hard limit of 900 s bounds the whole run.

## The petter and the watchdog across the switch

`lpoco-lease-petter --root /mm` (lease-petter/README.md) chroots into `/mm` once something is mounted there, keeps the
watchdog open and reads the lease both in the ramdisk's folder and in the root's `/run/surya/lease`; its test
`tests/handover.rs` does this across busybox's switch_root in QEMU, with a stand-in init, not systemd. Not known: that
the init's restart wrapper still works if the petter ends after the switch (the ramdisk's busybox is deleted by
switch_root; the watchdog, `NOWAYOUT` off, is then what bites - not measured). qcom_wdt stays `/dev/watchdog0` because
the ramdisk loads it first; udev in the root can also load `pm8916_wdt` from our modules. Nothing opens it before
shutdown; blacklisting it in the `kernel` part is proposed, since the PMIC watchdog once left the phone resetting
(research `2026-11-18-surya-pmic-bite-restarts`).

## Nothing of the storage is mounted

- The ramdisk's init has no line that mounts or opens a block device (small-image.md).
- The root, read 2026-12-23: `/etc/fstab` is the unconfigured comment alone; no udisks, lvm2, mdadm, cryptsetup, btrfs
  or zram package; no `modem` part (its `tqftpserv-populate-readwrite` mounts `persist`, and rmtfs reads the modem's
  partitions).
- To add: mask `systemd-gpt-auto-generator` in a part (a root in a tmpfs gives it no disk to search, which is not a
  thing to rely on).
- To test, on the built root in `pack-root.rs`: fstab has no device line, no `.mount`, `.swap` or `.automount` unit of
  ours or a package's for a block device, the generator masked, none of the packages above. On the machine that starts
  it, virtual or phone: `findmnt` lists no `/dev/` source and `/proc/swaps` is empty.
- udev still reads superblocks (`blkid`) and the kernel reads the partition table: reads, not mounts.
- `systemd-pstore` moves old records out of ramoops into the tmpfs: RAM, not storage. The old system's pstore was empty after
  both restarts of the first start (first-start-from-memory.md), so the run takes the root's logs over ssh before it ends it.

## What the shared tools lack

- **The generated init has no hand-over** (lab-tools `bringup/src/init.sh`: PID 1 ends in `while :; do sleep 3600`).
  image-install sends `switch_root` from the telnet shell, which is not PID 1; busybox refuses. walleye's lab has its own
  answer (`walleye-switch-root`, `walleye-handover`, a loop in its hand-written init). Surya is the second device: it
  belongs in `lpoco bringup initramfs init` - a `switch_root` program that asks PID 1, which stops udhcpd, telnetd and the
  serial shell, moves `/proc`, `/sys`, `/dev` and execs busybox's `switch_root`. Not to be written a second time here.
- Minor: image-install does not ask the bootloader's product (docs item `fastboot-asks-the-product`); the keeper's
  steps do.

## image-install and the pin

image-install is on lab-tools main (#885); it has no release yet. It reads `image-set.json` version 2, which osfact
0.57.0 writes with rootfs, boot and root, so **this design needs no move of surya's osfact pin** (read in the sources,
not run). What would change: a pinned image-install binary in device.toml beside osfact's; `[install]`; after each
pack `image-install plan now --device device.toml --set OUT/image-set.json`, again after every change to device.toml;
`image-install check` before a pack. The pin's move itself stays item `surya-osfact-landing-4`.

## Files of ours that would change

- device.toml: `[install]` (connection, root, root_connection, way_back, `lease.surya-root`), `[boot] back_wait`, the
  image's name, a second `[[boot.start]]` line with `--root /mm`.
- procedures: pack-small-image takes the second image (name `surya-root`, `boot-surya-root.img`); the kept
  `boot-surya-small.img` and its sha256 stay. A packer that runs `osfact pack now --built` over that ramdisk.
- parts: mask of the generator, blacklist of pm8916_wdt. Health joins when lpoco-health's arm64 .deb is released.

## Looked at and not taken

- A program of ours that pushes and enters: image-install already does (walleye's RAM root).
- An overlay over a read-only image pushed to RAM: more modules, more steps, nothing gained.
- A root on userdata: writes the phone.
