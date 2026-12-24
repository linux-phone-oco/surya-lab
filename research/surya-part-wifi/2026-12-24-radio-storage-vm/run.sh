#!/bin/sh
# run.sh LAB-WORKTREE OUT: the part wifi's locks tried in a virtual machine with surya's kernel. The proven root
# (device.toml's set) booted as the initramfs, with the part's files as osfact composes them and rmtfs, tqftpserv and
# libqrtr1 of the root's snapshot laid over it; a disk with surya's partition names, persist with an unreplayed journal
# and modemst1 with an orphan list; a second disk, the control, with the same two images, set writable again and
# mounted, to show that these images are written by a mount. Both disks' partitions are summed before and after.
# Not the packed candidate: the units, the rules, the kernel and the userland are; the machine has no modem.
set -eu
W=$1; O=$2; D=$HOME/.local/share/devlab/xiaomi-surya
[ ! -e "$O" ] || { echo "$O is there already" >&2; exit 2; }
QEMU=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
S=https://snapshot.debian.org/archive/debian/20261218T000000Z/pool/main
mkdir -p "$O/debs" "$O/over" "$O/img/tree/rfs/msm/mpss"
set_dir=$D/root/858939dabcc5
tools=$D/root/.tools/0.61.0
cd "$O/debs"
for p in "r/rmtfs/rmtfs_1.3-1_arm64.deb 2e28fa91f2ce1fbff490a1cbd6ec0ba422a332832f3410e9eae473b2e8a5f1ea" \
	"t/tqftpserv/tqftpserv_1.3-1_arm64.deb bfadcc4656a986c53df4e8b8e7ef60566380453e7a5c3a500e257c55a21a7f70" \
	"q/qrtr/libqrtr1_1.1-2+b1_arm64.deb f6a6d0a25baf9e77435deab10e16ed5a4dcc36b3a7a9ecf57f7454943a773e89"; do
	url=${p% *}; sum=${p#* }; f=${url##*/}
	curl -sfL -o "$f" "$S/$url"
	echo "$sum  $f" | sha256sum -c --quiet
	sha256sum "$f"
	ar x "$f"; tar -xf data.tar.* -C "$O/over"; rm -f data.tar.* control.tar.* debian-binary
done
(cd "$W" && "$tools/osfact" compose --device device.toml --distro "$tools/surya-debian.toml" --commons "$tools/commons" --with wifi --format json) > "$O/composed.json"
jq -r '.parts[] | select(.name == "wifi") | .files[]' "$O/composed.json" | while read -r path; do
	mkdir -p "$O/over/$(dirname "$path")"
	jq -j --arg p "$path" '.files[] | select(.path == $p) | .content' "$O/composed.json" > "$O/over/$path"
	chmod "$(jq -r --arg p "$path" '.files[] | select(.path == $p) | .mode' "$O/composed.json")" "$O/over/$path"
done
u=$O/over/etc/systemd/system; mkdir -p "$u/multi-user.target.wants"
for s in rmtfs tqftpserv tqftpserv-populate-readwrite; do ln -s "/usr/lib/systemd/system/$s.service" "$u/multi-user.target.wants/$s.service"; done
# the part's services_off
for s in rmtfs-dir tqftpserv-populate-readwrite; do ln -sf /dev/null "$u/$s.service"; done
cat > "$u/vm-proof.service" <<'UNIT'
[Unit]
After=multi-user.target tqftpserv.service surya-storage-read-only.service
[Service]
Type=oneshot
ExecStart=/bin/sh /vm-proof.sh
StandardOutput=tty
StandardError=tty
TTYPath=/dev/console
UNIT
ln -s ../vm-proof.service "$u/multi-user.target.wants/vm-proof.service"
cat > "$O/over/vm-proof.sh" <<'PROOF'
say() { echo "PROOF $*"; }
state() {
	for b in /sys/class/block/sd*; do
		n=$(sed -n 's/^PARTNAME=//p' "$b/uevent"); read -r _ _ _ _ _ _ w _ _ _ _ _ _ x _ < "$b/stat"
		say "$1 ${b##*/} ${n:-disk} ro=$(cat "$b/ro") written=$w discarded=$x"
	done
}
say "lock $(systemctl is-active surya-storage-read-only) tqftpserv $(systemctl is-active tqftpserv) rmtfs $(systemctl is-active rmtfs)"
say "populate $(systemctl is-enabled tqftpserv-populate-readwrite 2>&1) $(systemctl is-active tqftpserv-populate-readwrite)"
journalctl -u surya-storage-read-only -o cat | sed 's/^/PROOF journal /'
systemctl show -p After tqftpserv.service rmtfs.service | grep -o 'surya-storage-read-only.service' | sed 's/^/PROOF after /'
say "mounted from /dev: $(findmnt -rno SOURCE | grep '^/dev/' | tr '\n' ' ')"
state at-start
# Debian's own line (populate-readwrite.sh), with the unit not asked
mkdir -p /mnt/persist
mount /dev/disk/by-partlabel/persist -o ro,noatime /mnt/persist 2>&1 | sed 's/^/PROOF mount-persist /'
mountpoint -q /mnt/persist && { say "persist is mounted"; umount /mnt/persist; }
sh /usr/libexec/tqftpserv/populate-readwrite.sh 2>&1 | sed 's/^/PROOF populate-script /'
mount -o ro /dev/disk/by-partlabel/modemst1 /mnt 2>&1 | sed 's/^/PROOF mount-modemst1 /'
mountpoint -q /mnt && { say "modemst1 is mounted"; umount /mnt; }
# a partition that comes later: the disk's partition table read again, each partition added anew
disk=/dev/$(lsblk -nro PKNAME /dev/disk/by-partlabel/persist)
blockdev --rereadpt "$disk" 2>&1 | sed 's/^/PROOF reread /'
udevadm settle
state after-reread
# writing is tried while everything is locked: bytes into each radio partition and its disk, and a read-write mount
disk=/dev/$(lsblk -nro PKNAME /dev/disk/by-partlabel/persist)
for p in "$disk" /dev/disk/by-partlabel/persist /dev/disk/by-partlabel/modemst1 /dev/disk/by-partlabel/modemst2 /dev/disk/by-partlabel/fsg /dev/disk/by-partlabel/fsc; do
	# udev reads a disk's partition table again after it was opened for writing: wait for the partition to be back
	udevadm settle; n=0; until [ -b "$p" ] || [ $n -ge 30 ]; do sleep 1; n=$((n+1)); done
	say "target $p $([ -b "$p" ] && echo "block $(readlink -f "$p") ro=$(blockdev --getro "$p")" || echo NOT-A-BLOCK-DEVICE: $(ls -ld "$p" 2>&1))"
	dd if=/dev/urandom of="$p" bs=4096 count=1 seek=4 conv=fsync status=none 2>/tmp/dd && say "dd $p WROTE" || say "dd $p refused: $(head -n 1 /tmp/dd)"
	if mount -o rw "$p" /mnt 2>/dev/null; then say "mount-rw $p: $(findmnt -no OPTIONS /mnt | cut -d, -f1)"; umount /mnt; else say "mount-rw $p refused"; fi
done
# the control: its own disk, its lock lifted, the same mounts
blockdev --setrw "/dev/$(lsblk -nro PKNAME /dev/disk/by-partlabel/control-journal)"
for p in control-journal control-orphan; do
	blockdev --setrw "/dev/disk/by-partlabel/$p"
	say "$p ro=$(blockdev --getro "/dev/disk/by-partlabel/$p")"
	mount -o ro "/dev/disk/by-partlabel/$p" /mnt 2>&1 | sed "s/^/PROOF mount-$p /"
	mountpoint -q /mnt && { say "$p mounted writable-device"; umount /mnt; }
done
sync
state at-end
say done
systemctl poweroff --no-block
PROOF
chmod 755 "$O/over/vm-proof.sh"
# the images: no mount is made on the lab machine
cd "$O/img"
echo mpss > tree/rfs/msm/mpss/server_check.txt
truncate -s 8M journal.img orphan.img
head -c 1024 /dev/zero | tr '\0' Z > block
printf 'journal_open\njournal_write -b 6000 block\njournal_close\n' > journal.cmds
for n in journal orphan; do mke2fs -q -t ext4 -b 1024 -d tree $n.img; done
debugfs -w -f journal.cmds journal.img > /dev/null 2>&1
dumpe2fs -h journal.img 2>/dev/null | grep -q needs_recovery
inode=$(debugfs -R 'stat /rfs/msm/mpss/server_check.txt' orphan.img 2>/dev/null | sed -n 's/^Inode: *\([0-9]*\).*/\1/p')
debugfs -w -R "set_super_value last_orphan $inode" orphan.img > /dev/null 2>&1
dumpe2fs -h orphan.img 2>/dev/null | grep -q '^First orphan inode'
for n in modemst2 fsg fsc; do head -c 4M /dev/urandom > $n.img; done
# disk NAME NAME=IMAGE...: a GPT disk, one partition a pair, each image written at its partition's start
disk() {
	out=$1; shift; truncate -s 64M "$out"; start=2048; table="label: gpt"
	for pair in "$@"; do
		img=${pair#*=}; size=$(($(stat -c %s "$img") / 512))
		table="$table
start=$start,size=$size,name=${pair%=*}"; start=$((start + size))
	done
	echo "$table" | sfdisk -q "$out"
	start=2048
	for pair in "$@"; do
		img=${pair#*=}; dd if="$img" of="$out" bs=512 seek=$start conv=notrunc status=none
		start=$((start + $(stat -c %s "$img") / 512))
	done
}
disk surya.img persist=journal.img modemst1=orphan.img modemst2=modemst2.img fsg=fsg.img fsc=fsc.img
disk control.img control-journal=journal.img control-orphan=orphan.img
sha256sum surya.img control.img > before
cd "$O"
bsdtar -cf - --format=newc "@$set_dir/root.tar.gz" > root.cpio
(cd over && find . | bsdcpio -o -H newc -R 0:0 --quiet) > over.cpio
cat root.cpio over.cpio | gzip -1 > initrd.gz
timeout -k 10s 15m nice -n 40 ionice -c 3 "$QEMU" -M virt -accel tcg,thread=multi -cpu cortex-a76 -smp 4 -m 3072 \
	-display none -no-reboot -nic none -kernel "$D/kernel/proven-fd78d17954a8-1/Image.gz" -initrd initrd.gz \
	-append "console=ttyAMA0 rdinit=/sbin/init panic=5" -serial file:console \
	-device qemu-xhci -drive file=img/surya.img,if=none,format=raw,id=a -device usb-storage,drive=a \
	-drive file=img/control.img,if=none,format=raw,id=b -device usb-storage,drive=b || echo "qemu ended $?"
cd img && sha256sum surya.img control.img > after
echo "--- before"; cat before; echo "--- after"; cat after
grep -a PROOF ../console
