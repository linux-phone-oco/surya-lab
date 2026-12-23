#!/bin/sh
# usage: run.sh NAME program|lapse : in a private network with no root and no way to a phone.
#   program  procedures/start-root-from-memory.rs from the lab copy, whole
#   lapse    image-install alone with the plan the program made: the root is left up and nothing renews its lease
# into run-NAME/: the program's or image-install's words, the console, the pets the watchdog got each second
set -u
R=$(dirname "$(realpath "$0")")
if [ "${IN_NS:-}" != 1 ]; then IN_NS=1 exec timeout -k 10s 18m unshare -Urnm --kill-child -- "$0" "$@"; fi
O=$R/run-$1; rm -rf "$O"; mkdir -p "$O"
export REH=$O
export QEMU=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
export KERNEL="$REAL_HOME/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/Image.gz"
export PHONE_BOOT="$REAL_HOME/.local/share/devlab/xiaomi-surya/small-image/boot-surya-root.img"
cp "$R/ramdisk.vm.gz" "$O/"
cd "$O" || exit 1
ip link set lo up; ip tuntap add tap0 mode tap; ip addr add 172.16.44.2/24 dev tap0; ip link set tap0 up
: > pets
t0=$(date +%s)
( while :; do echo "$(($(date +%s) - t0)) $(stat -c %s pets)"; sleep 1; done ) > pets.seconds 2>/dev/null &
s=$!
export PATH="$R/bin:$PATH" HOME="$R/home" CARGO_HOME="$REAL_HOME/.cargo" RUSTUP_HOME="$REAL_HOME/.rustup" XDG_CACHE_HOME="$REAL_HOME/.cache"
export CARGO_NET_OFFLINE=true
cd "$R/lab" || exit 1
if [ "$2" = program ]; then
  rust-script procedures/start-root-from-memory.rs --log "$O/runner.log" > "$O/program.log" 2>&1
  echo "program ended $? after $(($(date +%s) - t0)) s" >> "$O/program.log"
else
  # the push waits for a reader of the kernel log, which the program brings: here the host's busybox does it
  BB=/usr/lib/initcpio/busybox
  ( until { sleep 1; printf 'setsid nc -l -p 9002 < /dev/kmsg > /dev/null 2>&1 &\n'; sleep 3; } | timeout 8 $BB nc 172.16.44.1 23 > "$O/sender.log" 2>&1; grep -q "nc -l" "$O/sender.log"; do sleep 1; done
    until sleep 900 | $BB nc 172.16.44.1 9002 > "$O/kernel-stream.txt" 2>/dev/null; do sleep 1; done ) &
  set=$(sed -n 's/^set = "\(.*\)"$/\1/p' device.toml)
  XIAOMI_SURYA_SERIAL=fcbd04b4 "$IMAGE_INSTALL" run now --plan "$set/install.vm.toml" > "$O/program.log" 2>&1
  echo "image-install ended $? after $(($(date +%s) - t0)) s" >> "$O/program.log"
fi
[ -s "$O/qemu.pid" ] && while kill -0 "$(cat "$O/qemu.pid")" 2>/dev/null; do sleep 1; done
echo "machine ended after $(($(date +%s) - t0)) s" >> "$O/program.log"
kill $s 2>/dev/null; wait 2>/dev/null
awk '{ if ($2 != n) { if (at != "" && $1 - at > max) max = $1 - at; at = $1; n = $2 } }
     END { print "longest wait between pets " max " s; " n " bytes, the last at run second " at }' "$O/pets.seconds" > "$O/summary"
