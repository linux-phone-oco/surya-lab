#!/bin/sh
# usage: initrd.sh VM : VM/initrd.gz from the unpacked busybox-static and linux-image .debs under VM/k.
set -eu
V=$1; D=$(dirname "$0"); t=$V/initrd; rm -rf "$t"; mkdir -p "$t/bin" "$t/m" "$t/proc" "$t/sys" "$t/dev" "$t/root"
cp "$V"/k/busybox-static/usr/bin/busybox "$t/bin/"; cp "$D/initrd-init.sh" "$t/init"; chmod 755 "$t/init"
for m in failover net_failover virtio_net virtio_blk; do xz -dc "$(find "$V/k" -name "$m.ko.xz")" >"$t/m/$m.ko"; done
(cd "$t" && find . | cpio -o -H newc -R 0:0 --quiet | gzip -n) >"$V/initrd.gz"
