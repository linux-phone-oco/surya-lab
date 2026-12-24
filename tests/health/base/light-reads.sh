# The ambient light sensor, on its own line (parts/sensors.toml): the suite's motion-and-light passes on any one of
# motion and light, so a lost light sensor hid behind the accelerometer. Asked of iio-sensor-proxy's own answer
# (net.hadess.SensorProxy), then one value read, as monitor-sensor 3.9 writes it. Nothing is changed.
. "${LPOCO_HEALTH_LIB:-/usr/lib/lpoco-health/lib.sh}"
if busctl --system get-property net.hadess.SensorProxy /net/hadess/SensorProxy net.hadess.SensorProxy HasAmbientLight 2>/dev/null | grep -q true; then
	r=$(timeout 8 monitor-sensor --light 2>/dev/null | grep -m1 -o 'value: [0-9.]*, unit: [a-z]*\|Light changed: [0-9.]*')
	check light-reads sensors "$([ -n "$r" ] && echo true)" "ambient light sensor through iio-sensor-proxy: ${r:-no reading in 8 s}"
else
	say light-reads sensors fail "no ambient light sensor exposed (iio-sensor-proxy has none)"
fi
