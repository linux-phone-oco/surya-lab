#!/bin/busybox sh
B=/bin/busybox
$B mount -t proc proc /proc; $B mount -t devtmpfs dev /dev; $B mount -t sysfs sys /sys
$B insmod /rtc-pl031.ko
$B insmod /i6300esb.ko heartbeat=30
$B insmod /lpoco_hang_shutdown.ko armed=$ARMED backstop_s=$BACKSTOP poweroff_restarts=$REDIRECT
if [ "$WD" = 1 ]; then
	$B sh -c 'exec 3>/dev/watchdog0; while :; do echo -n . >&3; /bin/busybox sleep 2; done' &
	petter=$!
	$B sleep 6
	kill $petter
	echo "vm: petter killed, watchdog left armed" > /dev/kmsg
fi
echo "vm: $VERB asked" > /dev/kmsg
$B $VERB -f
$B sleep 300
