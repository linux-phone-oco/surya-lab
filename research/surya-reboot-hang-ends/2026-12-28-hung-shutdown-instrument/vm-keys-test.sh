#!/bin/sh
# Run by vm-test.service. arm.sh and send.sh are the stage's own for `--stage hung-poweroff`, with four things stood
# in by sed before the boot (vm-keys-run.sh): the key driver is gpio-keys, its one device, and the registers a file.
exec > /dev/console 2>&1
# stands in for the petter of the memory image: holds the watchdog, pets, has no magic close; systemd-shutdown kills it
setsid sh -c 'exec 3>/dev/watchdog0; while :; do echo -n . >&3; sleep 2; done' &
printf '085a: 07\n085b: 80\n' > /run/vm-registers
PATH=/vm:$PATH setsid nc -l -p 9002 < /dev/kmsg > /dev/null 2>&1 &
sleep 8
echo "vm: before: $(ls /sys/bus/platform/drivers/gpio-keys | tr '\n' ' ')"
journalctl -b -u systemd-logind --no-pager -o cat | sed 's/^/vm: logind: /'
sh /vm/arm.sh; echo "vm: arm ended $?"
sleep 20
echo "vm: after: $(ls /sys/bus/platform/drivers/gpio-keys | tr '\n' ' ')"
echo "vm: inputs: $(ls /dev/input 2>/dev/null | tr '\n' ' ')"
echo "vm: state: $(systemctl is-system-running) logind: $(systemctl is-active systemd-logind) jobs: $(systemctl list-jobs --no-legend | grep -v vm-test | tr '\n' ' ')"
echo "vm: failed: $(systemctl --failed --no-legend --plain | tr '\n' ' ')"
journalctl -b -u systemd-logind --no-pager -o cat --since -25s | sed 's/^/vm: logind since: /'
sh /vm/send.sh; echo "vm: send ended $?"
