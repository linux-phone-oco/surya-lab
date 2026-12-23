# A second start of the same archive (run.sh sources it): its keys and id beside the first's, and the units it names.
say() { printf '\n## %s\n' "$*"; }
say "state"; timeout 400 ssh $O root@172.16.44.1 'systemctl is-system-running --wait'
say "keys and id"; g 'cat /etc/machine-id; ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub'
say "home.mount"; g 'systemctl show home.mount -p LoadState -p ActiveState -p FragmentPath'
