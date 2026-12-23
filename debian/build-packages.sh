#!/bin/sh
# build-packages.sh OUT - surya's two Debian packages, built on the lab machine into the new folder OUT. The firmware one is
# NEVER published: no licence lets anyone pass its files on. Sources at pinned commits; Debian trixie by digest; the same
# inputs give the same bytes (debian/check.sh builds twice and compares).
set -eu
out=${1:?usage: build-packages.sh OUT (a folder that is not there yet)}
here=$(cd "$(dirname "$0")" && pwd)
image=debian@sha256:9c6e381421d0f48d1b8133e573f33c185ee16cbf505eda9c4a8a4791b25ea8a6
mkdir "$out"; out=$(cd "$out" && pwd); src=$(mktemp -d); trap 'rm -rf "$src"' EXIT

git init -q "$src/fw"
git -C "$src/fw" fetch -q --depth 1 https://github.com/sm7150-mainline/firmware-xiaomi-surya.git 971dfbf9dafb27a235eea04794cfcb501fa80655
git -C "$src/fw" checkout -q FETCH_HEAD
git init -q "$src/ath10k"
git -C "$src/ath10k" fetch -q --depth 1 https://github.com/sm7150-mainline/firmware-qcom-sm7150-ath10k.git 792c716c85c06861c4d17bce5ec21fba7f0f7de6
git -C "$src/ath10k" checkout -q FETCH_HEAD
git init -q "$src/hexagonrpc"
git -C "$src/hexagonrpc" fetch -q --depth 1 https://github.com/linux-msm/hexagonrpc.git 40e50412812adce9dddc2be9a4510ebce05eef89
git -C "$src/hexagonrpc" checkout -q FETCH_HEAD
git -C "$src/hexagonrpc" apply "$here/hexagonrpcd-sns/hexagonrpcd-sns-reg-version.patch"

docker run --rm -v "$here:/debian:ro" -v "$src:/src:ro" -v "$out:/out" "$image" sh /debian/in-the-container.sh "$(id -u):$(id -g)"
cd "$out" && sha256sum ./*.deb
