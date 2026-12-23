#!/bin/sh
# Inside the same container, after prepare.sh: one boot of Debian's arm64 kernel on QEMU's imx8mp-evk, whose
# watchdog imx2_wdt drives.  run-imx.sh SECONDS
set -eu
cd /k
{ sleep 45; cat /emu/setup-imx; sleep "$1"; } |
    timeout "$(($1 + 55))" qemu-system-aarch64 -M imx8mp-evk -smp 4 -m 3G -display none -monitor none \
        -serial null -serial stdio -kernel Image-debian -dtb imx.dtb -initrd rd-imx.gz \
        -nic user,net=172.16.44.0/24,host=172.16.44.2,hostfwd=tcp::2323-172.16.44.1:23 \
        -append "console=ttymxc1,115200 panic=5 rdinit=/bin/sh"
