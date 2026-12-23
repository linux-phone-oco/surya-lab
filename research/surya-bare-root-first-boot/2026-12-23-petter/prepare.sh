#!/bin/sh
# Inside the container: the extra archives beside the image's ramdisk - the released petter, and for the other
# machine Debian's own modules (already fetched and unpacked under /k/x).
set -eu
apt-get -qq install -y --no-install-recommends kmod >/dev/null
V=6.12.122+deb13-arm64
rm -rf /k/petter /k/mods
mkdir -p /k/petter/bin /k/mods/lib/modules
install -m 0755 /emu/petter /k/petter/bin/lpoco-lease-petter
depmod -b /k/x/usr "$V"
cp -r "/k/x/usr/lib/modules/$V" /k/mods/lib/modules/
(cd /k/petter && find . | cpio -o -H newc --quiet | gzip -9n) >/k/petter.gz
(cd /k/mods && find . | cpio -o -H newc --quiet | gzip -1n) >/k/mods.gz
cat /emu/ramdisk.gz /k/petter.gz >/k/rd-surya.gz
cat /emu/ramdisk.gz /k/petter.gz /k/mods.gz >/k/rd-imx.gz
cp "/k/x/boot/vmlinuz-$V" /k/Image-debian
cp "/k/x/usr/lib/linux-image-$V/freescale/imx8mp-evk.dtb" /k/imx.dtb
ls -l /k/*.gz /k/Image-debian
