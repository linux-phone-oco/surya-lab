# The way back to the kept image

How surya (POCO X3 NFC, Huaxing panel) is put back on the system it had before Debian, from the lab machine, when
nothing else starts. **With `userdata` written, everything in it is erased.** The writes are those that flashed it on
2026-11-10 (`flash/flash.sh` in git history before aa7da08); the program has not written to the phone.

## What it uses

`~/.local/share/devlab/xiaomi-surya/way-back/` on the lab machine: read-only files and their `SHA256SUMS`, a checked copy
of `~/Projects/surya-audio/image-fresh-stock/` and of the U-Boot images in `~/Projects/surya-audio/image/`.

| File | Goes to | sha256 |
|---|---|---|
| `20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img`, 2845835264 bytes | `userdata` | `202298d9c2eba1aaa8265044072d91e07169a254c7daa0d99c6ca14bb0a31c85` |
| `u-boot-sm7150-xiaomi-surya-huaxing.img`, 630784 bytes | `boot` | `279902a1055c9c86eca8b7ff0f3e8a479929e4cf1326887be452da4e10afe5e4` |
| `u-boot-sm7150-xiaomi-surya-tianma.img`, 630784 bytes | not this phone: the other panel | `452d55e3008b571c332589c7537a14a9ed31b4c9a156181f7b1d33e5d4b45545` |

**Never** use the image of the same name in `surya-audio/image/`: it was written to after its download
(`f0261713...`). The two copies on the lab machine lie on its one disk. A third is on the lab's Pixel 2 since 2026-12-23
(research `surya-way-back-two-places`): `/data/local/tmp/surya-way-back/surya-way-back.tar.zst`, sha256
`f1a46ab7ae5697d3ddcbd2eeeef0c63cfbfcdf7e3d4a7cccda968f2fddb0d98d`, these files, their sums and this page in one archive.
If the lab machine's disk is lost: ask walleye's lane for it (`adb pull`), check the sum, `zstd -dc FILE | tar xf -`.

## The way back is one program

Nobody types a flash command: `procedures/way-back-to-the-kept-image.rs`, on the lab machine, surya at its fastboot
screen (from a root of ours it gets there by the word; by hand, volume down and power until it says FASTBOOT).
`--dry-run` lists every write of a stage and does nothing.

| Stage | What it does |
|---|---|
| `--stage files` (or none) | the two files by their sums and the list beside them; says where the second copy lies, does not read it |
| `--stage read` | brings surya to its fastboot screen itself (from its old system by `restart2`), asks `product`, `serialno`, `unlocked`, the size of `boot` and `userdata`, `max-download-size`, the battery by `getvar` only, and sends it home again |
| `--stage put-back-boot` | writes `boot`, restarts, waits for the old system over ssh: for when `userdata` was never touched |
| `--stage put-back-boot-and-userdata` | writes `userdata`, then `boot`, restarts, waits for an answer at its address over the cable: leave it powered; its first start may stop at `Press Enter to continue` on its screen |

The two writing stages run whole (`--from` is refused), need the phone's lease, make every check of `read` before the
first write, and sum each file again just before it is written. Nothing but `boot` and `userdata` can be named in the
program.

`put-back-boot-and-userdata` erases `userdata`, so until our own write has begun it refuses: where surya's old system
answers, and where no log under `~/.local/share/devlab/xiaomi-surya/write/` is image-install's log of a write that zeroed
`userdata`'s first MiB. Our write is run from a folder there, so that its log lies there by itself. No switch passes
over either.

A run that ends early says a letter and where the phone is: **g** a condition not met, nothing written; **w** the write
of `userdata` failed; **b** the write of `boot` failed; **r** the restart not taken; **n** restarted and nothing seen.
After w or b the phone stays at its fastboot screen: do not restart it, run the stage again.

### Why `userdata` goes back first

The writes are made from the bootloader's own fastboot, so a restart in the middle is a crash or a lost cable and
battery. What `boot` holds then decides where it lands (first-write.md). While `userdata` is being written `boot` still
holds our image, which finds no root there and goes to the bootloader by itself. U-Boot first would instead stand in its
menu over a half written `userdata`, where only a key helps. So U-Boot goes back last, when the system it starts is
whole. Where `boot` already holds U-Boot (after `put-back-boot`), a restart during the `userdata` write stands in that
menu: hold volume down and power for FASTBOOT and run the stage again.

No partition can be read back over `fastboot`: what shows the write is the system that starts. The first start of the
downloaded image is slow, because it grows the system to fill the storage: that is not a hang.

## With the lab machine gone

The files are in the archive on the Pixel 2 (above). On any machine with `fastboot`: check them with
`sha256sum -c SHA256SUMS`, make sure `fastboot getvar product` says `surya`, then `fastboot flash userdata` with the
`.img` of 2.8 GB, then `fastboot flash boot` with the `huaxing` U-Boot, then `fastboot reboot`. No other partition.
## What comes back, and what does not

The image comes back as it was downloaded: Nura v26.06 with Sxmo, its own kernel, sshd off, none of our sound work.
What we added since is in this repository and its history. What only the phone held (calibration partitions, saved
connections, its own number) is not in the image: reading it off first is item `surya-read-off-before-the-wipe`.

## The old system, while it is still on the phone

Until the wipe (item `surya-bare-root-default`) the storage holds it, and a start from memory that ends falls back to
it. Nothing more is tried on it (decision `2026-12-23-surya-old-system-gets-no-more-work`): it is reached to read it off
(`read-off-before-the-wipe.rs`) and to see it back after a start.

- It answers ssh over USB at 172.16.42.1, user `user` (`device.toml` `[connection]`), reached through `lpoco lab phone`;
  its password is in `~/.config/devlab/xiaomi-surya/password` on the lab machine, mode 600.
- It starts by U-Boot and systemd-boot from its own EFI partition; its kernel is `7.1.0-sm7150-calls+`, changed in place
  from the downloaded image, so a reflash does not bring that back.
- The downloaded image's device tree has a sha256 starting `a43d069d0a49adcd`. Compare before trusting a flash: an image
  called the reference once carried an old test device tree, without a sound card.
- `lpoco lab flash` is refused (`[fastboot]` has no `writes`): the way back writes with `fastboot` itself, by the
  program above, on the coordinator's go only.
- A reflashed phone has sshd off (above), so `lpoco lab`, the read-off and the start's "the old system is back" do not
  reach it until ssh is switched on again; how that is done on this image is not written down.
- The image's sectors are 4096 bytes: a tool that opens it must be told so (`lpoco lab flash` takes 512 unless said).
