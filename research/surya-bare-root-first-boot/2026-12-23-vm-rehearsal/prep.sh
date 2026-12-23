#!/bin/sh
# usage: prep.sh LAB-WORKTREE : a copy of the lab for the virtual machine and the overlay over the second image's own
# ramdisk. Nothing that goes to the phone is changed: the boot image, its ramdisk, root.tar.gz, the set and the petter are
# the declared files. The lab copy differs from the lab in two things only, both the machine's: the plan waits 240 s for
# the image's shell (no USB controller: the init waits 60 s for one), and `~` is written out (the run has its own HOME).
set -eu
W=$1; R=$(dirname "$(realpath "$0")"); D=$HOME/.local/share/devlab/xiaomi-surya
rm -rf "$R/lab" "$R/overlay"; mkdir -p "$R/lab/build" "$R/overlay" "$R/home"
# the old system is a stand-in: the file the run asks for before anything is sent holds no password
mkdir -p "$R/home/.config/devlab/xiaomi-surya"; echo rehearsal > "$R/home/.config/devlab/xiaomi-surya/password"
(cd "$W" && git ls-files -z | xargs -0 cp --parents -t "$R/lab")
ln -s "$D/tools" "$R/lab/build/tools"; ln -s "$D/way-back" "$R/lab/build/images"
sed -i -e "s|\"~/|\"$HOME/|g" -e '/^\[install.connection\]$/,/^wait = / s/^wait = 60$/wait = 240/' "$R/lab/device.toml"
# the machine is emulated on a busy host: its sshd and systemd get longer than the phone's. The waits stay inside the
# hard limit's sum (900 s): connection 240, push 180, sshd 200 (90), check 280 (180)
sed -i -e '/^\[install.root_connection\]$/,/^wait = / s/^wait = 90$/wait = 200/' -e 's/^check_wait = 180$/check_wait = 280/' "$R/lab/device.toml"
set=$(sed -n 's/^set = "\(.*\)"$/\1/p' "$R/lab/device.toml")
rm -rf "$R/set"; mkdir -p "$R/set"; cp "$set"/boot.img "$set"/root.tar.gz "$set"/rootfs.img "$set"/image-set.json "$set"/packages "$set"/distribution.toml "$R/set/"
sed -i "s|^set = .*|set = \"$R/set\"|" "$R/lab/device.toml"
cp "$D/small-image/ramdisk-surya-root.gz" "$R/overlay/ramdisk.real.gz"
(cd "$R/overlay" && gzip -dc ramdisk.real.gz | cpio -i --quiet --to-stdout bin/lpoco-lease-petter > petter.real)
cmp "$R/overlay/petter.real" "$D/tools/lpoco-lease-petter-aarch64-unknown-linux-gnu"
cp "$W/research/surya-bare-root-first-boot/2026-12-23-vm-rehearsal/petter-wrapper" "$R/overlay/"
printf '%s\n' 'file /bin/lpoco-lease-petter petter-wrapper 755 0 0' 'file /bin/petter.real petter.real 755 0 0' > "$R/overlay/spec"
(cd "$R/overlay" && lpoco bringup initramfs build --spec spec --net 44 --out overlay.gz >/dev/null)
cat "$R/overlay/ramdisk.real.gz" "$R/overlay/overlay.gz" > "$R/ramdisk.vm.gz"
