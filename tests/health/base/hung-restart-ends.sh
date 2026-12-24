# A restart that hangs ends by itself (parts/hung-restart-ends.toml): the time systemd will give the watchdog for a
# restart, asked of systemd itself - its manager's RebootWatchdogUSec, written as a time span (systemd 257.13,
# src/core/dbus-manager.c and src/shared/bus-print-properties.c). Its default, 10min, is more than surya's watchdog
# holds. Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
t=$(systemctl show -p RebootWatchdogUSec --value 2>/dev/null)
check hung-restart-ends kernel "$([ "$t" = 30s ] && echo true)" "systemd gives the watchdog of a restart: ${t:-not said} (30s: a hung restart is reset)"
