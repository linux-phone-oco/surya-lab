# The health check on surya's root as the start program will run it: over ssh, the one command `lpoco-health`, once the
# root has come up. Nothing is enabled and no file is put in by hand. Sourced by run.sh.
say() { printf '\n## %s\n' "$*"; }
say "state"; timeout 400 ssh $O root@172.16.44.1 'systemctl is-system-running --wait'; echo "settled after $(at) s"
say "failed units"; g 'systemctl --failed --no-legend --plain'
say "as packed"; g 'dpkg-query -W lpoco-health; ls -R /usr/lib/lpoco-health/device; cat /etc/lpoco-health/health.env; systemctl is-enabled lpoco-health.service lpoco-health.timer lpoco-awake.service; ls /var/lib/lpoco-health 2>&1'
g 'cat /proc/mounts' >"$R/mounts.cap"; g 'cat /proc/swaps' >"$R/swaps.cap"
say "the check"; g 'timeout 600 lpoco-health; echo "exit $?"'
g 'cat /var/lib/lpoco-health/latest.jsonl' >"$R/report.jsonl"
say "the check can fail: a file system from /dev mounted, then the check again"
g 'truncate -s 1M /run/i && mkfs.ext2 -q /run/i && mount -o loop /run/i /mnt'
g 'cat /proc/mounts' >"$R/mounts-loop.cap"
g 'timeout 600 lpoco-health >/dev/null; grep storage-untouched /var/lib/lpoco-health/latest.jsonl'
g 'umount /mnt'
