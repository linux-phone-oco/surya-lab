#!/bin/sh
# pack-kernel.sh KERNEL OUT - surya's kernel as a Debian package: its image, both device trees and its modules, from a kept
# build (KERNEL: Image.gz, *.dtb, modules.tgz, SHA256SUMS) into the new folder OUT, by lab-tools' `lpoco-layer pack`. No compile.
# The layer's other package (xiaomi-surya-config) is not taken: its files are rootfs/'s, and it asks for packages by names
# Debian does not have.
set -eu
usage='usage: pack-kernel.sh KERNEL OUT (OUT: a folder that is not there yet)'
here=$(cd "$(dirname "$0")/.." && pwd); kernel=$(cd "${1:?$usage}" && pwd); out=${2:?$usage}
(cd "$kernel" && sha256sum -c --quiet SHA256SUMS)
mkdir "$out"; out=$(cd "$out" && pwd); work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
mkdir -p "$work/build/dtbs/qcom" "$work/layer"
zcat "$kernel/Image.gz" >"$work/build/Image"
cp "$kernel"/*.dtb "$work/build/dtbs/qcom/"
tar -xzf "$kernel/modules.tgz" -C "$work"
release=$(ls "$work/lib/modules")
mv "$work/lib/modules/$release" "$work/build/modules"   # the release's own content, not a folder named by it: else no module is found
echo "$release" >"$work/build/kernel.release"
lpoco-layer pack --format deb --manifest "$here/device.toml" --kernel-build "$work/build" --out "$work/layer" --pkg-version 7.1.0+fd78d17954a8.1 >/dev/null
cp "$work"/layer/linux-xiaomi-surya_*.deb "$out/"
cd "$out" && sha256sum ./*.deb
