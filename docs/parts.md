<!-- Generated from data/ by tad. Do not edit by hand. -->

# Parts

### Row 1

Component
: audio-speaker

Status
: works

Evidence
: 20261119-174310

Notes
: Stereo, both speakers, verified by ear on 2026-11-09 through PipeWire (left-only tone from the top speaker, right-only from the bottom). Needs two fixes not yet upstream: the tas2562 amplifier driver set 32-bit I2S slots on a link clocked for 16-bit, so the right channel fell outside the frame (kernel patch on linux-phone-oco/linux branch fix/tas2562-i2s-slot-length); and the packaged UCM profile is mono with no amplifier channel setup (stereo profile in surya-lab ucm/). Also needs the ADSP sensors service off (adsp-sensor-crash-loop). Both fixes are installed on the test phone, over package files a system update would replace. Measured 2026-11-11 with a microphone placed at the bottom: the right channel is the bottom speaker (7 dB louder there).

Updated
: 2026-11-19

Judged
: works

Measured
: adsp-running pass 20261119-174310, amp-channels pass 20261119-174310, amp-volume-0x4c pass 20261119-174310, amp-volume-0x4d pass 20261119-174310, default-output pass 20261119-174310, sound-card pass 20261119-174310, speaker-stereo pass 20261119-174310

Measured run
: 20261119-174310


### Row 2

Component
: audio-headphone

Status
: unknown

Evidence
: 20261119-174310

Notes
: The headset jack's detector is present. Sound through it needs a person and a pair of headphones: a witnessed test, not done yet.

Updated
: 2026-11-19

Judged
: unknown

Measured
: jack-detector pass 20261119-174310

Measured run
: 20261119-174310


### Row 3

Component
: audio-mic

Status
: works

Evidence
: 20261119-174310

Notes
: Both microphones work on mainline (2026-11-17): the bottom one on WCD9375 ADC1, the top one on ADC2 at INP3, through the TX SoundWire bus and the DSP's TX_CODEC_DMA_TX_3, with the UCM profile's Mic and TopMic. The phone proves it after every boot: a soft 1 kHz beep through its speaker (-6 dBFS at 20%, which the author heard and approved) is found by each microphone through the sound server, 40-60 dB above the noise. Runs on the kept kernel linux-phone-oco/linux test/surya-mic (four WCD9375 fixes, PRs 3-6, queued for sm7150-mainline). The headset microphone is not yet tried.

Updated
: 2026-11-19

Judged
: works

Measured
: mic-hears-speaker pass 20261119-174310, mic-records pass 20261119-174310, mic-top-hears-speaker pass 20261119-174310

Measured run
: 20261119-174310


### Row 4

Component
: audio-earpiece

Status
: works

Evidence
: 20261119-174310

Notes
: The earpiece is the top speaker: the TAS2564 at 0x4d (left of the stereo pair), not the WCD9375's EAR amplifier, which is silent (the author listened, 2026-11-17). The UCM profile's Earpiece device plays through it alone at -18 dB, both channels mixed. The phone proves it after every boot: earpiece-heard - a soft tone through the Earpiece found by the top microphone, 50 dB above the noise.

Updated
: 2026-11-19

Judged
: works

Measured
: earpiece-heard pass 20261119-174310

Measured run
: 20261119-174310


### Row 5

Component
: camera-front

Status
: broken

Evidence
: 20261119-174310

Notes
: The camera pipeline and its three control buses work; the phone's description lists no image sensor, which alone is why the cameras are dark. The vendor's kernel gives the wiring of seven sensor slots and names no model. Next: power a slot and ask the chip what it is (surya-lab, research/cameras.md). Added 2026-12-22: others report all five cameras streaming on this phone, with new sensor drivers and one clock for every CSIPHY (pulpoff/linux-surya; docs research surya-beside-walleye); not measured here.

Updated
: 2026-11-19

Judged
: broken

Measured
: image-sensor fail 20261119-174310

Measured run
: 20261119-174310


### Row 6

Component
: camera-rear

Status
: broken

Evidence
: 20261119-174310

Notes
: The camera pipeline and its three control buses work; the phone's description lists no image sensor, which alone is why the cameras are dark. The vendor's kernel gives the wiring of seven sensor slots and names no model. Next: power a slot and ask the chip what it is (surya-lab, research/cameras.md). Added 2026-12-22: others report all five cameras streaming on this phone, with new sensor drivers and one clock for every CSIPHY (pulpoff/linux-surya; docs research surya-beside-walleye); not measured here.

Updated
: 2026-11-19

Judged
: broken

Measured
: image-sensor fail 20261119-174310

Measured run
: 20261119-174310


### Row 7

Component
: display-panel

Status
: works

Evidence
: 20261119-174310

Notes
: Video-mode panel fixes and panel regulator/variant support landed (6.7.4, 6.13.2).

Updated
: 2026-11-19

Judged
: works

Measured
: backlight pass 20261119-174310, panel-connected pass 20261119-174310

Measured run
: 20261119-174310


### Row 8

Component
: touchscreen

Status
: works

Evidence
: 20261119-174310

Notes
: nt36xxx touchscreen driver rewrite for xiaomi-surya landed (6.7.4).

Updated
: 2026-11-19

Judged
: works

Measured
: touch-device pass 20261119-174310

Measured run
: 20261119-174310


### Row 9

Component
: haptics

Status
: partial

Evidence
: 20261119-174310

Notes
: The driver is bound and its input device present (run 20261119-174310); nobody has recorded feeling it. pulpoff/linux-surya reports that the driver runs but never moves the motor on this chip without a fix (read 2026-12-22, not measured here). Was 'works' on the word of the package's changelog.

Updated
: 2026-11-19

Judged
: partial

Measured
: vibrator pass 20261119-174310

Measured run
: 20261119-174310


### Row 10

Component
: modem-data

Status
: works

Evidence
: 20261117-185149

Notes
: Mobile data works on mainline with a SIM (2026-11-17, Vodafone.de, LTE): tqftpserv >= 1.2 (from Alpine edge until v3.24 carries it) lets the modem finish starting, and a NetworkManager gsm connection with no APN uses the network's default. The phone proves it after every boot: mobile-data - three pings and a 100 kB download over the modem's interface. surya-lab provisions both (packages tqftpserv@edge, lab/mobile.nmconnection).

Updated
: 2026-11-17

Judged
: works

Measured
: mobile-data pass (works) 20261117-124832, modem-registered pass (works) 20261117-124915, modem-running pass (present) 20261117-185149, modem-seen pass (present) 20261117-185149

Measured run
: 20261117-185149


### Row 11

Component
: modem-calls

Status
: works

Evidence
: 20261117-185149

Notes
: Calls work both ways on mainline (2026-11-17, Vodafone.de network, 1&1 SIM): q6voice (from pulpoff/linux-surya, sdm845-mainline's drivers) in the kept kernel, a Voice Call UCM verb with earpiece and speaker, q6voiced and an uplink capture service. The phone proves it once a day: call-echo calls an echo line, plays a tone and hears it come back. The author heard the echo line's announcement on the earpiece.

Updated
: 2026-11-17

Judged
: works

Measured
: call-audio-path pass (present) 20261117-185149, call-echo pass (works) 20261117-094741

Measured run
: 20261117-185149


### Row 12

Component
: modem-sms

Status
: works

Evidence
: 20261117-094741

Notes
: SMS works both ways on mainline (2026-11-17, Vodafone.de network): the phone texts its own number and receives it in seconds; the author saw it arrive. Proven once a day by sms-loopback (surya-lab tests/health/base).

Updated
: 2026-11-17

Judged
: works

Measured
: sms-loopback pass (works) 20261117-094741

Measured run
: 20261117-094741


### Row 13

Component
: wifi

Status
: works

Evidence
: 20261119-174310

Notes
: Joins a network, holds an address, and its gateway answers - checked after every start. Speed and the 5 GHz band are not measured.

Updated
: 2026-11-19

Judged
: works

Measured
: wifi-connected pass 20261119-174310, wifi-interface pass 20261119-174310, wifi-reaches-gateway pass 20261119-174310

Measured run
: 20261119-174310


### Row 14

Component
: bluetooth

Status
: partial

Evidence
: 20261119-174310

Notes
: The adapter is powered and hears nearby devices (five on 2026-11-11) - checked after every start. Pairing, and sound over Bluetooth, have not been tried.

Updated
: 2026-11-19

Judged
: partial

Measured
: bt-controller pass 20261119-174310, bt-hci0-up pass 20261119-174310, bt-no-controller-crash pass 20261119-174310, bt-no-irq-storm pass 20261119-174310, bt-powered pass 20261119-174310, bt-rfkill-not-stuck pass 20261119-174310, bt-serial-wakeup-on pass 20261119-174310

Measured run
: 20261119-174310


### Row 15

Component
: nfc

Status
: partial

Evidence
: 20261119-174310

Notes
: The controller is present as nfc0 (run 20261119-174310). No tag has been read.

Updated
: 2026-11-19

Judged
: partial

Measured
: nfc-device pass 20261119-174310

Measured run
: 20261119-174310


### Row 16

Component
: fingerprint

Status
: broken

Evidence
: 20261119-174310

Notes
: No fingerprint reader is exposed by the kernel.

Updated
: 2026-11-19

Judged
: broken

Measured
: reader-exposed fail 20261119-174310

Measured run
: 20261119-174310


### Row 17

Component
: sensors

Status
: works

Evidence
: 20261119-174310

Notes
: Motion, ambient light and proximity answer through iio-sensor-proxy (run 20261119-174310: Accelerometer, AmbientLight, Proximity; proximity reads near 0). Not proven: a hand at the ear (sensors-proximity-cover-witnessed), and sleep with the sensor helper running (resume-stall-stop-clients).

Updated
: 2026-11-19

Judged
: works

Measured
: motion-and-light pass 20261119-174310, proximity-reads pass 20261119-174310

Measured run
: 20261119-174310


### Row 18

Component
: usb-otg

Status
: partial

Evidence
: 20261119-174310

Notes
: The USB role switch is there (run 20261119-174310). No device plugged into the phone has been recorded as working; the package's changelog says OTG support was added (6.13.2).

Updated
: 2026-11-19

Judged
: partial

Measured
: usb-awake pass 20261119-174310, usb-role pass 20261119-174310

Measured run
: 20261119-174310


### Row 19

Component
: fastboot

Status
: works

Notes
: Required for Nura to be installable at all, and for lab-agent's own boot-and-test loop.

Updated
: 2026-11-04

Judged
: works


### Row 20

Component
: deep-sleep

Status
: broken

Evidence
: 20261117-185149

Notes
: Not measured yet: on USB the lab keeps the phone awake, and it has not suspended in a measured boot. Read 2026-11-17 without a suspend: the SoC's sleep counters work (CX collapse 0, AOSS sleep 0), the audio DSP never slept, and the device tree asks for SC7180's cluster parameters, not surya's. The path: decision 2026-11-17-deep-sleep-measured-s2idle; the steps are the sleep-* backlog items.

Updated
: 2026-11-17

Judged
: unknown

Measured
: soc-sleeps fail (works) 20261117-185149

Measured run
: 20261117-185149


### Row 21

Component
: battery

Status
: works

Evidence
: 20261119-174310

Notes
: The gauge gives a capacity and the charger's online flag is read. Charging status reads Unknown at 100 %. Charging while off: off-state-charging.

Updated
: 2026-11-19

Judged
: works

Measured
: battery-gauge pass 20261119-174310, charger-online pass 20261119-174310

Measured run
: 20261119-174310


### Row 22

Component
: buttons

Status
: partial

Evidence
: 20261119-174310

Notes
: The power, volume-down and gpio key devices are there; the check presses nothing. The volume-down key chatters (surya-key-chatter-resin in docs).

Updated
: 2026-11-19

Judged
: partial

Measured
: buttons-report pass 20261119-174310

Measured run
: 20261119-174310


### Row 23

Component
: kernel

Status
: works

Evidence
: 20261119-174310

Notes
: 7.1.0-sm7150-calls+ (29d92793b, nine commits on the sm7150-mainline v7.2 line) boots and runs the suite. A test kernel once hung with no trace (surya-unreachable-after-calls4-try), and one reboot out of it froze.

Updated
: 2026-11-19

Judged
: works

Measured
: no-oops pass 20261119-174310, boot-warnings pass 20261119-174310

Measured run
: 20261119-174310


### Row 24

Component
: gnss

Status
: unknown

Notes
: not known yet: no test exists here (gps-measurable). Others report a fix on this phone once the modem's position engine is unlocked by qmicli after each boot, with no kernel work (pulpoff/linux-surya, woodyst/surya-pmos; read 2026-12-22, not measured here).

Updated
: 2026-12-22


### Row 25

Component
: gpu

Status
: unknown

Notes
: not known yet: no test of ours renders on the GPU (docs step gpu-renders). Phosh, which needs it, has run here (phosh-usb).

Updated
: 2026-12-22
