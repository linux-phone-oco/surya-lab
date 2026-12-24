# shell-logic: phone-side
# What is done and asked inside the virtual machine (README.md); every line goes to the serial console.
say() { echo "VMTEST $(cut -d' ' -f1 /proc/uptime) $*" >/dev/console; }
state() { say "ssh=$(systemctl is-active ssh.service) timer=$(systemctl is-active surya-up.timer) lease=$(cat /run/surya/lease 2>/dev/null)"; }
health() { say "health: $(sh /usr/lib/lpoco-health/device/base/surya-up.sh)"; }
up() { cut -d. -f1 /proc/uptime; }

until [ -s /run/surya/lease ] || [ "$(up)" -gt 600 ]; do sleep 1; done
say "first lease seen"
state
sleep 70
state
health

pid=$(systemctl show -p MainPID --value ssh.service)
say "kill -9 of sshd, pid $pid"
kill -9 "$pid"
sleep 5
say "after 5 s: pid $(systemctl show -p MainPID --value ssh.service), restarts $(systemctl show -p NRestarts --value ssh.service)"
state
sleep 70
state

say "mask and stop ssh.service"
systemctl mask ssh.service
systemctl stop ssh.service
state
sleep 70
state
health
say "failed units: $(systemctl list-units --failed --plain --no-legend | tr '\n' ';')"
say "surya-up.service: $(systemctl show -p Result -p ActiveState surya-up.service | tr '\n' ' ')"

# to the lease's own end: the petter is not here, the file says when it would fall back
while [ "$(up)" -le "$(cat /run/surya/lease)" ]; do sleep 10; done
say "the lease has passed"
state
health
say "lines of the kernel log that name surya-up: $(journalctl -k -b 0 -o cat --no-pager | grep -c surya-up)"
journalctl -k -b 0 -o cat --no-pager | grep surya-up | sed 's/^/VMTEST kernel-log: /' >/dev/console
say "done"
systemctl poweroff
