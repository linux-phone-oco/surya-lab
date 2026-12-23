# The first start: each line of surya-lab debian/first-start.md, asked of the machine.
say() { printf '\n## %s\n' "$*"; }
say "system state"; timeout 400 ssh $O root@172.16.44.1 'systemctl is-system-running --wait'; echo "settled after $(at) s"; g 'systemd-analyze time; cat /proc/cmdline; uname -r'
say "failed units"; g 'systemctl --failed --no-legend --plain; for u in $(systemctl --failed --no-legend --plain | cut -d" " -f1); do echo "-- $u"; journalctl -b -u $u --no-pager -o cat | tail -n 6; done'
say "host keys"; g 'ls -la --time-style=full-iso /etc/ssh/ssh_host_*_key; ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub; date --iso-8601=seconds; systemctl list-units --all --no-legend --plain "*keygen*" "ssh*"; journalctl -b --no-pager -o short-monotonic | grep -i -E "ssh|keygen" | head -8'
say "machine id"; g 'cat /etc/machine-id'
say "password login"; ssh -F none -o UserKnownHostsFile="$R/known" -o PubkeyAuthentication=no -o PreferredAuthentications=password,keyboard-interactive -o BatchMode=yes root@172.16.44.1 true 2>&1 | tail -n 1; g 'cut -d: -f1,2 /etc/shadow | grep -v ":[*!]" || echo "no account has a password"; sshd -T | grep -i -E "^(permitrootlogin|passwordauthentication)"'
say "units"; g 'for u in dnsmasq systemd-networkd systemd-networkd-wait-online NetworkManager ModemManager qbootctl surya-call-uplink surya-audio-heal; do printf "%s: " $u; systemctl show $u -p LoadState -p ActiveState -p SubState -p UnitFileState --value | tr "\n" " "; echo; done'
say "enabled"; g 'systemctl list-unit-files --state=enabled --no-legend --plain | cut -d" " -f1 | tr "\n" " "; echo'
say "the cable"; g 'networkctl --no-pager --no-legend; networkctl --no-pager status usb0 | head -20; systemctl is-active network-online.target; cat /run/dnsmasq.leases; ls /var/lib/misc/; journalctl -b --no-pager -o short-monotonic | grep -E "usb0|networkd|dnsmasq|network-online" | head -24'
say "way back"; g 'sysctl kernel.panic kernel.panic_on_rcu_stall'
say "boot partition"; g 'grep -c mobile.model= /proc/cmdline; ls -la /etc/kernel/postinst.d/; dpkg --audit; dpkg-query -W qcom-phone-utils mkbootimg qrtr-tools network-manager 2>&1 | tail -n 4; dpkg-query -W | wc -l; cat /usr/share/osfact/composition'
say "sources"; g 'cat /etc/apt/sources.list /etc/resolv.conf 2>&1'
say "slowest"; g 'systemd-analyze blame --no-pager | head -8; journalctl -b -p warning --no-pager -o cat | sort | uniq -c | sort -rn | head -20'
