#!/bin/sh
# run.sh VERB LIMIT_S
Q=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
rm -f $1.fifo; mkfifo $1.fifo; exec 3<>$1.fifo; echo '{"execute":"qmp_capabilities"}' >&3
timeout -k 5s $2 $Q -M virt -cpu cortex-a57 -smp 4 -m 3072 -display none -nic none \
  -action reboot=shutdown,watchdog=reset -device i6300esb -serial file:$1.console -qmp stdio \
  -kernel $HOME/.local/share/devlab/xiaomi-surya/kernel/proven-fd78d17954a8-3/Image.gz -initrd initrd.gz \
  -append "console=ttyAMA0 printk.time=1 VERB=$1 systemd.wants=vm-test.service systemd.log_target=kmsg panic=-1" <$1.fifo > $1.qmp 2>&1
echo "$1 ended $?"; rm $1.fifo
