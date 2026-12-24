# shell-logic: phone-side
# The PD mapper was in place before the ADSP was told to boot: the mechanism, which every start shows, not the outcome
# (a card that happened to come up). Its module was loaded before the processors' driver qcom_q6v5_pas (what the softdep
# holds: without it the driver is loaded first, though the CDSP's start may then load the mapper before the ADSP by
# luck) and before "powering up adsp", and its server was registered (the
# driver's probe, in the ADSP's own start) before "remote processor adsp is now up": a mapper loaded late is loaded
# after the first, or probes after the second. The kernel says neither moment by itself: part sensors switches on the
# module loader's own debug line and initcall_debug's probe line before udev starts (research
# surya-adsp-pd-mapper-order). Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
log=$(klog)
# the time, in seconds since the start, of the first line that holds the words
at() { printf '%s\n' "$log" | grep -m1 -e "$1" | sed -n 's/^\[ *\([0-9.]*\)\].*/\1/p'; }
loaded=$(at 'Core section allocation order for qcom_pd_mapper:')
told=$(at 'powering up adsp')
pas=$(at 'Core section allocation order for qcom_q6v5_pas:')
served=$(at 'probe of qcom_common\.pd-mapper\.[0-9]* returned 0 ')
up=$(at 'remote processor adsp is now up')
detail="mapper loaded at ${loaded:-never said} s, the processors' driver at ${pas:-never said} s, ADSP told to boot at ${told:-never said} s, mapper registered at ${served:-never said} s, ADSP up at ${up:-never said} s"
ok=$(awk -v p="$pas" -v l="$loaded" -v t="$told" -v s="$served" -v u="$up" 'BEGIN { if (p != "" && l != "" && t != "" && s != "" && u != "" && l + 0 < p + 0 && l + 0 < t + 0 && s + 0 < u + 0) print "true" }')
check adsp-mapper-first sensors "$ok" "$detail"
