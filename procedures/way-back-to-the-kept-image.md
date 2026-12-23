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
(`f0261713...`). Both copies are on the lab machine's one disk; a copy on another disk is still to be made
(item `surya-stock-image-second-copy`).

## The steps

1. Check the files. Every line must say `OK`; if one does not, stop and use `surya-audio/image-fresh-stock/`, checked the same way.

   ```bash
   cd ~/.local/share/devlab/xiaomi-surya/way-back && sha256sum -c SHA256SUMS
   ```

2. Phone off, on USB, held in its bootloader: volume down and power together until it says FASTBOOT.
3. Read its serial. It must be surya's: the lab can hold a second phone in fastboot. Surya's is not recorded yet
   (likely `dc21014b`, item `surya-fastboot-serial`), so unplug every other phone first.

   ```bash
   fastboot devices
   ```

4. Write U-Boot, then the image, with that serial in place of `SERIAL`. No other partition is written.

   ```bash
   fastboot -s SERIAL flash boot u-boot-sm7150-xiaomi-surya-huaxing.img
   ```

   ```bash
   fastboot -s SERIAL flash userdata 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img
   ```

5. Restart it.

   ```bash
   fastboot -s SERIAL reboot
   ```

The first start is slow, because it grows the system to fill the storage: that is not a hang.

## What comes back, and what does not

The image comes back as it was downloaded: Nura v26.06 with Sxmo, its own kernel, sshd off, none of our sound work.
What we added since is in this repository and its history. What only the phone held (calibration partitions, saved
connections, its own number) is not in the image: reading it off first is item `surya-read-off-before-the-wipe`.
