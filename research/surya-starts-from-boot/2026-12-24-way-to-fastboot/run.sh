#!/bin/sh
# The image that shows the way to fastboot, started on an emulated arm64 machine: the packed ramdisk and the kept
# kernel as they are, with what the phone has that the machine lacks laid over the ramdisk (petter-wrapper: the e1000
# card as usb0, a PCI serial port as the watchdog) and one more module, usb-storage, for the disk.
#   run.sh DIR: DIR holds disk.img (a partition table with a partition named userdata) and overlay.gz; console.txt and
#   line.txt are written into it. In a private network of its own, with no root and no way to a phone.
set -u
R=$(realpath "$1")
if [ "${IN_NS:-}" != 1 ]; then IN_NS=1 exec timeout -k 10s 10m unshare -Urn --kill-child -- "$0" "$R"; fi
D=$HOME/.local/share/devlab/xiaomi-surya
QEMU=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
BB=/usr/lib/initcpio/busybox
cd "$R" || exit 1
ip link set lo up
ip tuntap add tap0 mode tap
ip addr add 172.16.44.2/24 dev tap0
ip link set tap0 up
cat "$D/small-image/ramdisk-surya-word.gz" overlay.gz > ramdisk.vm.gz
: > pets
: > line.txt
nice -n 19 "$QEMU" -M virt -cpu cortex-a76 -smp 4 -m 1024 -no-reboot -display none -monitor none \
    -kernel "$D/kernel/proven-fd78d17954a8-1/Image.gz" -initrd ramdisk.vm.gz \
    -append "console=ttyAMA0 clk_ignore_unused panic=5 sysctl.kernel.panic_on_rcu_stall=1 ignore_loglevel" \
    -serial file:console.txt -chardev file,id=w,path=pets -device pci-serial,chardev=w \
    -netdev tap,id=n,ifname=tap0,script=no,downscript=no -device e1000,netdev=n \
    -device qemu-xhci -drive file=disk.img,if=none,id=d,format=raw \
    -device usb-storage,drive=d,logical_block_size=4096,physical_block_size=4096 &
q=$!
# the lab machine's part: read the finder's line, then answer with the word
i=0
until [ -s line.txt ] || [ $i -ge 300 ]; do
    { sleep 1; } | timeout 4 "$BB" nc 172.16.44.1 9003 > line.txt 2>/dev/null
    i=$((i + 1))
    sleep 1
done
{ echo bootloader; sleep 1; } | timeout 4 "$BB" nc 172.16.44.1 9003 > line-again.txt 2>/dev/null
wait "$q"
echo "machine ended $?" >> line.txt
