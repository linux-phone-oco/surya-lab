#!/bin/bash
# usage: stream.sh NAME ROOT.tar.gz END [EXTRA-CMDLINE] : does a sender of /dev/kmsg started in the ramdisk outlive the
# switch to the root? END is how the run ends: reboot | panic.
if [ "${IN_NS:-}" != 1 ]; then IN_NS=1 exec timeout -k 10s 12m unshare -Urnm --kill-child -- "$0" "$@"; fi
cd "$(dirname "$0")"; V=$PWD; name=$1 root=$2 end=$3 extra=${4:-}; R=$V/run-$name; rm -rf "$R"; mkdir -p "$R"
. ./ns.sh
t0=$(date +%s); at() { echo $(( $(date +%s) - t0 )); }
net_up; start_vm "$V/initrd.gz" "$extra"
until (exec 3<>/dev/tcp/172.16.44.1/23) 2>/dev/null; do sleep 1; kill -0 $QPID 2>/dev/null || { echo "qemu ended"; exit 1; }; done
exec 3<>/dev/tcp/172.16.44.1/23; cat <&3 > "$R/telnet" & 
say() { echo "[$(at) s] $*"; }
t() { printf '%s\n' "$1" >&3; }
until_said() { i=0; until grep -a -q "$1" "$R/telnet"; do sleep 1; i=$((i+1)); [ $i -lt ${2:-120} ] || { say "not said: $1"; return 1; }; done; }
say "telnet answers"
t 'for a in nc setsid switch_root tar sha256sum mountpoint gzip killall; do printf "APP %s %s\n" $a "$(command -v $a)"; done; echo DONE-''A'
until_said DONE-A
t 'setsid nc -l -p 9002 < /dev/kmsg > /dev/null 2>&1 &'
sleep 3
exec 4<>/dev/tcp/172.16.44.1/9002 && say "kmsg stream connected"
cat <&4 > "$R/stream" &
t 'nc -l -p 9001 < /dev/null > /tmp/root.tar.gz; echo RECEIVED-''$?'
sleep 3
timeout 300 bash -c "cat '$root' > /dev/tcp/172.16.44.1/9001"; say "pushed"
until_said 'RECEIVED-0' 300
t 'mkdir -p /mm && mount -t tmpfs -o size=1024m tmpfs /mm && gzip -dc /tmp/root.tar.gz | tar -x -C /mm && rm -f /tmp/root.tar.gz; echo UNPACKED-''$?'
until_said 'UNPACKED-0' 600; say "unpacked"
t 'switch_root /mm /sbin/init'
say "switch asked"
O="-F none -i $HOME/lab-material/surya/surya-test-image-ed25519 -o IdentitiesOnly=yes -o UserKnownHostsFile=/dev/null -o StrictHostKeyChecking=no -o LogLevel=ERROR -o ConnectTimeout=5 -o BatchMode=yes"
g() { timeout 200 ssh $O root@172.16.44.1 "$@" < /dev/null; }
i=0; until g true 2>/dev/null; do sleep 2; i=$((i+1)); [ $i -lt 150 ] || break; done; say "ssh answers"
g 'echo MARK-after-ssh > /dev/kmsg'
say "state: $(g 'systemctl is-system-running --wait')"
g 'echo "-- failed"; systemctl --failed --no-legend --plain; echo "-- mounts"; findmnt -rno TARGET,SOURCE,FSTYPE; echo "-- swaps"; cat /proc/swaps; echo "-- cmdline"; cat /proc/cmdline; echo "-- procs"; ps -eo pid,ppid,cgroup,cmd | grep -E "nc -l|petter" | grep -v grep; echo "-- petter"; dmesg | grep lpoco-lease-petter | tail -n 3; echo "-- lease dir"; ls -la /run/surya' > "$R/root.txt"
g 'echo MARK-after-running > /dev/kmsg'
up() { g "systemctl show -p ActiveEnterTimestampMonotonic -p ActiveState systemd-networkd dnsmasq | tr \"\\n\" \" \""; }
say "networkd, dnsmasq before: $(up)"
g "systemctl restart systemd-networkd dnsmasq; sleep 8; echo MARK-after-networkd-restart > /dev/kmsg"
say "networkd, dnsmasq after: $(up)"
g "printf \"[Service]\\nType=oneshot\\nExecStart=/bin/false\\n\" > /run/systemd/system/will-fail.service; systemctl daemon-reload; systemctl start will-fail; echo MARK-after-a-failed-unit > /dev/kmsg"
say "will-fail: $(g "systemctl is-failed will-fail")"
sleep 3
case $end in
  reboot) g 'echo MARK-reboot-asked > /dev/kmsg; reboot' ;;
  panic) g 'echo MARK-panic-asked > /dev/kmsg; sync; (sleep 2; echo c > /proc/sysrq-trigger) >/dev/null 2>&1 &' ;;
esac
i=0; while kill -0 $QPID 2>/dev/null && [ $i -lt 200 ]; do sleep 1; i=$((i+1)); done; say "qemu gone: $(kill -0 $QPID 2>/dev/null && echo no || echo yes)"
kill $QPID 2>/dev/null; sleep 2; say done
