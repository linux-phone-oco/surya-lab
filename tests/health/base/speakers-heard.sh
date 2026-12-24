# shell-logic: phone-side
# surya hears its own speakers, by ALSA alone, without a sound server: a quiet tone through each amplifier in turn
# (1000 Hz on the top one, which takes the left channel, 1500 Hz on the bottom one), recorded by the bottom microphone
# and looked for by lpoco-health's tone finder; then the earpiece (the top amplifier alone, both channels mixed, -18 dB);
# then the same tone with both amplifiers at their lowest (-110 dB), where it must be gone: it went through the air, not
# through the DSP. The level is device.toml [hear] as a sound server would apply it: TEST_TONE_DBFS at TEST_VOLUME on a
# cubic volume curve, never above -30 dBFS. The routes are those of the UCM profile (parts/sound.toml); the mixer is put back.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
tests="speaker-left-heard speaker-right-heard earpiece-heard speakers-silent-amps-off"
component() { case $1 in earpiece-*) echo audio-earpiece ;; *) echo audio-speaker ;; esac; }
all_fail() { for t in $tests; do say "$t" "$(component "$t")" fail "$1"; done; }
card=POCO
grep -q "$card" "${LPOCO_HEALTH_ROOT:-}/proc/asound/cards" 2>/dev/null || { all_fail "no sound card"; exit 0; }
level=$(awk -v l="${TEST_TONE_DBFS:--40}" -v v="${TEST_VOLUME:-20%}" 'BEGIN { sub("%", "", v); if (v + 0 <= 0 || l > 0) exit 1; x = l + 60 * log(v / 100) / log(10); if (x > -30) exit 1; printf "%.1f", x }') ||
	{ all_fail "no usable level in ${TEST_TONE_DBFS:-unset} at ${TEST_VOLUME:-unset}"; exit 0; }
dir=$(mktemp -d) || { all_fail "no folder for the tones"; exit 0; }
alsactl -f "$dir/mixer" store 0 2>/dev/null || { rm -rf "$dir"; all_fail "the mixer could not be saved"; exit 0; }
trap 'alsactl -f "$dir/mixer" restore 0 >/dev/null 2>&1; rm -rf "$dir"' EXIT
set_to() { amixer -c 0 cset name="$1" "$2" >/dev/null 2>&1; }
route() {
	set_to 'TERT_MI2S_RX Audio Mixer MultiMedia1' 1 && set_to 'MultiMedia2 Mixer TX_CODEC_DMA_TX_3' 1 &&
		set_to 'TX DEC0 MUX' SWR_MIC && set_to 'TX SMIC MUX0' ADC0 && set_to 'TX_AIF1_CAP Mixer DEC0' 1 &&
		set_to 'ADC1_MIXER Switch' 1 && set_to 'ADC1 Switch' 1 && set_to 'ADC1 Volume' 18 && set_to 'TX_DEC0 Volume' 104
}
route || { all_fail "the routes could not be set"; exit 0; }
# amps LEFT-SELECT LEFT-VOLUME RIGHT-VOLUME (0..110: -110..0 dB)
amps() {
	set_to 'Left ASI1 Sel' "$1" && set_to 'Right ASI1 Sel' Right &&
		set_to 'Left Digital Volume Control' "$2" && set_to 'Right Digital Volume Control' "$3"
}
# hear FREQ: record 2 s, play 1 s of FREQ in the middle of it; the finder's line, and its exit (0 found, 1 not)
hear() {
	lpoco-health tone make --raw --channels 2 --freq "$1" --secs 1 --level "$level" "$dir/tone" || return 2
	rm -f "$dir/rec"
	arecord -q -D hw:0,1 -f S16_LE -r 48000 -c 1 -d 2 -t raw "$dir/rec" 2>/dev/null &
	rec=$!
	sleep 0.5
	aplay -q -D hw:0,0 -f S16_LE -r 48000 -c 2 -t raw "$dir/tone" >/dev/null 2>&1 || { wait "$rec"; return 2; }
	wait "$rec" || return 2
	lpoco-health tone find --freq "$1" --min-snr 20 --rate 48000 --from 0.8 --to 1.3 "$dir/rec"
}
# one TEST FREQ WANT(0 heard, 1 gone) LEFT-SELECT LEFT-VOLUME RIGHT-VOLUME
one() {
	amps "$4" "$5" "$6" || { say "$1" "$(component "$1")" fail "the amplifiers could not be set"; return; }
	said=$(hear "$2")
	rc=$?
	check "$1" "$(component "$1")" "$([ "$rc" = "$3" ] && echo true)" \
		"$2 Hz at $level dBFS, amplifiers $4 $5/$6: heard at $(json_field level_dbfs "$said") dBFS against $(json_field noise_dbfs "$said") dBFS of noise (finder's exit $rc, wanted $3)"
}
one speaker-left-heard 1000 0 Left 110 0
one speaker-right-heard 1500 0 Left 0 110
one earpiece-heard 1000 0 LeftRightDiv2 92 0
one speakers-silent-amps-off 1000 1 Left 0 0
