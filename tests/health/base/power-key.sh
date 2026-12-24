# What a press of the power key does (parts/power-key.toml), asked of logind itself: its manager's HandlePowerKey and
# HandlePowerKeyLongPress, as busctl writes a string (`s "ignore"`). Nothing is changed and no key is pressed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
asked() {
	busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager "$1" 2>/dev/null
}
short=$(asked HandlePowerKey)
long=$(asked HandlePowerKeyLongPress)
check power-key input "$([ "$short" = 's "ignore"' ] && [ "$long" = 's "poweroff"' ] && echo true)" \
	"logind says of the power key: short ${short:-not said}, long ${long:-not said} (short ignore, long poweroff)"
