#!/bin/sh
# The small image's own init on QEMU's virt machine, its telnet shell at the container's port 2323, for the start
# program's ignored test of its real shell and lease (never a phone):
#   docker run --rm --init -p 127.0.0.1:23230:2323 -v FOLDER:/emu:ro debian:trixie sh /emu/run.sh
# FOLDER holds this file, the kernel's Image.gz and the ramdisk as ramdisk.gz. There is no USB there: an emulated
# network card is named usb0 before the init runs, so the init raises its address and telnetd on it as written.
set -eu
apt-get -qq update >/dev/null
DEBIAN_FRONTEND=noninteractive apt-get -qq install -y --no-install-recommends qemu-system-arm >/dev/null
cd /emu
{
    sleep 30
    echo '/bin/busybox --install -s /bin; ip link set eth0 name usb0; /init >/dev/ttyAMA0 2>&1 &'
    sleep 90
    # docker's forwarder reaches the guest from another net: the answers need a route back
    echo 'route add default gw 172.16.44.2'
    sleep 400
    echo 'poweroff -f'
} | timeout 600 qemu-system-aarch64 -M virt -cpu cortex-a76 -smp 2 -m 2048 -nographic -no-reboot -kernel Image.gz \
    -initrd ramdisk.gz -netdev user,id=n,net=172.16.44.0/24,host=172.16.44.2,hostfwd=tcp::2323-172.16.44.1:23 \
    -device e1000e,netdev=n,romfile= -append "console=ttyAMA0 rdinit=/bin/sh"
