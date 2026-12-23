#!/bin/sh
# usage: run.sh LAB-WORKTREE : the program from the rehearsal's lab copy against a virtual machine and the stand-ins,
# in a private network with no root. image-install is the pinned release, ssh is the host's, the log is read by it.
set -u
if [ "${IN_NS:-}" != 1 ]; then IN_NS=1 exec timeout -k 10s 14m unshare -Urnm --kill-child -- "$0" "$@"; fi
REH=$PWD; export REH
export QEMU=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
export KERNEL="$REAL_HOME/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/Image.gz"
rm -f booted qemu.pid calls console
ip link set lo up; ip tuntap add tap0 mode tap; ip link set tap0 address 02:00:00:44:00:02 up
printf '#!/bin/sh\n[ "$1" = bound ] && ip addr add "$ip/24" dev tap0 2>/dev/null\nexit 0\n' > dhcp; chmod +x dhcp
/usr/lib/initcpio/busybox udhcpc -f -i tap0 -t 0 -T 1 -A 1 -s "$REH/dhcp" > udhcpc.log 2>&1 &
d=$!
cd "$REH/lab" || exit 1
PATH="$REH/bin:$PATH" HOME="$REH/home" rust-script "$REH/lab/procedures/start-root-from-memory.rs" --log "$REH/runner.log" 2>&1
cd "$REH" || exit 1
echo "program ended with $?"
kill $d; [ -f qemu.pid ] && kill "$(cat qemu.pid)" 2>/dev/null
wait
