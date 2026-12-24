# shell-logic: phone-side
# The card's use-case profile (parts/sound.toml) is read by ALSA itself: its HiFi verb and speaker device are switched
# on. A profile that names a control the kernel has not, or does not parse, fails here. The mixer is put back.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
saved=$(mktemp) || { say ucm-loads audio-speaker fail "no file for the mixer"; exit 0; }
alsactl -f "$saved" store 0 2>/dev/null || { rm -f "$saved"; say ucm-loads audio-speaker fail "the mixer could not be saved"; exit 0; }
said=$(alsaucm -c 0 set _verb HiFi set _enadev Speaker 2>&1)
rc=$?
alsactl -f "$saved" restore 0 >/dev/null 2>&1
rm -f "$saved"
check ucm-loads audio-speaker "$([ "$rc" = 0 ] && echo true)" "alsaucm on card 0, HiFi and Speaker: ${said:-ok} (exit $rc)"
