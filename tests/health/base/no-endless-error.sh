# shell-logic: phone-side
# No error repeats itself without end. The kernel's error lines of this start are counted by their words, with hardware,
# IPv4 and IPv6 addresses taken out whole first (else their letters stay in the line it prints) and then numbers.
# More than 20 of one is a driver that fails and tries again for ever. In proven/1's hour one
# line came 910 times (the touch driver with no firmware), the next most 10 times (run 2026-12-24-8's kernel log).
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
if ! log=$(journalctl -k -b 0 -p err -o cat --no-pager 2>/dev/null); then
	say no-error-without-end kernel fail "the journal cannot be asked for the kernel's errors"
	exit 0
fi
most=$(printf '%s\n' "$log" | sed -E 's/([0-9a-fA-F]{2}[:-]){5}[0-9a-fA-F]{2}/ADDR/g; s/([0-9a-fA-F]{0,4}:){2,7}[0-9a-fA-F]{0,4}(%[A-Za-z0-9]+)?/ADDR/g; s/([0-9]{1,3}\.){3}[0-9]{1,3}/ADDR/g; s/0x[0-9a-fA-F]*/N/g; s/[0-9]+/N/g' | grep . | sort | uniq -c | sort -rn | head -n 1)
n=$(printf '%s' "$most" | awk '{ print $1 + 0 }')
check no-error-without-end kernel "$([ "${n:-0}" -le 20 ] && echo true)" "the most repeated kernel error line, ${n:-0} times: ${most:-none}"
