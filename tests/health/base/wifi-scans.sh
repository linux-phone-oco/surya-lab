# shell-logic: phone-side
# Wi-Fi receives: a passive scan (nothing is transmitted, so no regulatory domain has to be chosen) counts the networks
# whose beacons are heard. A count and nothing else: no name, no address, nothing is joined. The interface is brought up
# for it and left up; it gets no address. iw prints one line `BSS <address>(on <interface>)` a network (iw scan.c).
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
R="${LPOCO_HEALTH_ROOT:-}"
absent wifi && { say wifi-scans wifi skip "the manifest says this phone has no Wi-Fi"; exit 0; }
w=$(ls "$R/sys/class/net" 2>/dev/null | grep -E '^wl' | head -n1)
[ -n "$w" ] || { say wifi-scans wifi fail "no wireless interface"; exit 0; }
ip link set dev "$w" up 2>/dev/null || { say wifi-scans wifi fail "$w does not come up"; exit 0; }
if out=$(timeout 40 iw dev "$w" scan passive 2>/dev/null); then
	n=$(printf '%s\n' "$out" | grep -c '^BSS ')
	check wifi-scans wifi "$([ "$n" -gt 0 ] && echo true)" "$n networks heard by a passive scan"
else
	say wifi-scans wifi fail "$w: the scan did not run"
fi
