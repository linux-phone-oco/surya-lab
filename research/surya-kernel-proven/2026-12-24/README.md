# proven/1 packed and rehearsed (2026-12-23/24)

The root declared now is set `f83094bc77fd`. The set rehearsed whole in a virtual machine is `2790cb36b5cd`, by the
scripts of `../../surya-bare-root-first-boot/2026-12-23-vm-rehearsal/` with proven/1's kernel as the machine's.

**The one difference** between the two: in `usr/share/osfact/composition` the line `part health/suite unproven` became
`part health/suite 20261223-210618`. Same `boot.img` (d6096c40...), same file list with the same sizes and times.

**Rehearsed (2790cb36b5cd)**: ended (n), only on hardware the virtual machine lacks (panel, backlight, vibrator, NFC,
USB, PMIC, buttons, RTC, battery, charger, thermal zones, ramoops, the SoC's watchdog; no block device to read for
"written"), with the three known gaps. `composed-base` passed: kernel `int/surya/proven/fd78d17954a8/1`, release
`7.1.0-sm7150-proven-1`.

**Two later tries with f83094bc77fd** ended (j): the unpack did not end within image-install's own 60 s, which no
setting widens, with the lab machine at load 20 to 30 from other work. A host-side timing (the phone unpacks in 3 s,
research `surya-unpack-time`); the earlier rehearsal's README notes the same on a busy host.

Not shown: the USB gadget, the real watchdog, `restart2`, the bootloader, the phone's speed, any health line on the phone.
