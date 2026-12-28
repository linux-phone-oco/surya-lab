#!/bin/sh
mount -t proc proc /proc; mount -t sysfs sys /sys; mount -t devtmpfs dev /dev
insmod /vm/rtc-pl031.ko; insmod /vm/i6300esb.ko heartbeat=30
cp /vm/vm-test.service /etc/systemd/system/
exec /usr/lib/systemd/systemd
