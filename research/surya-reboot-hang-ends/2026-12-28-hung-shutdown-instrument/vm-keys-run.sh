#!/bin/sh
# vm-keys-run.sh WORK: WORK holds arm.sh and send.sh as `--stage hung-poweroff` writes them, mods/{rtc-pl031,
# i6300esb,gpio-pl061}.ko built from proven/3, a static aarch64 busybox and vm-test.service (KillMode=none,
# ExecStart=/bin/sh /vm/test.sh)
set -e
W=$1
H=$(dirname "$(readlink -f "$0")")
S=$HOME/.local/share/devlab/xiaomi-surya
rm -rf "$W/overlay"; mkdir -p "$W/overlay/vm"
cp "$H/vm-keys-init.sh" "$W/overlay/init"; cp "$H/vm-keys-test.sh" "$W/overlay/vm/test.sh"
cp "$W"/mods/*.ko "$W/vm-test.service" "$W/overlay/vm/"
cp "$W/busybox" "$W/overlay/vm/busybox"; ln -s busybox "$W/overlay/vm/nc"
for f in arm send; do
  sed -e 's,drivers/pm8941-pwrkey,drivers/gpio-keys,g' -e 's,/\*:\*,/gpio-k*,g' -e 's,\[ \$n = 2 \],[ $n = 1 ],' \
      -e 's,/sys/kernel/debug/regmap/0-00/registers,/run/vm-registers,g' "$W/$f.sh" > "$W/overlay/vm/$f.sh"
done
chmod +x "$W/overlay/init"
( cd "$W/overlay" && find . | cpio -o -H newc 2>/dev/null | gzip ) > "$W/overlay.cpio.gz"
[ -s "$W/root.cpio.gz" ] || bsdtar -cf - --format=newc "@$S/root/37a3f5289ced/root.tar.gz" | gzip -1 > "$W/root.cpio.gz"
cat "$W/root.cpio.gz" "$W/overlay.cpio.gz" > "$W/initrd.gz"
timeout -k 5s 420 /nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64 -M virt \
  -cpu cortex-a57 -smp 4 -m 3072 -display none -nic none -monitor none -action reboot=shutdown,watchdog=reset \
  -device i6300esb -serial "file:$W/console" -kernel "$S/kernel/proven-fd78d17954a8-3/Image.gz" -initrd "$W/initrd.gz" \
  -append "console=ttyAMA0 printk.time=1 systemd.wants=vm-test.service systemd.log_target=kmsg panic=-1" </dev/null
echo "qemu ended $?"
