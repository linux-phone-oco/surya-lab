#!/bin/sh
# Inside a debian:trixie container with qemu-system-arm: one boot of our kernel with the small image's ramdisk
# (/emu/rd-image.gz; in the runs before the petter was packed, that ramdisk and the petter as a second archive) on
# QEMU's virt machine, which has no watchdog our kernel drives.  run-surya.sh SECONDS
# The lines of setup-surya are typed into the serial console; the telnet shell is at the container's port 2323. A
# restart shows as the kernel's first lines printed again.
set -eu
{ sleep 25; cat /emu/setup-surya; sleep 75; echo 'route add default gw 172.16.44.2'; sleep "$1"; } |
    timeout "$(($1 + 110))" qemu-system-aarch64 -M virt -cpu cortex-a76 -smp 2 -m 2048 -nographic \
        -kernel /emu/Image-surya.gz -initrd /emu/rd-image.gz \
        -netdev user,id=n,net=172.16.44.0/24,host=172.16.44.2,hostfwd=tcp::2323-172.16.44.1:23 \
        -device e1000e,netdev=n,romfile= -append "console=ttyAMA0 panic=5 rdinit=/bin/sh"
