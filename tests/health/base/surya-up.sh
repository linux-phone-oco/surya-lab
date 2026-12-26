# shell-logic: phone-side
# surya says it is up (part up, parts/up.toml): its timer runs, and the lease the petter reads lies ahead of the
# uptime. In a lab image the lab machine writes the same file, so there the timer is what this adds. Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
R="${LPOCO_HEALTH_ROOT:-}"
now=$(cut -d. -f1 "$R/proc/uptime" 2>/dev/null)
lease=$(cat "$R/run/surya/lease" 2>/dev/null)
timer=$(systemctl is-active surya-up.timer 2>/dev/null)
check surya-says-up power "$([ "$timer" = active ] && [ "${lease:-0}" -gt "${now:-0}" ] 2>/dev/null && echo true)" \
	"surya-up.timer ${timer:-not said}; the lease says ${lease:-nothing}, the uptime is ${now:-not said} s"
