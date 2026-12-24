# shell-logic: phone-side
# The root stays as it was built and lets no password in. Asked at every start: the timers that run (only the health
# check's own and systemd's cleaning of /tmp, so none upgrades a package or discards a block; a timer switched on by a
# new package fails it by name), and what sshd offers, by sshd's own answer. Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
R="${LPOCO_HEALTH_ROOT:-}"
if t=$(systemctl list-units --type=timer --state=active --plain --no-legend 2>/dev/null); then
	other=$(printf '%s\n' "$t" | awk '$1 != "" && $1 != "lpoco-health.timer" && $1 != "systemd-tmpfiles-clean.timer" { printf "%s ", $1 }')
	check root-stays-as-built kernel "$([ -z "$other" ] && echo true)" "active timers beyond the health check's and systemd's /tmp cleaning: ${other:-none}"
else
	say root-stays-as-built kernel fail "systemctl cannot be asked for the timers"
fi
if s=$("$R/usr/sbin/sshd" -T 2>/dev/null); then
	of() { printf '%s\n' "$s" | awk -v k="$1" 'tolower($1) == k { print tolower($2); exit }'; }
	pw=$(of passwordauthentication); kbd=$(of kbdinteractiveauthentication); rl=$(of permitrootlogin)
	ok=
	case "$pw.$kbd.$rl" in no.no.prohibit-password | no.no.without-password) ok=true ;; esac
	check sshd-takes-no-password usb "$ok" "sshd offers: passwordauthentication ${pw:-not said}, kbdinteractiveauthentication ${kbd:-not said}, permitrootlogin ${rl:-not said}"
else
	say sshd-takes-no-password usb fail "sshd -T cannot say what sshd offers"
fi
