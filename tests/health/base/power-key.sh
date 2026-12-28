# shell-logic: phone-side
# What a press of the power key does (parts/power-key.toml), asked of logind itself: its manager's HandlePowerKey and
# HandlePowerKeyLongPress, as busctl writes a string (`s "ignore"`). Nothing is changed and no key is pressed. logind
# runs only where a bus is (its unit's own condition, systemd 257): without one nothing reads the key and nothing is
# measured. With one, anything but the two words fails: logind's default is to power off on a short press.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
R="${LPOCO_HEALTH_ROOT:-}"
if [ -e "$R/usr/bin/dbus-daemon" ] || [ -e "$R/usr/bin/dbus-broker" ]; then
	asked() {
		busctl get-property org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager "$1" 2>/dev/null
	}
	short=$(asked HandlePowerKey)
	long=$(asked HandlePowerKeyLongPress)
	check power-key input "$([ "$short" = 's "ignore"' ] && [ "$long" = 's "poweroff"' ] && echo true)" \
		"logind says of the power key: short ${short:-not said}, long ${long:-not said} (short ignore, long poweroff)"
else
	say power-key input skip "no bus in the root: logind does not run, nothing reads the key"
fi
