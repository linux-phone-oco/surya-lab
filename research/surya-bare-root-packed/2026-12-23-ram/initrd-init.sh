#!/bin/busybox sh
# The virtual machine's own start, never part of the root, the way the phone enters it: root.tar.gz, which the machine has
# as a raw disk, unpacked into a tmpfs of [install.root] size_mib and entered by switch_root into its own init. The disk is
# read and never mounted. In /run only: the name usb0 for the network card that stands in for the phone's cable.
# Straight lines, no check of its own: where a line fails the root does not come up, and the console says why.
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t sysfs sysfs /sys
/bin/busybox mount -t devtmpfs dev /dev
/bin/busybox insmod /m/failover.ko
/bin/busybox insmod /m/net_failover.ko
/bin/busybox insmod /m/virtio_net.ko
/bin/busybox insmod /m/virtio_blk.ko
/bin/busybox sleep 2
/bin/busybox mount -t tmpfs -o size=1024m tmpfs /root
/bin/busybox echo "unpacking at $(/bin/busybox cut -d' ' -f1 /proc/uptime)"
/bin/busybox gzip -dc /dev/vda | /bin/busybox tar -x -C /root
/bin/busybox echo "unpacked at $(/bin/busybox cut -d' ' -f1 /proc/uptime)"
/bin/busybox mount -t tmpfs -o mode=755,nosuid,nodev tmpfs /root/run
/bin/busybox mkdir -p /root/run/systemd/network
/bin/busybox printf '[Match]\nMACAddress=52:54:00:44:00:01\n\n[Link]\nName=usb0\n' >/root/run/systemd/network/10-usb0.link
/bin/busybox umount /proc /sys /dev
exec /bin/busybox switch_root /root /sbin/init
