#!/bin/busybox sh
# The virtual machine's own start, never part of the root: the four modules Debian's cloud kernel keeps apart, the root as
# it was packed, and, in /run only, the name usb0 for the network card that stands in for the phone's cable.
/bin/busybox mount -t proc proc /proc; /bin/busybox mount -t sysfs sysfs /sys; /bin/busybox mount -t devtmpfs dev /dev
for m in failover net_failover virtio_net virtio_blk; do /bin/busybox insmod /m/$m.ko || echo "NOT LOADED $m"; done
n=0; while [ ! -b /dev/vda ] && [ "$n" -lt 50 ]; do /bin/busybox usleep 100000; n=$((n+1)); done
/bin/busybox mount -t ext4 -o rw /dev/vda /root || { echo "NO ROOT"; /bin/busybox poweroff -f; }
/bin/busybox mount -t tmpfs -o mode=755,nosuid,nodev tmpfs /root/run
/bin/busybox mkdir -p /root/run/systemd/network
printf '[Match]\nMACAddress=52:54:00:44:00:01\n\n[Link]\nName=usb0\n' >/root/run/systemd/network/10-usb0.link
/bin/busybox umount /proc /sys /dev; exec /bin/busybox switch_root /root /sbin/init
