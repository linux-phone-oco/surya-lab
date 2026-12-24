#!/bin/sh
# run.sh ROOT.tar.gz OUT: what the root's journald forwards to the kernel log of a service's words, in a virtual machine
# with surya's proven/1 kernel and a packed root booted as its initramfs (it has the part lab/words-to-the-kernel-log).
# Three units print invented words: one plain, one with LogNamespace=radio (ModemManager's drop-in of the part
# modem-manager), one with LogFilterPatterns=~modem_pr (tqftpserv's of the part wifi). The kernel log is then asked.
set -eu
root=$1; O=$2; D=$HOME/.local/share/devlab/xiaomi-surya
QEMU=/nix/store/xpzp1g6k9328b96c8gwv16kkh5vpysh9-qemu-11.1.2/bin/qemu-system-aarch64
[ ! -e "$O" ] || { echo "$O is there already" >&2; exit 2; }
u=$O/over/etc/systemd/system; mkdir -p "$u/multi-user.target.wants"
say_unit() { # NAME DIRECTIVE TEXT...
	name=$1; directive=$2; shift 2
	{ printf '[Service]\nType=oneshot\n%s\n' "$directive"; for t in "$@"; do printf 'ExecStart=/bin/echo %s\n' "$t"; done; } > "$u/$name.service"
	ln -s "../$name.service" "$u/multi-user.target.wants/$name.service"
}
say_unit t-plain "" WORD-plain
say_unit t-namespace "LogNamespace=radio" WORD-in-namespace
say_unit t-filter "LogFilterPatterns=~modem_pr" "WORD-opened /lib/firmware/x/modem_pr/y" "WORD-unable-to-open /lib/firmware/x/wlanmdsp.mbn"
cat > "$u/t-ask.service" <<'UNIT'
[Unit]
After=multi-user.target t-plain.service t-namespace.service t-filter.service
[Service]
Type=oneshot
ExecStart=/bin/sh /t-ask.sh
StandardOutput=tty
TTYPath=/dev/console
UNIT
ln -s ../t-ask.service "$u/multi-user.target.wants/t-ask.service"
cat > "$O/over/t-ask.sh" <<'ASK'
sleep 5
echo "PROOF kernel log: $(dmesg | grep -o 'WORD-[a-z-]*' | sort -u | tr '\n' ' ')"
echo "PROOF namespace journal: $(journalctl --namespace=radio -o cat | grep -o 'WORD-[a-z-]*' | sort -u | tr '\n' ' ')"
echo "PROOF the unit's own lines in the main journal: $(journalctl -o cat -b | grep -c 't-namespace.service')"
echo "PROOF done"
systemctl poweroff --no-block
ASK
cd "$O"
bsdtar -cf - --format=newc "@$root" > root.cpio
(cd over && find . | bsdcpio -o -H newc -R 0:0 --quiet) > over.cpio
cat root.cpio over.cpio | gzip -1 > initrd.gz
timeout -k 10s 15m nice -n 40 ionice -c 3 "$QEMU" -M virt -accel tcg,thread=multi -cpu cortex-a76 -smp 4 -m 3072 \
	-display none -no-reboot -nic none -kernel "$D/kernel/proven-fd78d17954a8-1/Image.gz" -initrd initrd.gz \
	-append "console=ttyAMA0 rdinit=/sbin/init panic=5" -serial file:console || echo "qemu ended $?"
grep -a -o "PROOF .*" console | tr -d '\r'
