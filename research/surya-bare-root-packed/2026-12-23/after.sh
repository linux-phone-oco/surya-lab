say() { printf '\n## %s\n' "$*"; }
say "keys and id"; g 'cat /etc/machine-id; ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub; stat -c "%y %n" /etc/ssh/ssh_host_ed25519_key; systemctl show sshd-keygen -p ConditionResult -p ActiveState'
