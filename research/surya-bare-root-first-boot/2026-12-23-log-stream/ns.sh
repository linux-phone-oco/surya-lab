# shellcheck shell=bash
# sourced inside the private network namespace: qemu() and the lab machine's side of the cable
Q=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
BB=/usr/lib/initcpio/busybox
K=$HOME/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/Image.gz
CMDLINE="clk_ignore_unused panic=5 sysctl.kernel.panic_on_rcu_stall=1 ignore_loglevel"
net_up() {
  ip link set lo up; ip tuntap add tap0 mode tap; ip link set tap0 address 02:00:00:44:00:02 up
  printf '#!/bin/sh\n[ "$1" = bound ] && ip addr add "$ip/24" dev tap0 2>/dev/null\nexit 0\n' > "$R/dhcp"; chmod +x "$R/dhcp"
  "$BB" udhcpc -f -i tap0 -t 0 -T 1 -A 1 -s "$R/dhcp" > "$R/udhcpc" 2>&1 &
  DPID=$!; trap 'kill $DPID $QPID 2>/dev/null' EXIT
}
# start INITRD EXTRA-CMDLINE
start_vm() {
  "$Q" -M virt -cpu max -smp 4 -m 4096 -display none -no-reboot -kernel "$K" -initrd "$1" \
    -append "console=ttyAMA0 $CMDLINE $2" -netdev tap,id=n,ifname=tap0,script=no,downscript=no \
    -device e1000,netdev=n,mac=52:54:00:44:00:01 -serial file:"$R/console" > "$R/qemu" 2>&1 &
  QPID=$!
}
