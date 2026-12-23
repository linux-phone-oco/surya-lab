#!/bin/sh
# usage: build.sh LAB-WORKTREE : the rehearsal's image, root set and lab copy, in this folder. The image is the second
# small image with its init made by lab-tools' hand-over (not released; built into $AGENT_BUILD/root-start/lt), and
# changed for a machine with no USB controller and no watchdog; the set is the packed one, its composition given the
# health part's line, since the program gives a trial root to no phone.
set -eu
W=$1; R=$PWD; D=$HOME/.local/share/devlab/xiaomi-surya
K=$D/kernel/running-fd78d17954a8-1; S=$D/small-image; P=$D/root/3a360b511ba6
rm -rf img set lab o; mkdir -p img/root set o
(cd o && gzip -dc "$S/ramdisk-surya-root.gz" | cpio -id --quiet 2>/dev/null) || true
for f in bin/busybox bin/lpoco-lease-petter bin/restart2 etc/udhcpd.conf etc/image-name modules.list; do cp "o/$f" img/root/; done
cp o/lib/modules/*.ko.zst img/root/
"$R/../lt/debug/lpoco-bringup" initramfs init --device "$R/../device-handover.toml" --net 44 --out img/init >/dev/null
# the stand-in petter says the words a guarded one says and does nothing else
sed -e 's/\$n -lt 60/$n -lt 1/' \
    -e 's|/bin/lpoco-lease-petter --window|/bin/petter-stand-in --window|' \
    -e 's|^ifconfig lo up$|ip link set eth0 name usb0\nprintf "#!/bin/sh\\necho lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt stand-in > /dev/kmsg\\nexec sleep 100000\\n" > /bin/petter-stand-in\nchmod 755 /bin/petter-stand-in\n&|' img/init > img/root/init
# the stand-in must be there before the modules are loaded: written first, not where the line above puts it
sed -i -e '/^printf "#!\/bin\/sh\\necho lpoco-lease-petter/,+1d' img/root/init
sed -i -e 's|^export PATH=.*$|&\nprintf "#!/bin/sh\\necho lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt stand-in > /dev/kmsg\\nexec sleep 100000\\n" > /bin/petter-stand-in\nchmod 755 /bin/petter-stand-in|' img/root/init
{
  for d in bin sbin etc dev proc sys tmp run usr usr/bin usr/sbin var var/lib var/lib/misc lib lib/modules; do echo "dir /$d 755 0 0"; done
  echo "nod /dev/console 600 0 0 c 5 1"; echo "nod /dev/null 666 0 0 c 1 3"
  echo "file /bin/busybox busybox 755 0 0"; echo "slink /bin/sh busybox 777 0 0"; echo "file /init init 755 0 0"
  for f in udhcpd.conf image-name; do echo "file /etc/$f $f 644 0 0"; done
  echo "file /modules.list modules.list 644 0 0"
  echo "file /bin/lpoco-lease-petter lpoco-lease-petter 755 0 0"; echo "file /bin/restart2 restart2 755 0 0"
  for m in img/root/*.ko.zst; do echo "file /lib/modules/${m##*/} ${m##*/} 644 0 0"; done
} > img/root/spec
lpoco bringup initramfs build --spec "$R/img/root/spec" --net 44 --out "$R/img/ramdisk-surya-root.gz"
(cd "$W" && lpoco bringup image pack --kernel "$K/Image.gz" --dtb "$K/sm7150-xiaomi-surya-huaxing.dtb" --ramdisk "$R/img/ramdisk-surya-root.gz" --out "$R/img/boot-surya-root.img")
# the set: the packed one, the health part's line in its composition
mkdir tree && tar -xzf "$P/root.tar.gz" -C tree 2>/dev/null || true
echo "part lab/health unproven" >> tree/usr/share/osfact/composition
# a stand-in health check: the real one is not in this root
cat > tree/usr/bin/lpoco-health <<'STAND'
#!/bin/sh
if [ "${1:-}" = latest ]; then echo '{"component":"kernel","test":"linux-runs","outcome":"pass","detail":"stand-in"}'; else echo "lpoco-health stand-in: healthy"; fi
STAND
chmod 755 tree/usr/bin/lpoco-health
tar -C tree --owner=0 --group=0 --numeric-owner -czf set/root.tar.gz .
rm -rf tree
sum() { sha256sum "$1" | cut -d' ' -f1; }
cp img/boot-surya-root.img set/boot.img; cp "$P/rootfs.img" set/rootfs.img
jq --arg b "$(sum set/boot.img)" --arg r "$(sum set/root.tar.gz)" --argjson bs "$(stat -c %s set/boot.img)" --argjson rs "$(stat -c %s set/root.tar.gz)" \
  '.files |= map(if .name=="boot" then .sha256=$b|.size=$bs elif .name=="root" then .sha256=$r|.size=$rs else . end)' "$P/image-set.json" > set/image-set.json
# the lab: a copy of the worktree's files, its device.toml naming the rehearsal's image and set
mkdir lab && (cd "$W" && git ls-files -z | xargs -0 cp --parents -t "$R/lab")
mkdir -p lab/build && ln -s "$D/tools" lab/build/tools
sed -i -e "/^\[procedures.surya-start-root-from-memory\]/,/^log_port/ {
  s|^image = .*|image = \"$R/img/boot-surya-root.img\"|
  s|^image_sha256 = .*|image_sha256 = \"$(sum img/boot-surya-root.img)\"|
  s|^set = .*|set = \"$R/set\"|
  s|^root_sha256 = .*|root_sha256 = \"$(sum set/root.tar.gz)\"|
}" lab/device.toml
