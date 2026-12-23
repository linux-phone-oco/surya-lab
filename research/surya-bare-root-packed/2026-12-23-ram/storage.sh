# What the root entered from memory says of the storage, asked after ../2026-12-23/first.sh (the commands file sources both).
say "the check of [install.root], as device.toml words it"
g "systemctl is-system-running --wait && ! findmnt -rno SOURCE | grep '^/dev/' && test \"\$(wc -l < /proc/swaps)\" -le 1"; echo "status $?"
say "mounts"; g 'findmnt -rno TARGET,SOURCE,FSTYPE'
say "swaps"; g 'cat /proc/swaps'
say "disks seen, none mounted"; g 'ls /sys/class/block; grep -c "^/dev/" /proc/mounts; cat /etc/fstab'
say "the GPT generator, its mask, and what a reload of the generators says of it"
g 'ls -l /etc/systemd/system-generators/; systemd-analyze log-level debug; systemctl daemon-reload; sleep 2; systemd-analyze log-level info; journalctl -b --no-pager -o cat | grep -i gpt-auto'
say "the PMIC watchdog"; g 'cat /etc/modprobe.d/surya-no-pmic-watchdog.conf; modprobe --showconfig | grep pm8916'
say "units asked of the block layer"; g 'systemctl list-units --all --type=mount,swap,automount --no-legend --plain | cut -d" " -f1 | tr "\n" " "; echo'
say "memory"; g 'free -m; df -h /'
