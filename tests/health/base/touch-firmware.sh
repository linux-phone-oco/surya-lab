# shell-logic: phone-side
# The touch panel's chip runs its firmware. The suite's touch-device asks only for an input device, which the driver
# registers with no firmware at all; the driver says "Touch IC fw loaded ok" once the chip runs it, and "request fw
# fail" each time the file is not there, every 4 s (linux drivers/input/touchscreen/nt36xxx_core.c). The ramdisk has no
# firmware, so the root's is found by a later try; after that no try may fail again. Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
absent touchscreen && { say touch-firmware-loaded touchscreen skip "the manifest says this phone has no touchscreen"; exit 0; }
log=$(klog)
tries=$(printf '%s\n' "$log" | grep -c 'nt36xxx.*request fw fail')
later=$(printf '%s\n' "$log" | awk '/nt36xxx.*Touch IC fw loaded ok/ { loaded = 1 } loaded && /nt36xxx.*request fw fail/ { n++ } END { print n + 0 }')
if ! printf '%s\n' "$log" | grep -q 'nt36xxx.*Touch IC fw loaded ok'; then
	say touch-firmware-loaded touchscreen fail "no 'Touch IC fw loaded ok' in the kernel log, $tries tries found no file"
elif [ "$later" != 0 ]; then
	say touch-firmware-loaded touchscreen fail "the chip ran its firmware, and $later tries after that found no file"
else
	say touch-firmware-loaded touchscreen pass "the chip runs its firmware, after $tries tries that found no file"
fi
