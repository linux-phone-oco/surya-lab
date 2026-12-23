# AFTER the start, by hand, none of it in the root: lpoco-health's .deb (built here from its release tag) and the files of
# parts/lab/health.toml (from the lab's tests/health and device.toml), then one run of the suite.
say "health, put in by hand"
scp -q $O "$V"/deb/lpoco-health_*_arm64.deb root@172.16.44.1:/root/ && g 'dpkg -i /root/lpoco-health_*_arm64.deb 2>&1 | tail -n 3'
# shellcheck disable=SC2086
(cd "$HEALTH_ROOT" && tar -cf - --owner=0 --group=0 etc usr) | ssh $O root@172.16.44.1 'tar -C / -xf - --no-overwrite-dir'
g 'systemctl is-enabled lpoco-health.timer; systemctl enable lpoco-health.timer 2>&1; timeout 600 systemctl start lpoco-health; systemctl show lpoco-health -p Result; ls -la /var/lib/lpoco-health; cd /var/lib/lpoco-health; f=$(ls *.jsonl | tail -n 1); wc -l $f; grep -o "\"\(result\|outcome\|status\)\": *\"[a-z_ -]*\"" $f | sort | uniq -c; head -c 300 $f; echo; grep "\"fail" $f | cut -c1-170'
