#!/bin/sh
# usage: mk-initrd.sh RAMDISK OUT : the packed ramdisk, with a second cpio over it that renames the card to usb0 and
# runs a copy of the image's own /init changed in three places for a virtual machine: no wait for a USB controller
# that is not there, a petter window long enough with no watchdog, and a STAND-IN for the hand-over lab-tools has not
# released (switch_root asks PID 1).
set -eu
ramdisk=$1; out=$2; t=$(mktemp -d); mkdir "$t/o" "$t/s"
(cd "$t/s" && gzip -dc "$ramdisk" | cpio -id --quiet init 2>/dev/null)
sed -e 's/\$n -lt 60/$n -lt 1/' -e 's/--window 180/--window 880/' -e '/^say "ready"$/,$d' "$t/s/init" > "$t/o/init.real"
cat >> "$t/o/init.real" <<'INIT'
# STAND-IN, not the product: lab-tools' hand-over is not released
mkfifo /tmp/handover
rm -f /bin/switch_root
printf '#!/bin/sh\necho "$1 $2" > /tmp/handover\nsleep 30\n' > /bin/switch_root
chmod 755 /bin/switch_root
say "ready"
read -r new cmd < /tmp/handover
say "handing over to $new $cmd"
killall udhcpd telnetd
for m in proc sys dev; do mount -o move /$m "$new/$m"; done
exec /bin/busybox switch_root "$new" "$cmd"
INIT
printf '#!/bin/busybox sh\n/bin/busybox ip link set eth0 name usb0\nexec /init.real\n' > "$t/o/init"
chmod 755 "$t/o/init" "$t/o/init.real"
(cd "$t/o" && printf 'init\ninit.real\n' | cpio -o -H newc -R 0:0 --quiet | gzip -n) > "$t/o.gz"
cat "$ramdisk" "$t/o.gz" > "$out"
rm -rf "$t"
