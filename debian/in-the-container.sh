#!/bin/sh
# in-the-container.sh OWNER - run by build-packages.sh in Debian trixie: /src's sources into the packages in /out.
set -eu
owner=${1:?usage: in-the-container.sh UID:GID}
export SOURCE_DATE_EPOCH=1779053956   # 2026-05-17, the firmware commit's day: one date in every package
# Debian as it was on 2026-12-18, the day osfact's kept files are from: the compiler is the same whenever this runs
printf "Types: deb\nURIs: http://snapshot.debian.org/archive/debian/20261218T000000Z\nSuites: trixie\nComponents: main\nCheck-Valid-Until: no\nSigned-By: /usr/share/keyrings/debian-archive-keyring.gpg\n" >/etc/apt/sources.list.d/debian.sources
apt-get update -qq
DEBIAN_FRONTEND=noninteractive apt-get install -qq --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross >/dev/null

p=/tmp/firmware-xiaomi-surya
install -Dm644 /debian/firmware-xiaomi-surya/control $p/DEBIAN/control
cp -r --no-preserve=ownership /src/fw/usr $p/
# Debian's firmware-atheros has a board file at the plain path, without surya's; the kernel looks in updates/ first
install -Dm644 /src/ath10k/board-2.bin $p/usr/lib/firmware/updates/ath10k/WCN3990/hw1.0/board-2.bin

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

chmod -R u=rwX,go=rX /tmp/firmware-xiaomi-surya /tmp/hexagonrpcd-sns
dpkg-deb --root-owner-group -b /tmp/firmware-xiaomi-surya /out >/dev/null
dpkg-deb --root-owner-group -b /tmp/hexagonrpcd-sns /out >/dev/null
chown "$owner" /out/*.deb
