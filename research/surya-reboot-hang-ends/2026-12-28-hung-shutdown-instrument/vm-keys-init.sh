#!/bin/sh
# /init of the overlay laid over surya's root: the VM's drivers, then the root's own systemd
mount -t proc proc /proc; mount -t sysfs sys /sys; mount -t devtmpfs dev /dev
insmod /vm/rtc-pl031.ko; insmod /vm/i6300esb.ko heartbeat=30
# QEMU's virt board has a power key (gpio-keys, KEY_POWER) behind a pl061: with it the root has a real key to watch
insmod /vm/gpio-pl061.ko
cp /vm/vm-test.service /etc/systemd/system/
exec /usr/lib/systemd/systemd
