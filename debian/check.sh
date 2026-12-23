#!/bin/sh
# check.sh PACKAGES WORK - do surya's packages (build-packages.sh's OUT) and the files of rootfs/ fit Debian trixie on arm64?
# Installs them, with the three packages from testing, in a fresh arm64 root in the new folder WORK, and checks each unit and
# file there (in-the-root.sh). No phone. The arm64 emulator is registered in a user namespace only: the host is not changed.
set -eu
usage='usage: check.sh PACKAGES WORK (WORK: a folder that is not there yet)'
here=$(cd "$(dirname "$0")" && pwd); packages=$(cd "${1:?$usage}" && pwd); work=${2:?$usage}
arm64=debian@sha256:419b787bd9e8f8f0228a16dfcac9bf92cdeb73516777577dd78d8d2525af146c   # debian:trixie, linux/arm64, 2026-12-23
amd64=debian@sha256:9c6e381421d0f48d1b8133e573f33c185ee16cbf505eda9c4a8a4791b25ea8a6   # debian:trixie, linux/amd64
mkdir "$work"; cd "$work"
docker pull -q --platform linux/arm64 "$arm64" >/dev/null
c=$(docker create --platform linux/arm64 "$arm64" true); docker export "$c" -o root.tar; docker rm "$c" >/dev/null
docker run --rm -v "$PWD:/out" "$amd64" sh -c "cd /tmp && apt-get update -qq && apt-get download -qq qemu-user && dpkg-deb -x qemu-user_*.deb q && install -o $(id -u) -g $(id -g) q/usr/bin/qemu-aarch64 /out/" 2>/dev/null
unshare --user --map-auto --map-root-user --mount --pid --fork sh "$here/enter-arm64.sh" "$here" "$packages"
