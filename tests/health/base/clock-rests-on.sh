# What this root's clock rests on: a time set by whoever had one (the mark in /run it leaves) or synchronised over a
# network (systemd-timesyncd's own state), else the floor alone - systemd's built-in date, which no report's stamp may
# be read as. Both are in /run: gone at the restart. Nothing of this phone is in it.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
R="${LPOCO_HEALTH_ROOT:-}"
if [ -s "$R/run/clock-measured" ]; then
	say clock-measured kernel pass "measured: $(head -n 1 "$R/run/clock-measured")"
elif [ -e "$R/run/systemd/timesync/synchronized" ]; then
	say clock-measured kernel pass "measured: synchronised over the network, $(date -u -r "$R/run/systemd/timesync/synchronized" +%FT%TZ)"
else
	say clock-measured kernel skip "the floor alone: nothing has set this clock since the start, so no stamp is a measured time"
fi
