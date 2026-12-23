#!/bin/sh
# The small image's kernel and ramdisk started on QEMU's arm64 virt machine, inside a debian:trixie container:
#   docker run --rm --init -v FOLDER:/emu:ro debian:trixie sh /emu/run.sh
# FOLDER holds this file, the kernel's Image.gz and the ramdisk as ramdisk.gz. It is not the phone: no device tree of
# ours, no watchdog, no USB controller.
set -eu
apt-get -qq update >/dev/null
DEBIAN_FRONTEND=noninteractive apt-get -qq install -y --no-install-recommends qemu-system-arm >/dev/null
cd /emu
BASE="clk_ignore_unused panic=5 sysctl.kernel.panic_on_rcu_stall=1 ignore_loglevel console=ttyAMA0"
QEMU="timeout 150 qemu-system-aarch64 -M virt -cpu cortex-a76 -smp 2 -m 2048 -nographic -no-reboot -nic none -kernel Image.gz -initrd ramdisk.gz"
echo "=== 1: the image's own init"
$QEMU -append "$BASE" </dev/null || echo "qemu ended with $?"
echo "=== 2: the same init run from a shell, then what it made"
{
    sleep 20
    echo '/bin/busybox --install -s /bin; mount -t proc p /proc; /init >/tmp/i 2>&1 &'
    sleep 100
    echo 'exec </dev/ttyAMA0 >/dev/ttyAMA0 2>&1'
    echo 'echo "--- modules"; cut -d" " -f1 /proc/modules; echo "--- gadget"; ls /sys/kernel/config/usb_gadget/g1/functions'
    echo 'cat /sys/kernel/config/usb_gadget/g1/strings/0x409/*; echo "--- image"; cat /etc/image-name; uname -r; cat /proc/uptime'
    echo '--- storage; grep -E "sd[a-z]|ufs" /proc/mounts || echo "nothing of the storage is mounted"; echo "--- end"'
    sleep 5
    echo 'poweroff -f'
} | $QEMU -append "$BASE rdinit=/bin/sh" || echo "qemu ended with $?"
