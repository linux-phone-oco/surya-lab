# Read-only checks of the first steps of daily-usable-phone: the kernel runs, the console is active, the USB
# gadget is enumerated by the host, the PMIC is bound, no storage is touched. Nothing is changed.
# Each pass proves "present and answering" only, not that the part works end to end.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
k=$(uname -r); up=$(cut -d. -f1 /proc/uptime)
check linux-runs kernel "$([ -n "$k" ] && [ "${up:-0}" -gt 0 ] && echo true)" "kernel $k, up ${up:-?} s (this check runs in it)"
con=$(cat /sys/class/tty/console/active 2>/dev/null)
check shell-on-console console "$(case " $con " in *" ttyMSM0 "*) [ -c /dev/ttyMSM0 ] && echo true ;; esac)" "kernel console '${con:-none}', /dev/ttyMSM0 present (a login getty is its own step)"
udc=$(ls /sys/class/udc 2>/dev/null | head -1); st=$(cat /sys/class/udc/$udc/state 2>/dev/null)
check gadget-enumerates usb "$(case "$st" in configured|suspended) echo true ;; esac)" "UDC ${udc:-none} state ${st:-unread} (configured or suspended: the host enumerated the gadget; not_attached means no cable)"
n=$(ls /sys/bus/spmi/devices 2>/dev/null | wc -l)
b=$(for x in /sys/bus/spmi/devices/*; do [ -e "$x/driver" ] && echo y; done | wc -l)
u=$(for x in /sys/bus/spmi/devices/*; do [ -e "$x/driver" ] || echo "${x##*/}"; done | tr '\n' ' ')
check pmic-bound power "$([ "$n" -gt 0 ] && [ "$b" -gt 0 ] && echo true)" "$n SPMI devices, $b with a driver bound; unbound: ${u:-none}"
# the root lives in memory (part no-storage): nothing mounted from a device of /dev, no swap, and every block device
# read-only with no sector written or discarded since the kernel began (/sys/block/*/stat, fields 7 and 14), which a
# write through the block layer and a mount since unmounted leave behind. SCSI passthrough is not counted: nothing in
# the root speaks it. What cannot be read fails, as does a root that shows no block device: nothing is shown by it. The
# check leaves with that part, when the root moves to the storage.
R="${LPOCO_HEALTH_ROOT:-}"
if [ -r "$R/proc/mounts" ] && [ -r "$R/proc/swaps" ] && [ -d "$R/sys/class/block" ] &&
	m=$(awk '$1 ~ /^\/dev\//{printf "%s on %s ", $1, $2}' "$R/proc/mounts") &&
	s=$(awk 'NR>1{printf "%s ", $1}' "$R/proc/swaps"); then
	t=""; n=0
	for b in "$R"/sys/class/block/*; do
		d=${b##*/}; case $d in ram* | loop* | zram* | '*') continue ;; esac
		n=$((n + 1)); w=""; x=""
		# a partition is named by its label: the sdX letters are not the same from one start to the next
		l=$(sed -n 's/^PARTNAME=//p' "$b/uevent" 2>/dev/null); d=${l:-$d}
		read -r _ _ _ _ _ _ w _ _ _ _ _ _ x _ 2>/dev/null < "$b/stat"
		case "$w.$x" in
		0.0) ;;
		.* | *.) t="$t $d: counters unread;" ;;
		*) t="$t $d: $w sectors written, $x discarded;" ;;
		esac
		[ "$(cat "$b/ro" 2>/dev/null)" = 1 ] || t="$t $d: not read-only;"
		# a disk told not to count shows no write; a partition has no queue of its own
		[ ! -e "$b/queue/iostats" ] || [ "$(cat "$b/queue/iostats")" = 1 ] || t="$t $d: not counted;"
	done
	[ "$n" -gt 0 ] || t=" none to read"
	check storage-untouched storage "$([ -z "$m$s$t" ] && echo true)" "mounted from /dev: ${m:-none}; swap: ${s:-none}; $n block devices:${t:- none written, all read-only}"
else
	say storage-untouched storage fail "/proc/mounts, /proc/swaps or /sys/class/block cannot be read"
fi
