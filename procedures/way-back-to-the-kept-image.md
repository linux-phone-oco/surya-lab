# The way back to the kept image

How a person puts surya (POCO X3 NFC, Huaxing panel) back on the system it had before Debian, from the lab machine, when
nothing else starts. **It erases everything in the phone's `userdata`.** Written 2026-12-23 from what flashed it on
2026-11-10 (`flash/flash.sh` in git history before aa7da08, and lab-tools' `devlab/src/flash.rs`: the same two
writes); these lines as they stand here have not been run on the phone.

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

## The steps

1. Check the files. Every line must say `OK`; if one does not, stop and use `surya-audio/image-fresh-stock/`, checked the same way.

   ```bash
   cd ~/.local/share/devlab/xiaomi-surya/way-back && sha256sum -c SHA256SUMS
   ```

2. Phone off, on USB, held in its bootloader: volume down and power together until it says FASTBOOT.
3. Ask it who it is. Surya answers `product: surya` and `serialno: fcbd04b4`. If either differs, stop: it is another phone.

   ```bash
   fastboot -s fcbd04b4 getvar product
   ```

   ```bash
   fastboot -s fcbd04b4 getvar serialno
   ```

4. Write U-Boot, then the image. No other partition is written.

   ```bash
   fastboot -s fcbd04b4 flash boot u-boot-sm7150-xiaomi-surya-huaxing.img
   ```

   ```bash
   fastboot -s fcbd04b4 flash userdata 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img
   ```

5. Restart it.

   ```bash
   fastboot -s fcbd04b4 reboot
   ```

The first start is slow, because it grows the system to fill the storage: that is not a hang.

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
- `lpoco lab flash` is refused (`[fastboot]` has no `writes`): the reflash is the steps above, by a person.
- A reflashed phone has sshd off (above), so `lpoco lab`, the read-off and the start's "the old system is back" do not
  reach it until ssh is switched on again; how that is done on this image is not written down.
- The image's sectors are 4096 bytes: a tool that opens it must be told so (`lpoco lab flash` takes 512 unless said).
