#!/bin/sh
# in-the-root.sh now - inside the arm64 trixie root check.sh made: installs surya's packages, lays its files, checks them.
set -eu
[ "${1:-}" = now ] || { echo "usage: in-the-root.sh now (it changes the root it runs in: only check.sh runs it)" >&2; exit 2; }
[ "$(dpkg --print-architecture)" = arm64 ]
export DEBIAN_FRONTEND=noninteractive
printf '#!/bin/sh\nexit 101\n' >/usr/sbin/policy-rc.d; chmod 755 /usr/sbin/policy-rc.d   # nothing is started here
echo 'APT::Sandbox::User "root";' >/etc/apt/apt.conf.d/99-check
cat >/etc/apt/sources.list.d/debian.sources <<'S'
Types: deb
URIs: http://snapshot.debian.org/archive/debian/20261218T000000Z
Suites: trixie forky
Components: main non-free-firmware
Check-Valid-Until: no
Signed-By: /usr/share/keyrings/debian-archive-keyring.gpg
S
# trixie, and four packages by name from testing (forky; by its name, since testing moves on to the next release): trixie's are too old for this phone, or not the version it was measured with (rmtfs)
cat >/etc/apt/preferences.d/surya <<'S'
Package: *
Pin: release n=trixie*
Pin-Priority: 700

Package: *
Pin: release n=forky
Pin-Priority: 100

Package: tqftpserv iio-sensor-proxy libssc2 rmtfs
Pin: release n=forky
Pin-Priority: 900
S
apt-get update -qq
apt-get install -y -qq --no-install-recommends systemd systemd-sysv dbus udev kmod /check/packages/*.deb firmware-qcom-soc \
	firmware-atheros alsa-ucm-conf alsa-utils qcom-phone-utils network-manager modemmanager rmtfs tqftpserv \
	iio-sensor-proxy wireless-regdb openssh-server >/tmp/apt.log 2>&1 || { tail -40 /tmp/apt.log; exit 1; }
echo "== installed"
dpkg-query -W -f '${Package} ${Version} ${db:Status-Status}\n' firmware-xiaomi-surya hexagonrpcd-sns tqftpserv iio-sensor-proxy \
	libssc2 modemmanager rmtfs qcom-phone-utils alsa-ucm-conf firmware-atheros firmware-qcom-soc network-manager systemd
test -z "$(dpkg --audit)"
test -s /etc/ssh/ssh_host_ed25519_key.pub   # Debian makes host keys at install: a packed root must drop them (first-start.md)
echo "== what testing brought"
# shellcheck disable=SC2046  # package names, one word each
apt-cache policy $(dpkg-query -W -f '${Package} ') 2>/dev/null | awk '/^[^ ]/{p=$1} /\*\*\*/{v=$2; getline; if ($0 ~ /forky/) print p, v}' | tee /tmp/from-forky
test "$(cut -d: -f1 /tmp/from-forky | sort | tr "\n" " ")" = "iio-sensor-proxy libssc2 rmtfs tqftpserv "   # those four and nothing else
test "$(dpkg-query -W -f "\${Version}" rmtfs)" = 1.3-1
echo "== our files"
for part in kernel sound calls modem sensors way-back; do
	for top in usr etc; do [ ! -d "/check/rootfs/$part/$top" ] || cp -r --no-preserve=ownership "/check/rootfs/$part/$top" /; done
done
chmod 644 /etc/kernel/postinst.d/zz-qcom-bootimg
chmod 755 /usr/libexec/surya-audio-heal /usr/libexec/surya-call-uplink /usr/lib/systemd/system-sleep/surya-sensors-resume
chmod 600 /usr/lib/NetworkManager/system-connections/mobile.nmconnection
systemctl --root=/ enable -q surya-audio-heal surya-call-uplink hexagonrpcd-adsp-sensorspd
systemd-analyze verify --man=no surya-audio-heal.service surya-call-uplink.service hexagonrpcd-adsp-sensorspd.service q6voiced.service \
	qcom-modem-setup.service rmtfs.service tqftpserv.service iio-sensor-proxy.service ModemManager.service NetworkManager.service
grep -qx "ExecStart=/usr/libexec/q6voiced hw:0,6" /usr/lib/systemd/system/q6voiced.service.d/surya.conf; test -x /usr/libexec/q6voiced
udevadm verify /usr/lib/udev/rules.d/90-surya-sensors.rules /usr/lib/udev/rules.d/60-hexagonrpcd-sns.rules
systemd-tmpfiles --create surya-sensors.conf
s=/var/lib/hexagonrpcd-sensors
test "$(stat -c %U:%G $s/sensors/persist/registry/registry)" = fastrpc:fastrpc
diff -r $s/sensors/registry $s/sensors/persist/registry/registry
test -z "$(find $s ! -user fastrpc)"
echo "written by the DSP" >$s/sensors/persist/registry/registry/kept; systemd-tmpfiles --create surya-sensors.conf
test -e $s/sensors/persist/registry/registry/kept   # a second start leaves the DSP's writing alone
modprobe --showconfig 2>/dev/null | grep '^softdep qcom_q6v5_pas pre: qcom_pd_mapper'
/usr/libexec/hexagonrpcd-sns -h 2>&1 | grep "invalid option"   # it runs: it reads its options and refuses this one
test -e /usr/lib/firmware/updates/ath10k/WCN3990/hw1.0/board-2.bin
grep -q "variant=xiaomi_surya" /usr/lib/firmware/updates/ath10k/WCN3990/hw1.0/board-2.bin
nmcli --offline connection modify connection.id mobile </usr/lib/NetworkManager/system-connections/mobile.nmconnection | grep "^type=gsm"
# Debian's hook that writes the boot partition is replaced by one that does nothing, run or not (by run-parts, as the kernel does)
test -z "$(grep -vE "^(#|exit 0$)" /etc/kernel/postinst.d/zz-qcom-bootimg)"
test -z "$(run-parts --test /etc/kernel/postinst.d | grep qcom)"
# NetworkManager reads that usb0 is not its own; that it keeps off a real usb0 is for the first virtual start
NetworkManager --print-config | grep "^unmanaged-devices=interface-name:usb0"
test ! -e /usr/bin/qrtr-ns   # our kernel has the name service built in; this one would only sleep
test ! -e /etc/systemd/system/multi-user.target.wants/rmtfs-dir.service   # it would serve copies in place of the partitions
# the kernel package, when it is among them: its modules are found, and the PD mapper comes before the signal processors
if dpkg-query -W linux-xiaomi-surya >/dev/null 2>&1; then
	r=$(ls /usr/lib/modules)
	for m in qcom_q6v5_pas ath10k_snoc qcom_wdt fastrpc usb_f_ecm snd_soc_wcd937x_sdw; do modinfo -k "$r" -F filename "$m"; done
	modprobe -S "$r" --show-depends qcom_q6v5_pas | grep -B9 "qcom_q6v5_pas\.ko" | grep "qcom_pd_mapper\.ko"
fi
echo "== enabled"; systemctl --root=/ list-unit-files --state=enabled --no-legend --no-pager | awk '{print $1}' | tr '\n' ' '; echo
echo "all checks passed"
