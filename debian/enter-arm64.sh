#!/bin/sh
# enter-arm64.sh DEBIAN PACKAGES - run by check.sh as root of a user namespace, in its work folder: unpacks root.tar, registers
# the emulator in this namespace, and runs in-the-root.sh in the arm64 root.
set -eu
debian=${1:?usage: enter-arm64.sh DEBIAN PACKAGES}; packages=${2:?usage: enter-arm64.sh DEBIAN PACKAGES}
mkdir root; tar -xpf root.tar -C root
mkdir root/check root/check/packages root/check/rootfs
cp "$packages"/*.deb root/check/packages/; cp -r "$debian/../rootfs/." root/check/rootfs/; cp "$debian/in-the-root.sh" root/check/
mount -t binfmt_misc binfmt_misc /proc/sys/fs/binfmt_misc
printf '%s' ':surya-aarch64:M::\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\xb7\x00:\xff\xff\xff\xff\xff\xff\xff\x00\xff\xff\xff\xff\xff\xff\xff\xff\xfe\xff\xff\xff:'"$PWD/qemu-aarch64"':F' >/proc/sys/fs/binfmt_misc/register
mount --bind root root; mount -t proc proc root/proc; mount -t tmpfs tmpfs root/run; mount --rbind /dev root/dev
cat /etc/resolv.conf >root/etc/resolv.conf
# nothing of the host's environment enters: its PATH, locale and TMPDIR each broke a run
exec env -i HOME=/root LC_ALL=C.UTF-8 PATH=/usr/sbin:/usr/bin:/sbin:/bin chroot root /bin/sh /check/in-the-root.sh now
