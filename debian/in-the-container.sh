#!/bin/sh
# in-the-container.sh OWNER - run by build-packages.sh in Debian trixie: /src's sources into the packages in /out.
set -eu
owner=${1:?usage: in-the-container.sh UID:GID}
export SOURCE_DATE_EPOCH=1779053956   # 2026-05-17, the firmware commit's day: one date in every package
# Debian as it was on 2026-12-18, the day osfact's kept files are from: the compiler is the same whenever this runs
printf "Types: deb\nURIs: http://snapshot.debian.org/archive/debian/20261218T000000Z\nSuites: trixie\nComponents: main\nCheck-Valid-Until: no\nSigned-By: /usr/share/keyrings/debian-archive-keyring.gpg\n" >/etc/apt/sources.list.d/debian.sources
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -qq --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross >/dev/null

fw=/tmp/fw
mkdir $fw
cp -r --no-preserve=ownership /src/fw/usr $fw/
# Debian's firmware-atheros has a board file at the plain path, without surya's; the kernel looks in updates/ first
install -Dm644 /src/ath10k/board-2.bin $fw/usr/lib/firmware/updates/ath10k/WCN3990/hw1.0/board-2.bin

# The firmware is split by what its presence starts: the kernel boots a processor where it finds its file, so a part
# brings only its own. Each file is moved into one package; one left over ends the build, so the four are the whole.
take() {
	p=/tmp/firmware-xiaomi-surya-$1
	install -Dm644 "/debian/firmware-xiaomi-surya-$1/control" "$p/DEBIAN/control"
	shift
	for f in "$@"; do mkdir -p "$p/${f%/*}" && mv "$fw/$f" "$p/$f"; done
}
s=usr/lib/firmware/qcom/sm7150/xiaomi/surya
take touch $s/novatek_ts_huaxing_fw.bin $s/novatek_ts_tianma_fw.bin
take adsp $s/adsp.mbn $s/adspr.jsn $s/adsps.jsn $s/adspua.jsn usr/share/qcom
take radio $s/modem.mbn $s/modemr.jsn $s/modemuw.jsn $s/modem_pr $s/wlanmdsp.mbn $s/ipa_fws.mbn usr/lib/firmware/updates
take other $s/a615_zap.mbn $s/cdsp.mbn $s/cdspr.jsn $s/venus.mbn
left=$(find $fw ! -type d)
[ -z "$left" ] || { echo "firmware in no package: $left" >&2; exit 1; }

p=/tmp/hexagonrpcd-sns
install -Dm644 /debian/hexagonrpcd-sns/control $p/DEBIAN/control
install -Dm644 /debian/hexagonrpcd-sns/hexagonrpcd-sns.sysusers $p/usr/lib/sysusers.d/hexagonrpcd-sns.conf
install -Dm644 /debian/hexagonrpcd-sns/hexagonrpcd-sns.rules $p/usr/lib/udev/rules.d/60-hexagonrpcd-sns.rules
install -Dm755 /debian/hexagonrpcd-sns/postinst $p/DEBIAN/postinst
install -Dm644 /src/hexagonrpc/COPYING $p/usr/share/doc/hexagonrpcd-sns/copyright
mkdir -p $p/usr/libexec
cd /src/hexagonrpc
aarch64-linux-gnu-gcc -static -O2 -D_GNU_SOURCE -Iinclude -Ihexagonrpcd -o $p/usr/libexec/hexagonrpcd-sns \
	hexagonrpcd/apps_mem.c hexagonrpcd/apps_std.c hexagonrpcd/interface/*.c hexagonrpcd/hexagonfs*.c \
	hexagonrpcd/iobuffer.c hexagonrpcd/listener.c hexagonrpcd/localctl.c hexagonrpcd/rpcd.c \
	hexagonrpcd/rpcd_builder.c libhexagonrpc/error.c libhexagonrpc/handle.c libhexagonrpc/hexagonrpc.c \
	libhexagonrpc/interface/remotectl.c libhexagonrpc/session.c
aarch64-linux-gnu-strip $p/usr/libexec/hexagonrpcd-sns

for p in /tmp/firmware-xiaomi-surya-* /tmp/hexagonrpcd-sns; do
	chmod -R u=rwX,go=rX "$p"
	dpkg-deb --root-owner-group -b "$p" /out >/dev/null
done
chown "$owner" /out/*.deb
