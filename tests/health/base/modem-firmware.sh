# shell-logic: phone-side
# The modem says which firmware it runs: ModemManager's `firmware revision` line, and nothing else of what it says (the
# same answer holds the IMEI and numbers, which no report may).
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
absent modem && { say modem-firmware modem-data skip "the manifest says this phone has no modem"; exit 0; }
v=$(mmcli -m any 2>/dev/null | sed 's/\x1b\[[0-9;]*m//g' | sed -n 's/^.*| *firmware revision: *//p' | head -n1)
check modem-firmware modem-data "$([ -n "$v" ] && echo true)" "firmware revision: ${v:-not said}"
