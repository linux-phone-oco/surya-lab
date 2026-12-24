<!-- Generated from data/ by tad. Do not edit by hand. -->

# Research

<a id="wiki-against-our-checks"></a>
### wiki-against-our-checks

Date
: 2026-11-11

Brief
: What does the community report for surya, and where does it disagree with what our checks measure?

Question
: What does the community report for surya, and where does it disagree with what our checks measure?

Found
: Of 19 parts, 9 agree. The wiki reports calls, SMS and NFC working where our checks say unknown (no SIM card yet); mobile data and Bluetooth working where we measured partial; the speaker partial where we measured it working; and the sensors working where we measured broken - possibly our own doing, since we masked the sensor service to stop the audio processor crashing on suspend. The claims were gathered earlier, on an unrecorded date; this comparison is of today.

Sources
: surya-wiki


<a id="sm7150-cluster-params"></a>
### sm7150-cluster-params

Date
: 2026-11-17

Brief
: Does sm7150's device tree ask the firmware for the cluster states surya's firmware knows?

Question
: Does sm7150's device tree ask the firmware for the cluster states surya's firmware knows?

Found
: Apparently not, for the two deepest. sm7150.dtsi (sm7150-mainline, the same in our tree) carries three cluster states whose latencies are surya's own but whose PSCI parameters are SC7180's: 0x41000044 (cluster power collapse), 0x41001244 and 0x4100b244. surya's own Android device tree (lpm-levels, cluster mode shifted by 4) has l3-pc 0x4, cx-off 0x224 and llcc-off 0xc24 - that is 0x41000044, 0x41002244 and 0x4100c244; 0x4100c244 is also what SM8150, the closest sibling, uses for its one cluster sleep. On the phone the deepest state (0x4100b244) was never entered once at runtime. Whether the firmware rejects, demotes or honours SC7180's values is not known: it is the first thing a measured suspend settles. SM7150 is not yet in mainline: the 2025 upstreaming series is to be resent, so a correction can go into it.

Sources
: sm7150-dtsi-v72, surya-downstream-fdt, sm8150-cluster-idle, sm7150-upstream-series

About
: deep-sleep


<a id="surya-sleep-measured"></a>
### surya-sleep-measured

Date
: 2026-11-17

Brief
: Where does surya's deep sleep stand, measured on the phone itself?

Question
: Where does surya's deep sleep stand, measured on the phone itself?

Found
: Measured 2026-11-17 on the test kernel 7.1.0-rc3-sm7150-wcd, read only. The kernel offers only s2idle, as on every Qualcomm phone. PSCI 1.1 runs in OS-initiated mode, and the CPU and cluster idle states are in use at runtime. The SoC's own sleep counters are readable (qcom_stats, from rpmh-stats at 0xc3f0000). Since boot: no suspend at all (suspend_stats success 0 - on USB the lab holds devlab-usb, and Sxmo holds sxmo_not_suspendable and sxmo_modem_warming_up); CX collapse (cxsd) 0, AOSS sleep (aosd) 0, DDR low-power states 0; the deepest cluster state (cluster-sleep-2) never entered once while the lighter two were entered thousands of times. The audio DSP never slept (adsp 0) while the compute DSP and the modem slept about 200 times each; no audio stream was open, yet the VA, TX and RX macros stayed active, and the command line carries soundwire_qcom.stay_awake=1 from the microphone hunt. So no measurement of deep sleep exists yet, and two things already seen would keep the SoC from its floor.

Sources
: soc-sleeps-check

About
: deep-sleep


<a id="checking-calls-automatically"></a>
### checking-calls-automatically

Date
: 2026-11-11

Brief
: How can calls, messages and data be checked without a person?

Question
: How can calls, messages and data be checked without a person?

Found
: Data checks itself: a small download over the mobile connection. A call needs someone to answer: a second phone on a test stand that answers and confirms, or a programmable telephone number that answers and plays a known tone the phone can hear. Until then, half-manual: the phone calls a person's number and the person confirms through the inbox.

Sources
: twilio-voice

About
: modem-calls


<a id="microphone-codec-drops-off"></a>
### microphone-codec-drops-off

Date
: 2026-11-17

Brief
: Why does nothing come back from surya's main microphone, now that the WCD9375 enumerates and the sound card is made?

Question
: Why does nothing come back from surya's main microphone, now that the WCD9375 enumerates and the sound card is made?

Found
: The codec dropped off both SoundWire buses because ASoC puts every idle component into its sleep pin state, and the codec's sleep state drove its active-low reset low (traced: snd_soc_bind_card committed it 0.24 ms before both interfaces went UNATTACHED). Without a sleep state the codec stays attached and capture prepares (linux-phone-oco/linux PR #4); the SoundWire pin-mux fix is PR #3. Capture still yields exact zeros: the built-in microphones are digital mics (vendor: TX DMIC1-3 on LPI gpio26-29, function 1, mic bias 1 and 3); this ADSP rejects the VA capture port, so they go through the TX macro to TX_CODEC_DMA_TX_3; with the VA DMIC clocks forced on the TX path still reads zeros, as it does from ADC1 - the next fault sits in the TX decimator to DSP leg. Details: research/microphone.md.

Sources
: vendor-sm6150-lpi-dtsi vendor-sm6150-audio-overlay lineage-sm6150-wcd937x

About
: audio-mic


<a id="the-modem-with-a-sim"></a>
### the-modem-with-a-sim

Date
: 2026-11-11

Brief
: Why does the modem not go online once a SIM card is in?

Question
: Why does the modem not go online once a SIM card is in?

Found
: With the SIM in (operator 1&1, card present and ready) the modem refuses every request to go online: its own operating mode reads shutting-down from the start of boot, and ModemManager gets DeviceNotReady. The modem processor boots cleanly; rmtfs and tqftpserv run; the kernel's pd-mapper module is loaded. Meanwhile the modem reads and writes /readwrite/lctoem.tmp over tqftpserv in an endless loop, with rsize=0 seek=0 options, each read ending at once - the same kind of loop that postmarketOS fixed for the Fairphone 4 and 5 with a tqftpserv that handles rsize and seek. A reboot with the SIM in place changed nothing.

Sources
: pmaports-tqftpserv-4747

About
: modem-data


<a id="mic-zeros-meant-no-input"></a>
### mic-zeros-meant-no-input

Date
: 2026-11-17

Brief
: What made the TX decimator to codec DMA path deliver zeros, and what does a capture of zeros tell?

Question
: What made the TX decimator to codec DMA path deliver zeros, and what does a capture of zeros tell?

Found
: The decimator-to-DSP leg worked all along: each silent recording began with ~0.5 s of ringing (-1774 settling to exact 0), the high-pass filter draining a constant input - the decimator ran and its output reached TX_CODEC_DMA_TX_3, but no samples entered it. The cause was upstream of the decimator: the capture link named the TX SoundWire controller's DAI 0, its playback DAI (qcom_swrm_register_dais makes the first num_dout_ports DAIs playback, and this controller has one dout port), so sdw_stream_add_master was never called and the codec's ports never programmed. The same one-dout-port shift moves master port numbers by one (ports start at 2; swr2's qcom,ports-* arrays begin with 0xff). For DMICs the same reading held: with no clock on the pin the data line is static and the filter removes it. So: start-up ringing then exact zeros means no input reaches the decimator - look at the source (SoundWire stream, DMIC clock), not the DMA or the AFE port. The AFE port is the vendor's too: TX AIF1 on TX_CDC_DMA_TX_3 (45111 = 0xB037), accepted by this ADSP.

Sources
: pulpoff-linux-surya,sm7150-mainline-pr60,lineage-sm6150-bolero

About
: audio-mic


<a id="call-audio-on-surya"></a>
### call-audio-on-surya

Date
: 2026-11-17

Brief
: What does a voice call with sound both ways need on surya, and what is there now?

Question
: What does a voice call with sound both ways need on surya, and what is there now?

Found
: Read on the phone 2026-11-17 (devlab phone sh, read only): the modem is online now - LTE on Vodafone.de (26202), registered home, packet service attached, signal 71%, UE mode csps-1, voice-centric with PS (VoLTE) preferred, so a call goes VoLTE if the modem's IMS profile allows it, else falls back to GSM; ModemManager 1.25.95, libqmi 1.38, tqftpserv 1.3, rmtfs 1.3; callaudiod and q6voiced are installed; no calls listed. The kernel (7.1.0-sm7150-mic+, linux-phone-oco/linux test/surya-mic) has no VoiceMMode PCM and no Voice Mixer controls: q6voice is not in it. pulpoff/linux-surya (7.2.15 on surya) carries calls with audio both ways: q6voice from sdm845-mainline (MVM, CVS, CVP over APR) with the CVD 2.3 set-up SM7150 needs (from the CVP version), codec DMA ports, a zeroed command buffer and the start moved from startup to prepare; the device tree adds the APR services and a hostless VoiceMMode1 link (PCM 4, hw:0,4) that q6voiced opens per call; routing 'TERT_MI2S_RX Voice Mixer VoiceMMode1' and 'VoiceMMode1 Capture Mixer TX_CODEC_DMA_TX_3' (our kernel uses the same back-end names); 'VoiceMMode1 TX Topology' at 0x10F70 (none) since the default 0x10F71 sends silence without Xiaomi's calibration; and the uplink is silent unless a 1-channel capture runs on TX_CODEC_DMA_TX_3 for the whole call (their surya-call-uplink on MultiMedia3; 2 channels or a prepared-only stream do not do). callaudiod picks a UCM Voice Call verb (earpiece or speaker). The order: q6voice and the device tree first (the PCM and controls appear - check call-audio-path), then UCM Voice Call with the topology and the uplink capture, then a call.

Sources
: pulpoff-linux-surya

About
: modem-calls


<a id="modem-online-tqftpserv"></a>
### modem-online-tqftpserv

Date
: 2026-11-17

Brief
: Why did surya's modem fail as soon as a SIM went in, and what makes mobile data work?

Question
: Why did surya's modem fail as soon as a SIM went in, and what makes mobile data work?

Found
: The modem looped 4769 times reading and writing /readwrite/lctoem.tmp: tqftpserv 1.1.1 (Alpine v3.24) never writes short WRQ files, so the state files stayed 0 bytes, the modem stayed in DMS mode shutting-down, UIM reported 'GW primary session index unknown' and ModemManager 'sim-missing'. tqftpserv 1.3 from Alpine edge (two packages, no other dependencies) fixed it on the next boot: mode online, Vodafone.de LTE, home registration, signal 71%. Mobile data then failed with 'Multiple PDN connection to same APN not allowed' when the NetworkManager connection named the APN web.vodafone.de: the modem's default profile attaches with an empty APN, which the network fills in. A gsm connection with no APN works: IPv4 and IPv6, 3/3 pings at 32 ms, 500 kB at 1.2 MB/s. The SIM sits in slot 2 (slot 1: no ATR), as pmaports #4441 found.

Sources
: pmaports-4441-tqftpserv

About
: modem-data


<a id="sensors-registry-rebuild"></a>
### sensors-registry-rebuild

Date
: 2026-11-17

Brief
: Why does the ADSP sensors service crash-loop the audio DSP on surya, and what would stop it without changing the firmware?

Question
: Why does the ADSP sensors service crash-loop the audio DSP on surya, and what would stop it without changing the firmware?

Found
: Measured on the phone (read only, kept kernel 7.1.0-sm7150-calls+, 2026-11-17) and read in hexagonrpcd's source. At start the DSP's registry sensor compares each config it knows (the registry's sns_reg_config: 47 configs, every one recorded with data 1230768000 - 2009-01-01, Android's fixed vendor mtime) with the config files hexagonrpcd serves, and hexagonrpcd passes their real mtime: all 46 on the phone carry 1779945838 (the package's build time), and sns_pickup.json is listed but absent. Every config therefore looks changed, the DSP re-parses and writes (temp.json), hexagonrpcd refuses every write by design, and the DSP asserts (SNS_REG_INIT, sns_registry_sensor.c) and restarts with audio. The version marker sns_reg_version, whose absence also forces a rebuild elsewhere (hexagonrpc #19), cannot be served at all: the virtual persist/sensors/registry holds only its registry subdirectory. So no trial of 2026-11-09 had both conditions of an untouched registry - the marker reached and the configs unchanged; they disproved only a registry swap. Hypothesis to settle first: configs touched to 1230768000 (and no listed config missing) make the pre-parsed registry current, so nothing is written and the ADSP stays up. Independent of it: the same assert is open upstream on X1P42100 (#29, 2026-11-14) and was stopped by writes elsewhere (#19, #27).

Sources
: hexagonrpc-source,hexagonrpc-19,hexagonrpc-27,hexagonrpc-29,firmware-xiaomi-surya,libssc

About
: sensors


<a id="sensors-hardware-surya"></a>
### sensors-hardware-surya

Date
: 2026-11-17

Brief
: Which sensors does surya carry, where, and is in-call proximity a real sensor?

Question
: Which sensors does surya carry, where, and is in-call proximity a real sensor?

Found
: All on the audio DSP's sensor core (no SLPI on SM7150), none on a bus Linux drives: the motion chip (accelerometer+gyroscope; one of bmi220, bmi26x, icm4x6xx, lsm6dso, probed by the DSP - the wiki names BMI220) on SPI instance 3; magnetometer AK09918 (ak0991x) on I2C 1 at 0x0c; adux1050, a capacitive SAR sensor for radio power, on I2C 1 at 0x2c (not the call proximity); Sensortek stk3a5x ambient light + infrared proximity on I2C 5 at 0x46, polled, near/far 12000/10000, one calibration value differing by panel (huaxing 2.0, tianma 1.0, chosen on Android by ro.boot.lcmtype through an apps-side get_property hexagonrpcd does not implement; the pre-parsed registry already holds stk3a5x). In-call proximity is that physical IR sensor: surya's tree has none of the ultrasound parts its sibling sweet carries (elliptic, mius, ro.vendor.audio.us), so the microphones and earpiece are not involved. The phone runs libssc 0.4.3 with ssccli, iio-sensor-proxy 3.9 with ssc support, and its udev tags fastrpc-adsp ssc-light, ssc-compass, ssc-accel, ssc-proximity; iio-sensor-proxy starts and waits ('registry sensor unavailable'). The suite's motion-and-light counted IIO devices only, so it could never pass through the sensor core.

Sources
: lineage-surya-tree,firmware-xiaomi-surya,wiki-surya-ssc-2024,iio-sensor-proxy-409,libssc

About
: sensors


<a id="sensors-family-state"></a>
### sensors-family-state

Date
: 2026-11-17

Brief
: How far have SSC sensors got on SM7150 and its siblings on mainline, and what stopped them?

Question
: How far have SSC sensors got on SM7150 and its siblings on mainline, and what stopped them?

Found
: surya: reported working once (wiki 'SSC works', 2024-03-11, mainline 6.7.4, hexagonrpcd 0.3.x, setup unwritten), never re-checked; firmware-xiaomi-surya's registry is Android's own (mtimes 1230768000). davinci (SM7150): rarely works on v26.06, iio-sensor-proxy at 100% CPU (#4674), the audio failure loop from ADSP crashes (#3871); a fix serving the real persist (!8203) was closed unmerged. tucana works (mount matrix fixed); sweet light and accel, its proximity is ultrasonic; sunfish (Pixel 4a) does not. miatoll (SM7125, ADSP only like surya) works with a registry rebuilt on Linux (sns_reg_config 1720791834). Fairphone 4 (SM7225) works. Upstream: no hexagonrpcd release writes (v0.5.0, 2026-08, none); write support exists out of tree (#27 withdrawn, a -S state dir on SG6275P, a 700-line patch on X1P42100) and the maintainers have not settled where writes go. Other routes: Linux driving the sensor chips on the SSC buses fights the DSP for them (X1E) and needs drivers stk3a5x lacks; Ubuntu Touch on surya has sensors through Android's vendor kernel (Halium).

Sources
: wiki-surya-ssc-2024,pmaports-4674,pmaports-8203,pmaports-5941-miatoll,hexagonrpc-19,hexagonrpc-27,hexagonrpc-29,lkml-ssc-qup-from-apps,firmware-xiaomi-surya

About
: sensors


<a id="sensors-across-suspend"></a>
### sensors-across-suspend

Date
: 2026-11-17

Brief
: Can the sensors helper stay attached across suspend, and what brings it back after?

Question
: Can the sensors helper stay attached across suspend, and what brings it back after?

Found
: postmarketOS stops sensorspd and rootpd before suspend (the units Conflicts=suspend.target; !5400 on the Pixel 3a, carried to systemd in !7303) and nothing restarts them: Restart=always does not fire on a conflict stop, by design - the helper is thought needed only while the DSP asks for its registry, and libssc talks QMI to the sensor service, not through hexagonrpcd. So after a first suspend on surya the sensors would have no helper; whether they keep working without it is unmeasured. One data point (SG6275P, #19) has a sensors helper with a writable registry surviving a 15 s rtcwake. surya's rootpd crash on suspend (24 of 24) is a separate helper; rootpd stays masked. No kernel fastrpc fix for suspend was found in 2025-2026; Qualcomm said in 2026-04 that a daemon attaching to a PD crashes the privileged PD and is being investigated.

Sources
: pmaports-sargo-suspend,hexagonrpc-19

About
: sensors


<a id="sensors-how-it-stands"></a>
### sensors-how-it-stands

Date
: 2026-11-17

Brief
: The sensor hub on surya: how it stands, what was tried, what never to do again

Question
: The sensor hub on surya: how it stands, what was tried, what never to do again

Found
: 2026-11-17 (research-sensor-hub): broken by our own mask - hexagonrpcd-adsp-sensorspd and -rootpd masked in surya-lab device.toml; iio-sensor-proxy runs and waits for the registry. Way decided: the registry kept current (decision 2026-11-17-sensors-registry-kept-current); queue sensors-and-the-mask (10, first), sensors-without-crash (11), sensors-proximity-in-calls (12), sensors-registry-writes (13, fallback only), sleep-fastrpc-helpers (4) for suspend, sensors-upstream (no phone). Dead ends: swapping registries (packaged, or the phone's own persist with the marker beside it) - hexagonrpcd cannot serve the marker, so those trials changed nothing (2026-11-09, surya-lab adsp/registry-trial.sh, which counts crashes and can take the probe). Tools on the phone: ssccli --sensor proximity|light|accelerometer|magnetometer, monitor-sensor, busctl on net.hadess.SensorProxy. Never: unmask rootpd (the DSP dies at every suspend attempt); leave sensorspd crash-looping - each crash restarts the DSP that carries the microphones and calls; read /sys/kernel/debug/gpio or the LPI pinctrl at 62b40000 - the sensor core's pins are there. The sensor chips are not on any bus Linux drives.

Sources
: hexagonrpc-source,firmware-xiaomi-surya

About
: sensors


<a id="2026-11-17-surya-first-s2idle-cycle"></a>
### 2026-11-17-surya-first-s2idle-cycle

Date
: 2026-11-17

Brief
: Does surya's SoC reach its sleep floor in one measured s2idle on the kept kernel 7.1.0-sm7150-calls+?

Question
: Does surya's SoC reach its sleep floor in one measured s2idle on the kept kernel 7.1.0-sm7150-calls+?

Found
: No. One 60 s cycle by hand (USB gadget let go via soft_connect, rtcwake -m freeze -s 60, run as a transient systemd unit so it survives the link dropping; nohup in the ssh session is killed on exit). The phone slept the whole time: the pm8xxx_rtc_alarm interrupt fired once and suspend_stats success went 0 to 1, fail 0. The 2.4 s between the kernel log's suspend entry and exit, and between date readings, is only the clocks not counting sleep (monotonic and wall time stand still in s2idle here) - read the sleep from the RTC, not from date or dmesg. qcom_stats: cxsd 0, aosd 0, ddr 0 before and after; adsp never counted a sleep, cdsp 58, modem +7. Cluster domain: S1 usage 9417 to 9482 across the run, S2 (the deepest state) never entered. The suite's soc-sleeps now says fail: suspended, yet the SoC never reached its lowest state: cxsd 0, aosd 0; suspends this boot: 1; processors never asleep: adsp; wake locks: devlab-usb (devlab-health 20261117-115521). No hands needed: the phone woke by itself on the RTC alarm and came back over USB. Careful: reading /sys/power/wakeup_count blocks while a wakeup event is held (the lab's devlab-usb wake lock) - never read it without a timeout.

Sources
: devlab suite run 20261117-115521; /var/tmp/sleep-cycle/before and after on the phone

About
: deep-sleep


<a id="2026-11-17-surya-s2idle-wakes-at-once"></a>
### 2026-11-17-surya-s2idle-wakes-at-once

Date
: 2026-11-17

Brief
: surya's suspend ends at once: the serial's IRQ 157 (a storm, wake-armed) wakes s2idle; Bluetooth dies after it

Question
: Why does surya's s2idle end after about 2 s instead of 60, and what does the first measured cycle show?

Found
: Five cycles by hand (kept kernel 7.1.0-sm7150-calls+, one with the cluster parameters of surya's own firmware tables in the device tree) all end early: the RTC advanced a few seconds only, the suspend core goes from dpm_suspend_noirq end to dpm_resume_noirq begin in microseconds and the CPUs never enter s2idle's idle loop. A function trace names the wake: s2idle_wake <- pm_system_irq_wakeup <- irq_pm_handle_wakeup, during suspend_device_irqs, no wakeup source involved. The interrupt is IRQ 157, qcom_geni_serial_isr (the serial at 88c000, wake-enabled, count 200579 ten minutes after boot): the kernel logs 'irq 157: nobody cared' and disables it. So the cluster sleep parameters and the audio DSP cannot be judged yet: the SoC has not been let sleep once. Also seen: a suspend leaves Bluetooth hci0 dead (command tx timeout, Reading QCA version information failed -110) and pm_suspend hangs in hci_resume_dev for minutes - a reboot was needed. The soc-sleeps check says fail (suspends 1, cxsd 0, aosd 0, adsp never asleep). The earlier note that the phone slept the full 60 s was wrong: it read the RTC alarm interrupt count, which fires awake too.

Sources
: /var/tmp/sleep-cycle on the phone; devlab suite run 20261117-115521

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17/

Supersedes
: 2026-11-17-surya-first-s2idle-cycle


<a id="2026-11-17-surya-s2idle-bt-blocked-hang"></a>
### 2026-11-17-surya-s2idle-bt-blocked-hang

Date
: 2026-11-17

Brief
: IRQ 157 is the Bluetooth UART; with it blocked, a timed s2idle cycle hung the phone hard (no way back on USB).

Question
: What holds IRQ 157 up in surya's s2idle, and what does a timed cycle do once Bluetooth is blocked?

Found
: IRQ 157 is the Bluetooth UART: GICv3 hwirq 636 = serial@88c000 (interrupts 0x25c), with hci0 UP RUNNING on it (TX 444 KB, 1847 commands); the console UART ttyMSM0 is a88000, a different device with no wakeup attribute. With bluetooth rfkill-blocked, one timed cycle (soft_connect 0, rtcwake -m freeze -s 60, run as transient unit cycle1) did NOT return: the phone showed the pmOS initramfs gadget (18d1:d001) with no network until the author force-rebooted it (vol-down+power). The previous boot's journal ends at 12:37:25, the cycle script and its log are not on disk, suspend_stats this boot 0/0: so the phone went down hard right at suspend entry, losing the last seconds, and its wake path (the PMIC RTC reads 1970, epoch 1280063 s) did not bring it back. Not known yet: whether the hang is the RTC alarm not waking s2idle, a crash entering s2idle with the audio DSP up, or a reset; and whether the IRQ-157 wake was cured. Health after reboot: healthy, 36 pass, 0 fail. Next try needs a way back not depending on USB networking: a hardware watchdog or timed reboot, the RTC set first, a log written to a place that survives (sync, pstore/ramoops or a serial console).

About
: deep-sleep


<a id="2026-11-17-surya-way-back-inventory"></a>
### 2026-11-17-surya-way-back-inventory

Date
: 2026-11-17

Brief
: surya has the qcom_wdt watchdog, 4 MiB ramoops and a PMIC RTC (1970); the stock watchdog is stopped in late suspend, so no way back covers a hang inside s2idle

Question
: What does surya have, and what do mainline and others do, for a way back from a suspend that may not return?

Found
: On the phone: qcom_wdt (17c10000.watchdog) with /dev/watchdog0, ramoops 4 MiB reserved at 0x9d800000 with pstore (console 1 MiB), the PMIC RTC reading 1970 and settable with hwclock -w -u; the kernel has no suspend timeout of its own (no PM_DEBUG, hung-task, DPM watchdog). Mainline qcom-wdt.c registers late system sleep ops that STOP an active watchdog in suspend and start it on resume: so a hang before the late phase is covered by a watchdog, one inside s2idle is not. A module with that stop made optional (one parameter, no other change) builds for the running kernel (no MODVERSIONS; vermagic equals uname -r) and loads without a kernel rebuild or reboot-to-test; a reboot undoes it. The RTC alarm cannot be the way back: if the RTC wake does not reach the GIC out of s2idle the phone sleeps for good, which looks the same as a hang. A bite resets the SoC; whether it reaches a normal boot and whether ramoops survives it is what the dry run measures.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17-way-back/


<a id="2026-11-17-way-back-measured"></a>
### 2026-11-17-way-back-measured

Date
: 2026-11-17

Brief
: A 30 s watchdog fuse resets an idle or hung surya and it boots by itself; the BT-blocked s2idle hang reproduced at once (no log); pstore does not survive the reset

Question
: Does the watchdog way back work (idle, through a suspend entry, in the hanging cycle), and what log survives?

Found
: Yes. Idle: reset in 31 s, phone back in ~1.5 min with no hands. Probe (Bluetooth on, s2idle 3 s): the patched qcom_wdt kept counting through the suspend and bit 31 s after arming. The cycle with Bluetooth blocked and a 15 s sleep hung again right at suspend entry (the journal ends at the cycle marker, no PM: suspend entry line, suspend_stats 0/0) and the watchdog reset the phone 30 s after arming, back in under a minute more, no hands. The qcom watchdog counts 32 s at most (BusyBox -T 50 is EINVAL; the default 30 s holds), so a cycle's sleep is at most 15 s. pstore/ramoops stayed empty after every reset (the reset does not keep it); the persistent journal, synced before the arm, is the log that survives up to the last second before the hang. The PMIC RTC cannot be set.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17-way-back/


<a id="2026-11-17-qca-uart-wake-across-suspend"></a>
### 2026-11-17-qca-uart-wake-across-suspend

Date
: 2026-11-17

Brief
: The suspend wake is irq 158 (GPIO 41, the UART RX line, the serial's dedicated wake irq), not 157; the serial's power/wakeup is its mainline switch

Question
: What ends surya's s2idle at once with Bluetooth up, and what do mainline and others do for a qca UART Bluetooth across suspend?

Found
: Measured 2026-11-17 on 7.1.0-sm7150-calls+ with ftrace and a kprobe on pm_system_irq_wakeup (suspend-wake-arm-trace.sh in the material): s2idle was ended by irq 158 ('88c000.serial:wakeup', msmgpio 41, edge), armed by dev_pm_arm_wake_irq in the late phase because the platform device 88c000.serial has power/wakeup enabled (qcom_geni_serial sets device_init_wakeup and dev_pm_set_dedicated_wake_irq when the DT gives a second interrupt: the RX pin). The main irq 157 (GIC 636) fires 6 times at the end of qca_suspend, which waits up to 2 s for the chip's sleep indication (hci_qca.c); no 'nobody cared' appeared in these tries. Mainline source read (torvalds/linux master): uart_suspend_port keeps the irq wake only if the tty device serial0 may wakeup (here disabled); hci_qca qca_wakeup() returns device_may_wakeup of the serdev controller and the Bluetooth core then arms a passive scan for suspend, so an RX edge from the chip is a wake by design; the switch is the serial's power/wakeup, a plain sysfs file. With it off for a cycle, s2idle ends by the RTC alarm (RTC counted 7 s for 5 asked, 7 s for 5, 17 s for 15) with hci0 up and scanning after. Not read this time: what postmarketOS ships for qca Bluetooth across suspend (only the earlier note of its hook stopping Bluetooth for the Pixel 3a FastRPC crash). The earlier hang on resume was seen with Bluetooth blocked; not reproduced with it unblocked and wakeup off.

Sources
: https://github.com/torvalds/linux/blob/master/drivers/tty/serial/qcom_geni_serial.c; https://github.com/torvalds/linux/blob/master/drivers/tty/serial/serial_core.c; https://github.com/torvalds/linux/blob/master/drivers/bluetooth/hci_qca.c

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17/


<a id="dropping-the-lpass-macros-hw-votes-at-runtime"></a>
### dropping-the-lpass-macros-hw-votes-at-runtime

Date
: 2026-11-17

Brief
: Dropping the LPASS macros' hw votes at runtime suspend does not wake the audio DSP's sleep: adsp stays 0, with or without it

Question
: Which LPASS vote keeps the audio DSP from sleeping with no stream open?

Found
: Not the macros' macro/dcodec votes alone: with them released at runtime suspend (patch kept in the material, upstream-aligned) a quiet cycle 15 bt-on still counts adsp 0, cxsd 0, aosd 0; stopping the voice, sensors and sound-server services changes nothing; the kept kernel has no stay_awake. Linux itself holds CX through the two active UARTs. Not known yet: what the DSP waits for (its own firmware, sensors PD, a vote by another subsystem).

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17/


<a id="2026-11-17-adsp-stopped-cx-aosd-ddr-stay-0"></a>
### 2026-11-17-adsp-stopped-cx-aosd-ddr-stay-0

Date
: 2026-11-17

Brief
: With the audio DSP stopped - or all three DSPs - a measured cycle still counts cxsd 0, aosd 0, ddr 0: the audio DSP is not what holds the SoC

Question
: Which vote or clock keeps the audio DSP awake, and is the audio DSP what stops CX, AOSS and DDR from sleeping?

Found
: Measured 2026-11-17 on the kept kernel (7.1.0-sm7150-calls+, patched qcom_wdt), cycle 15 bt-on, as systemd-run units, nothing polled during a cycle.
(1) The DSP side, read awake: adsp, cdsp and modem remoteprocs running; qcom_stats adsp 0 (cdsp 56, modem 1798 counted): the three share one reader, so the layout is right for the subsystems; whether the ADSP firmware fills its own sleep-stats entry at all is not known yet. The only LPASS clocks enabled: LPASS_HW_MACRO (rx, tx macros and codec), TX_CORE_MCLK/NPL (rx, tx macros), fsgen - the macros' own clocks; the previous keeper's vote release did not change adsp.
(2) Others, read awake: genpd cx on at performance 256 with the two UARTs (88c000 Bluetooth, a88000) as devices; mx on 256; usb30_prim_gdsc on (USB gadget, the lab's link: qns_llcc/ebi avg 240000 peak 700000 are the USB's vote, cut by the cycle's gadget disconnect); ufs_phy_gdsc on; interconnect: only USB and the UARTs vote with bandwidth, the CPUs 8.7 GB/s peak; the PSCI cluster domain has states S0 (6 ms residency), S1 (8.5 ms) and S2 (9.8 ms): S2 entered once during the one cycle of that boot (s2idle count 1), so the cluster reached its deepest state.
(3) Floor test 1: adsp stopped for the cycle (offline, no LPASS clock left, no APR devices; the teardown logged a clk_unregister warning from tx_macro, harmless): cxsd 0, aosd 0, ddr 0 after. Floor test 2: adsp, cdsp and modem all offline: cxsd 0, aosd 0, ddr 0 after. Started again after: all three running; the sound card needed a clean reboot, then the suite: 35 pass, 0 fail.
Meaning: the audio DSP is not the (only) thing keeping CX, AOSS and DDR up: with no DSP running at all they still do not count. The cause is on the Apps side or in AOSS/RPMh: the sleep set (rpmh flush at cluster power-off), the cluster's PSCI state parameter (sleep-cluster-params), the remaining CX vote of the two UARTs, or WLAN/UFS. Not known yet: which; this kernel has no RPMh trace points (events: clk, regulator, interconnect, power/psci_domain_idle_enter only).
Not measured: a cycle with the UARTs closed; the PSCI state taken at the suspend; the live rpmh sleep-set contents.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17-adsp-floor/


<a id="2026-11-17-cluster-params-clean-yet-no-collapse"></a>
### 2026-11-17-cluster-params-clean-yet-no-collapse

Date
: 2026-11-17

Brief
: On the cluster-params dtb the cluster entered 0x4100c244 for a real 15 s s2idle, RPMh CX/MX at 0 and the sleep set clean but SH0 x=1,y=3; cxsd, aosd, ddr still 0

Question
: With surya's own cluster sleep parameters booted, does a timed cycle collapse CX/AOSS/DDR, and if not what is held?

Found
: See notes.md: cluster S2 used (genpd idle_states), wake by the RTC alarm after 15 s (trace clock stops in s2idle), CX/MX active votes 0, sleep set all zero except SH0 (x=1,y=3), stats cxsd/aosd/ddr 0 in 8 cycles. Cause not found in genpd, clk, icc or rpmh traces; candidates untested: SH0 owner, qcom_aoss prevent_* knobs, XO/VRM votes, USB gadget, display RSC.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17-cluster-params/


<a id="2026-11-17-floor-research"></a>
### 2026-11-17-floor-research

Date
: 2026-11-17

Brief
: Nobody shows a phone-class SM7150/8150/845 reaching cxsd/aosd on mainline; surya's DSP floor tests were stops not never-started, holders' clocks never read; six ranked holders

Question
: Why do cxsd, aosd and ddr never count on surya after a real s2idle, and what is the way to the SoC floor?

Found
: See the material. Counters are the SoC's own (rpmh-stats; no client-votes field on this layout), so they are valid but name no culprit. It can be done on mainline s2idle: Acer Aspire 1 (sc7180, OSI) counts all three; X1E s2idle reaches 99.9% after subtracting icc-bwmon, PCIe, LPASS macro and console votes (AOSD only with the CDSP running); sm8250 RP5 stays 0/0 with camcc and DSI clock votes and the ADSP up. No system-level mode is missing: surya's cluster state equals downstream's and sm8150's, apps_rsc matches sc7180. Surya's weak points: the floor tests stopped DSPs that had run (their RPMh votes may stay latched) instead of never starting them; clk_summary was never captured (files empty) and the kernel command line (clk_ignore_unused?) is unrecorded; tag-7 icc votes and the a88000 serial vote through suspend (SH0 x=1,y=3). Ranked: DSP latched votes, unclaimed bootloader clocks, peripheral votes (USB/UFS/WLAN/UARTs), SH0 owner, AOSS prevent knobs, counter validity.

Sources
: floor-travkin-aspire1,floor-x1e-s2idle,floor-rp5-sm8250,floor-sleep-stats-v12,floor-osi-s2idle-rfc,floor-floral-pm,floor-oneplus6-stats

About
: deep-sleep

Material
: research/deep-sleep/2026-11-17-floor-research/


<a id="2026-11-17-sensorspd-probe-still-writes"></a>
### 2026-11-17-sensorspd-probe-still-writes

Date
: 2026-11-17

Brief
: Registry probe on the kept kernel: configs at mtime 1230768000, sensorspd alone unmasked - the DSP still writes (temp.json, sns_reg_version) and crashed 7 times in 150 s

Question
: Does the ADSP still write the registry once the 46 sensor configs match its record (sensors-and-the-mask, one boot, kept kernel 7.1.0-sm7150-calls+)?

Found
: Yes. With touch -d @1230768000 on the configs and sensorspd unmasked and started, hexagonrpcd logged ~70 times each 'Tried to open .../registry/../temp.json for writing' and '.../sns_reg_version for writing' (no such file), 'Could not read from directory: Bad file descriptor'; the DSP asserted SNS_REG_INIT sns_registry_sensor.c:94 (SNS_RC_SUCCESS == rc) and crashed 7 times in about 25 s of the 150 s (remoteproc crash #1-#7), then 'Handover signaled, but it already happened' every second; ssccli: QRTR node was removed from the bus. After stop, the audio card stayed gone: only a reboot restored it (health 35 pass 0 fail after). Mask and mtimes put back; nothing kept. So the rule in the item applies: the way turns to sensors-registry-writes. Note: count crashes by remoteproc 'crash detected in adsp' lines, not by awk on dmesg timestamps (the probe's own count read 0).

Sources
: hexagonrpc-19,hexagonrpc-27,hexagonrpc-29

About
: sensors


<a id="2026-11-17-sh0-and-aop-research"></a>
### 2026-11-17-sh0-and-aop-research

Date
: 2026-11-17

Brief
: SH0 is a keepalive LLCC BCM; its sleep residual is a TAG_ALWAYS consumer (QUP/uart8), not a latch; AOP QMP wiring equals sm8150, no-ack unexplained

Question
: What is SH0 x=1,y=3, who votes it, what do SDM845/SM8150/SC7180 do, and why does the AOP not ack QMP?

Found
: SH0 is not a holder someone took; it is a keepalive BCM. In mainline sm7150.c, bcm_sh0 is "SH0", keepalive, node qns_llcc, identical to sdm845, sm8150 and sc7180 (the sc7180 Acer Aspire 1 reaches cxsd/aosd/ddr counts with the same definition). bcm-voter.c forces keepalive BCMs to x=y=1 (or enable_mask) only in the AMC and WAKE buckets. The SLEEP bucket is aggregated from consumers' tags only, so a sleep-set SH0 x=1,y=3 means a consumer whose tag includes SLEEP (QCOM_ICC_TAG_ALWAYS = AMC|WAKE|SLEEP) has a path through qns_llcc with a tiny bandwidth. In sm7150.dtsi the candidates are the QUP nodes, which use TAG_ALWAYS interconnects (one serial toward gem_noc SLAVE_LLCC, near line 1259), the crypto engine (ALWAYS to EBI, line 460), and uart8 serial@a88000 (the debug UART), which the recorded cycles show at avg 1 peak 1 across suspend. The owner is a DT tag on a consumer, not a firmware latch.
Whether the SH0 sleep vote blocks aosd is NOT known yet: no source shows the sleep-set contents of the Aspire 1 or any SM7150-class phone; SH0 is only the sole non-zero sleep entry on surya, which makes it the cheapest subtraction.
QMP: the aoss_qmp node (c300000, spi 389, mboxes apss_shared 0, apss_shared at 17c00000) is identical to sm8150 and sc7180, so the wiring in the tree is not the difference. Open succeeds, every send times out: the AOP does not clear the length word after the kick; qmp_send gives no other signal. Downstream wiring (irq-reg-base 17c0000c, mask 1) could not be confirmed from a source this session - not known yet. QMP matters only for the aoss prevent knobs (cx_mol, ddr_mol; hypothesis 5, unlikely) and is not on the path to the SH0 owner.
Read from the tree at kernel-rc3; nothing on the phone was touched.

Sources
: sh0-bcm-voter-c,sh0-sm7150-icc,aoss-qmp-patchwork,floor-travkin-aspire1

About
: deep-sleep


<a id="2026-11-17-pr27-registry-try"></a>
### 2026-11-17-pr27-registry-try

Date
: 2026-11-17

Brief
: PR #27 hexagonrpcd on surya: DSP writes /../sns_reg_version (outside any mapped dir), PR answers ENOSYS; ADSP dropped, reboot twice

Question
: Does hexagonrpcd of PR #27 (40e5041), run over a writable state copy of the registry, stop the DSP's registry write crash on surya?

Found
: No, not as built. Built 40e5041 for the phone (static aarch64 by hand: no meson on the lab; sha256 c4557f04...), seeded a state root with sensors/persist/registry as a copy of the package registry (the layout build_persist_dir maps), one try as a transient unit, sensorspd attach. The DSP asked for /vendor/etc/sensors/sns_reg_config (not found; our tree has it under sensors/config) and for /../sns_reg_version, first read then write: the path is outside every mapped directory and the PR answers 'Function not implemented' on the write; then 'Could not fetch next FastRPC message: Broken pipe' within a second - the ADSP dropped and the audio card went. Nothing was written to the state copy. One reboot did not bring the DSP back (no apr services); the second did (35 pass, 0 fail). So a writable registry directory is not enough: sns_reg_version has to be served as a file at the path the DSP uses, and sns_reg_config found. Next try: serve /../sns_reg_version (virtual file at root, writable in the state copy) and map sns_reg_config; one try per boot, expect two reboots to recover after a crash.

Sources
: hexagonrpc-27,hexagonrpc-19

About
: sensors


<a id="2026-11-17-sh0-not-uart8"></a>
### 2026-11-17-sh0-not-uart8

Date
: 2026-11-17

Brief
: SH0 x=1,y=3 (0x5003c data 0x60004003) stays in the suspend sleep flush with uart8 disabled: uart8 is not its owner; the GENI driver forces tag ALWAYS on every QUP path

Question
: Does the debug UART (uart8, a88000) hold the SH0 sleep vote?

Found
: Read-only: icc_summary on the kept kernel lists non-zero bw only for usb, a88000 (1), 88c000 BT (2, 3200 aggre1), cpus. Try 1: dtb with uart8 interconnect tags 7->3 (ACTIVE_ONLY): the kernel summary still shows tag 7 - qcom-geni-se sets ALWAYS on its paths whatever the DT says, so tags in the DT cannot subtract a QUP vote. Try 2: dtb with serial@a88000 disabled; booted (health showed audio failures on that boot only; the next normal boot is healthy). cycle 15 bt-on, rpmh trace: the suspend-time sleep flush (tcs 2 [sleep], 6 cmds) at 153.75 reads addr 0x5003c data 0x60004003 = SH0 x=1,y=3 unchanged; cxsd/aosd/ddr 0 -> 0. So uart8 is not the owner, and DT tag changes are the wrong tool for the QUP consumers. Next suspects: the BT UART 88c000 (in use in bt-on), other QUP/crypto always-consumers by driver unbind, or SH0 not coming from an icc consumer at all.

About
: deep-sleep


<a id="2026-11-17-sh0-bt-blocked-cycle-resets"></a>
### 2026-11-17-sh0-bt-blocked-cycle-resets

Date
: 2026-11-17

Brief
: cycle 15 with Bluetooth blocked does not return: the phone reset, no reading; icc bw is 0 on every QUP/UFS/MMC path, so SH0 looks by-design

Question
: Does blocking Bluetooth (88c000 quiet) drop the SH0 sleep vote?

Found
: On the kept kernel, way-back.sh enable then cycle 15 (BT blocked): the journal ends at 'cycle: sleep 15 s, fuse 30 s' and the phone came back after a reset (uptime 1 min, no pstore record), so the watchdog fired and no counters were read. icc_summary before the cycle: only usb (240000) and cpus carry bw on llcc/ebi; ufshc, i2c, spi, mmc, scm paths carry tag 7 at bw 0. So there is no consumer with bandwidth to subtract; SH0 x=1,y=3 may be by design and the holder elsewhere (clocks, GDSCs, counter validity). Wi-Fi after the reset stayed down: the saved SSID is not in range (the lab AP shows another name) - an environment change, not the cycle.

About
: deep-sleep


<a id="2026-11-17-floor-research-validity"></a>
### 2026-11-17-floor-research-validity

Date
: 2026-11-17

Brief
: Counters look valid; SH0 is not shown to block (awake icc read is not the flush moment); the unread facts are the RSC flush, last-CPU idle state and IRQ rate at entry

Question
: Is SH0 x=1,y=3 the blocker at all - counter validity, clocks/GDSC, late-suspend state?

Found
: Question 1, counter validity: the counters are very probably valid. qcom_stats creates its files by reading each record's name word out of the message RAM (qcom_stats.c), and surya has aosd, cxsd and ddr: three names read, not assumed. ddr_stats also passed its magic key, and its frequency rows move while the LPM rows stay 0 (research floor-holders), so the block is live and the layout is the one sc7180 uses, where the Acer Aspire 1 counts. adsp 0 and empty apss/display/gpu are SMEM entries this firmware does not fill; they are not the SoC counters. Not found anywhere: an Android reading of these counters on SM7150 (no source, none observed). Only an independent measure can make the last doubt certain: standby current (sleep-standby-current).

Question 2, is SH0 x=1,y=3 the blocker: not shown, and the reading rests on a mix-up that is worth fixing. bcm-voter.c forces keepalive BCMs only in the AMC and WAKE buckets, so a SLEEP-bucket x=1,y=3 means some request with a SLEEP-bearing tag (ALWAYS = 7) had non-zero bandwidth at the flush. The awake icc summary is not that moment: the only large vote there is USB (240000 = USB_MEMORY_AVG_HS_BW in dwc3-qcom.c, tag 7) and dwc3_qcom_suspend sets it to 0 before the last CPU flushes; the peak is cpu0/cpu6 at tag 3 (AMC|WAKE, not SLEEP). So the vote that makes x=1,y=3 is one nobody has seen being made: not USB as a floor holder (UDC unbound: counters 0 -> 0; whether SH0 changed was not read), not uart8, not the cpufreq votes by tag. Two readings remain and they cannot be told apart by subtracting: (a) the flush the log shows is stale or not the last one, i.e. the sleep set is not what the AOP sees at entry; (b) SH0 is harmless and something else blocks. So SH0 is demoted from "the blocker" to "one unexplained entry"; no more owner-hunting by tag until the entry is read.

What is the blocker then: the three observations nobody has taken at the entry itself. (1) Is the RSC flush invoked on the last CPU and what does it write (tracepoints rpmh_send_msg state=sleep; rpmh_rsc_cpu_pm_callback flushes at CPU_PM_ENTER of the last online CPU). (2) What the last CPU's idle state is (power:cpu_idle with the PSCI state, per-CPU cpuidle usage/time deltas): a cycle can "take" the cluster state once and still wake every few ms. (3) Whether anything wakes the CPUs during the 15 s: /proc/interrupts delta. This last one is what the nearest measured sibling found: on the Odin 2 (SM8550) suspend succeeded, counters read 0, and the cause was an SD controller firing ~30 irq/s through the whole suspend plus a USB PHY vote and CPU0 idle disabled (armada#274). The Qualcomm guide's own order for "aosd count zero" is also: display off, USB disconnected, suspend success count, then wake locks. Surya has never had its interrupt rate read across a cycle; devlab-usb is also a wakeup source active the whole time (research floor-holders).

Question 3, what a late-suspend dump should read: per-CPU cpuidle state usage/time before and after; the cluster genpd idle_states usage (taken, rejected) and the time spent; the sleep-set commands written (trace rpmh); /proc/interrupts delta; wakeup_sources; suspend_stats; qcom_stats of all nodes before and after (including each subsystem's last-entered time). All of it is tracefs/procfs/debugfs: no kernel build is needed, so floor-suspend-late-dump (a debug kernel) is not first.
Also AOP QMP: the AOP does process RSC commands (regulators, rpmhpd and icc work), so it is alive; QMP is a separate channel and, as found, off the path.
Sources read, not run on the phone; nothing on the phone was touched.

Sources
: qcom-stats-c,qcom-debug-high-sleep-current,armada-odin2-s2idle-274,rpmh-timeout-debug-v4,dwc3-qcom-c,sh0-bcm-voter-c,floor-travkin-aspire1

About
: deep-sleep


<a id="2026-11-17-floor-entry-trace"></a>
### 2026-11-17-floor-entry-trace

Date
: 2026-11-17

Brief
: Entry read: sleep set flushed by last CPU 7 just before cluster-sleep-2 (0x4100b244); only wake IRQ is the RTC alarm; not an IRQ storm

Question
: At the s2idle entry, is the RSC sleep set flushed after the last CPU, which idle state does the last CPU take, and how noisy are the interrupts?

Found
: One way-back.sh cycle 15 bt-on (BT left on, its UART wake off), tracing rpmh, cpu_idle, psci_domain_idle, suspend_resume, with before/after snapshots; the phone returned, RTC asleep 17 s. (1) After the other seven CPUs entered 0x40000004 (cpu-sleep-x-1, s2idle=yes), cpu7 wrote in one instant the wake set (tcs 5) and the sleep set (tcs 2: 0x50000=0x40000000, 0x50028=0, 0x5003c=0x60004003 (SH0 x=1,y=3), 0x50088=0, 0x50084=0x40000000, 0x5000c=0x40000000) and then entered psci_domain_idle 0x4100b244 = the DT's deepest cluster-sleep-2 (awake idle only uses 0x41001244, cluster-sleep-1): the flush is in order and the deepest state is requested. (2) The last CPU is cpu7 in 0x4100b244. (3) Between that entry and the wake the trace holds no event at all; the only interrupt counted for the sleep is pm8xxx_rtc_alarm (+1, cpu2, the first CPU out); every other delta (arch_timer, IPIs, apps_rsc, ufshcd, WLAN_CE) is the awake time around it. After: cxsd, aosd, ddr, adsp still 0; cdsp and modem counters move; the cluster genpd S2idle column stays 0 though S1 usage rose 402 to 483 awake. Not known yet: why the S2idle column is 0, what the AOP does on seeing this flush, which master holds the floor. Trace-clock time stops in suspend, so event times inside the window are not sleep time.

Sources
: devlab phone root on 2026-11-17: /var/tmp/entry-trace.sh (a read-only tracefs/debugfs wrapper over way-back.sh cycle 15 bt-on); output /var/tmp/et2 on the phone

About
: deep-sleep


<a id="2026-11-17-floor-aop-view-and-standby"></a>
### 2026-11-17-floor-aop-view-and-standby

Date
: 2026-11-17

Brief
: The AOP's view is not readable from Linux; the flush is sound; peers on near-mainline never read the counters as good either, so standby current, not aosd, is the arbiter

Question
: Does the AOP receive the RSC sleep flush, why is the cluster genpd S2idle column 0, and is the SoC perhaps already asleep - how does standby current arbitrate, and what is Android's to match?

Found
: (1) Does the AOP get the flush. The entry trace already shows the Apps RSC writes wake and sleep sets in one instant on the last CPU and then requests the deepest cluster state (0x4100b244), so Linux's half is done in order. The AOP's half is not observable from Linux: the only outputs are the counters it fills (aosd, cxsd, ddr in the message RAM) and the rails. Nothing in mainline reads an AOP log. What the AOP needs for cxsd is every master's sleep vote on CX gone (Apps, modem, adsp, cdsp, display, WLAN BB), not only Apps'. A peer found exactly that kind of cause: on SM7325 a WLAN BB vote prevented CX power collapse (CXPC) and, once removed, "HLOS and DDR votes remain" (pmaports#4846, 2026-11-16); on SM8550 an SD-controller IRQ storm and a USB PHY vote did (armada#274). So the entry is not the open question any more; the other masters' votes and the wakeups are.

(2) Why the cluster genpd S2idle column stays 0. From core.c: usage_s2idle is incremented only in genpd_sync_power_off, after the domain's governor (pm_domain_cpu_gov, set by cpuidle-psci-domain only when the domain has idle states) approved the power-down, and that function returns early unless every device attached to the cluster domain has been suspended (suspended_count == device_count) and every child CPU domain is off. s2idle reaches it through dev_pm_genpd_suspend, not runtime PM. The trace shows the cluster bits in the PSCI state (0x4100b244), so the cluster power-off callback did run; then either the counter is read from the wrong row/domain, or the state composed is from a path that did not count. Both are cheap to tell apart and are not known yet: read idle_states of every power-domain-* after one cycle (all rows, all columns) and the psci_domain_idle_enter trace's s2idle flag.

(3) Is the SoC asleep already, and the arbiter. The peer record says the counters are not the whole picture: motorola-dubai (SM7325) reads S2 for ~1 ms, and the author of the qclaptops tree removed WLAN BB, touch, audio and regulator holders with "idle drain lowered by 0.00000 W". Standby current moved only with: USB runtime PM allowed (0.196 -> 0.180 W), the camera VCM and always-on audio regulators released, modem off. The same report measures current_now: near-mainline 152 mA (later 60 mA, 0.2-0.3 W), the same-era Droidian downstream kernel on xiaomi-miatoll (SM6250) 9 mA. So a number exists to match: about 9 mA average with screen off on a Snapdragon 6/7-series phone running the vendor kernel. Android's own number on surya is not known yet: nobody has measured it, and the public sources give no standby current (android-reference).

(4) Cheaper tools than the AOP: regulator_summary (what rails stay on, with users), pm_genpd_summary, qcom_stats, and current_now / charge_counter. Android's value is the end, regulators the where.

Sources
: pmaports-4846-dubai-idle,genpd-core-c,cpuidle-psci-c,floor-travkin-aspire1,armada-odin2-s2idle-274,qcom-debug-high-sleep-current,2026-11-17-floor-entry-trace

About
: deep-sleep


<a id="standby-drain-as-a-repeatable-test"></a>
### standby-drain-as-a-repeatable-test

Date
: 2026-11-17

Brief
: Standby drain is made a repeatable test, scored as average current from the charge counter delta; no standard 'suitcase test' exists

Question
: Should standby drain be a proper repeatable test (idle, unplugged, fixed time, screen off, radios as in daily use) rather than a single measurement, and what should the one-off run prepared now take from it?

Found
: Yes, repeatable - but scored as mean current, not battery percent. Observed (Android power-component guide, source.android.com/docs/core/power/component): measure suspend with no wakelocks, confirm the device really suspends, wait for the reading to settle, average radio current over time, unplug USB first (a host can feed current). GameBench: hourly drain = capacity / average current. No standard 'suitcase test' or 'overnight drain test' found; the name is ours. pmaports#4846 (motorola-dubai 17x Droidian; method unread). Droidian miatoll 9 mA: its method not found; PinePhone anecdotes are single reports. Inference: charge_counter delta over the whole window is the primary number, current_now only a cross-check (wake samples inflate it), the gauge percentage least trustworthy. Take: average over a window, a settle period, unplug before the run, proof of real suspend. Leave: percentage scoring, the 30-80 mA 'normal' figures, 6-8 h windows. Test-catalogue fit: test standby-current, threshold 15 mA, median of 3 runs, a witness step 'unplug USB, confirm'; one run row per attempt (start/end charge_counter, elapsed, mean mA, samples, suspended fraction, radio state, kernel, unplug time), a failed unplug is an invalid run not a zero. One-off run: >=60 min measured after a 10 min settle (10 min is too short, the counter is coarse); Wi-Fi on the lab AP, Bluetooth as two separate runs (on, off), SIM out so record the modem state and do not call it airplane mode; screen off; log current_now, charge_counter, voltage_now, status every 30-60 s with a monotonic time, plus wakeup and suspend counts; discard samples while status is Charging; score from the charge_counter delta, report suspended fraction, compare with 15 mA and 9 mA now, Android 'not known yet'.

Sources
: https://source.android.com/docs/core/power/component; https://docs.gamebench.net; https://gitlab.postmarketos.org/postmarketOS/pmaports/-/work_items/4846

About
: deep-sleep


<a id="2026-11-17-sns-reg-version-served"></a>
### 2026-11-17-sns-reg-version-served

Date
: 2026-11-17

Brief
: hexagonrpcd of PR 27 plus a served writable sns_reg_version: sensorspd runs 150 s with no ADSP crash and iio-sensor-proxy shows accelerometer, light, proximity, compass

Question
: Does hexagonrpcd, with the version marker served as a writable file and the packaged sns_reg.conf in the state root, stop the ADSP registry-write crash on surya, and do the sensors then appear?

Found
: Yes. 40e5041 (PR #27) plus a 62-line patch (surya-lab/patches/hexagonrpcd-sns-reg-version.patch: a create op on the virtual root that opens a mapped file entry for writing, and a mapped sns_reg_version entry at the root), static aarch64, run once as a transient unit over a state root made of the package tree (config, registry, sns_reg.conf, dsp, acdb, socinfo) with the registry copied to sensors/persist/registry/registry. The earlier try's failures were the state root lacking sns_reg.conf (so /vendor/etc/sensors/sns_reg_config was not found) and no way to create the marker. Result on the kept kernel 7.1.0-sm7150-calls+: sensorspd alone, 60 s then 150 s, 0 ADSP crashes, the daemon active throughout; the DSP read then wrote sns_reg_version into the state copy ('version=2') and 174 state files; iio-sensor-proxy started and monitor-sensor reported accelerometer (orientation right-up), ambient light (values changing, lux), proximity sensor and compass. Stopping the daemon afterwards: still 0 crashes. The suite after: 35 pass, 6 fail, 4 not measured - as before (known gaps; deep-sleep soc-sleeps lists adsp never asleep). Not done: motion-and-light and proximity-reads as suite tests with the daemon lasting (it ran as a transient unit and is stopped; the stock unit is masked as before); a witnessed proximity cover; suspend with the helper (sensors-across-suspend). Hand-built binary only; upstream would want the patch shaped for hexagonrpc #19/#29.

Sources
: hexagonrpc-27,hexagonrpc-19

About
: sensors


<a id="2026-11-17-r2-reboot-was-the-fuse"></a>
### 2026-11-17-r2-reboot-was-the-fuse

Date
: 2026-11-17

Brief
: r2's reboot was its own 30 s fuse: after UART irq 157 was disabled, Bluetooth's retry loop stalled a cycle past 30 s; the 25 measure samples average 40 mA, unscored

Question
: Why did surya reboot by itself during standby run r2?

Found
: Read from the pstore console of the dead boot (console-ramoops-0), the journal and r2's logs. r2 (armed 20:08Z, cable out) ran 47 way-back bt-on cycles; 24 slept 0 s, 23 slept 17-19 s. At dmesg 3379 s 'irq 157: nobody cared' (qcom_geni_serial_isr, the BT UART) disabled the IRQ; then hci0 'Injecting HCI hardware error event', 'Freezing user space processes aborted ... 149 tasks refusing to freeze', and the QCA setup retried (command tx timeout, Reading QCA version failed -110, Retry BT power ON 0..2, each about 70 s). The loop kept cycling (a fuse armed every 10 s, 'watchdog did not stop!' each time is normal: busybox watchdog is killed hard by design) until a cycle's arm to defuse took over 30 s while Bluetooth was stuck, and the SoC watchdog reset the phone (console ends at 3646 s, no panic, no oops). So it was no spontaneous fault: the fuse did its job, and r2's loop does not survive a stuck Bluetooth. Scoring: r2 reached 25 measure samples (about 4.5 min of the 60 asked), all charger_online 0, current_now mean -39.6 mA, current_avg -33.8 mA (settle samples -45 mA): not a standby figure, since Bluetooth was in its retry loop and half the cycles did not sleep; unscored. Phone after: boot 20:25 healthy, stock services, kept kernel 7.1.0-sm7150-calls+.

About
: deep-sleep


<a id="2026-11-17-r3-partial-and-the-reset-after"></a>
### 2026-11-17-r3-partial-and-the-reset-after

Date
: 2026-11-17

Brief
: r3 scored PARTIAL: 63 min on battery, median 31 mA (mean 55), gauge avg 26-35 mA, 63% asleep; its own abort rule fired first (irq 157, Bluetooth), the reset came 3 min later

Question
: Why did surya reboot mid-r3, and what did r3 measure before it?

Found
: Order from r3's STOPPED/DONE and journalctl -b -1: scoring began 20:36:44Z (charger_online 0 in all 141 measure samples, post-settle). 21:41:39Z after 3893 s: suspend cycle 'irq 157: nobody cared', IRQ 157 (BT UART) disabled, hci0 command 0x0c01 tx timeout, controller crash dump; r3 stopped itself 'aborted, partial' - the abort rule fired FIRST, run ended on its own, not the phone. Afterwards (r3 over) hci0 setup failed three times (Reading QCA version -110, Retry BT power ON 0,1,2 at 21:42:23, 21:43:34, 21:44:45); journal ends 21:45:00Z with no panic or oops in it, the boot -1 ended 21:45:00 and boot 0 began 21:46:41Z. So the reset happened after r3, in Bluetooth's retry loop, ~15 s after retry 2: fuse or hang, not proven (pstore not readable as user; ramoops empty after boot). Figures, measure phase 792.9-4574.9 s mono, 141 samples, 0 on charger: instantaneous current mean 55.0 mA, median 31.1 mA, p10 22.7 mA, min 21.5, max 143.4 (instantaneous snapshots include wake bursts); fuel gauge current_avg 25.9-35.4 mA (28.7 at end); suspended 2380 s of 3782 s = 63% (suspended_s_cum 51 -> 2431), 289 suspends, 735 wake events. charge_counter is na on this gauge, so no charge-delta score. Against targets: 15 mA and 9 mA NOT met; Android's figure not known yet. A partial: 63 min, not the 75 min the run asks for.

About
: deep-sleep


<a id="2026-11-17-sensors-lasting-install-three-boots"></a>
### 2026-11-17-sensors-lasting-install-three-boots

Date
: 2026-11-17

Brief
: The patched hexagonrpcd is lasting on surya: three boots, 0 ADSP crashes, four sensors each boot; a 10 s freeze with the helper running crashed the ADSP once (it came back in 0.5 s)

Question
: Does the patched hexagonrpcd, installed lasting, keep the sensors without crashing the audio DSP?

Found
: lab/build-hexagonrpcd-sns.sh builds the daemon (hexagonrpc 40e5041 + the patch, static aarch64, aarch64-linux-gnu-gcc, no meson); lab/sensors-install.sh on the phone put it at /usr/local/bin/hexagonrpcd-sns, made the state root /var/lib/hexagonrpcd-sensors from the package tree (registry also under sensors/persist/registry/registry, owner fastrpc), a drop-in 10-state-root.conf (-R) and unmasked sensorspd (rootpd masked). First start: 150 s, 0 crashes; monitor-sensor needed iio-sensor-proxy restarted once (it had started with no sensors), then accelerometer, light, proximity, compass. Three reboots in a row (devlab phone reboot): helper and proxy active, 0 crashes, 4 sensors each time, no ordering fix needed; the watch's health: 37 pass, 0 fail, sensors/motion-and-light and sensors/proximity-reads now pass (known gaps no more). The DSP writes sns_reg_version into the state root (sensors/persist). Across suspend: one way-back cycle 10 bt-on (rtcwake freeze, helper left running): the ADSP logged 'crash detected in adsp: type fatal error' 0.03 s after the suspend exit and was up again 0.5 s later; sensors came back (4); a real systemctl suspend would stop the helper (Conflicts=suspend.target, no restart): unmeasured. n=1.

About
: sensors-without-crash


<a id="2026-11-17-irq157-quiet-with-wakeup-off"></a>
### 2026-11-17-irq157-quiet-with-wakeup-off

Date
: 2026-11-17

Brief
: Four bt-on 15 s cycles (serial wakeup off): no 'nobody cared', irq 157 stays registered, hci0 up each time; each cycle crashes the ADSP (sensor_process)

Question
: Does way-back bt-on (serial power/wakeup off for the cycle) keep irq 157 quiet so Bluetooth-on standby is representative?

Found
: On 7.1.0-sm7150-calls+, USB-powered, 4 consecutive way-back.sh cycle 15 bt-on: dmesg 'nobody cared' count 0, irq 157 still listed, hci0 present after every resume, RTC 17 s asleep of 15, suspend entries and exits clean. cxsd/aosd/ddr stay 0 (soc-sleeps not met, as before). Side finding: every cycle ended with the ADSP fatal 'err_qdi.c EX:sensor_process frpc_dsp' (crashes #2-#5 in the boot; sound card gone, health UNHEALTHY) - the sensors-across-suspend crash is 4 of 4 with the sensorspd helper running, not n=1. A reboot restored healthy (37 pass, 0 fail). So the wakeup-off switch alone already quiets irq 157; r2/r3's 'nobody cared' needs a longer or off-USB run to recur.

About
: deep-sleep


<a id="2026-11-18-r4-aborted-partial-and-the-hang"></a>
### 2026-11-18-r4-aborted-partial-and-the-hang

Date
: 2026-11-18

Brief
: r4 ABORTED (partial): 4 clean samples, median 120 mA, 63% asleep; irq 157 + Bluetooth SSR stopped it at 22:40:48, then sxmo's own suspend loop wedged the phone at ~22:45

Question
: Score r4 and find why surya hung after the run

Found
: r4 (log /var/tmp/standby-r4): USB gone 22:28:35Z (sensorspd stopped), settle 600 s, measure began mono 1319 s. Run stopped itself 22:40:48Z: Bluetooth failed (irq 157 'nobody cared' at 22:40:40 inside the 15 s cycle, hci0 cmd 0x0c01 timeout, controller crash). So the plan's 'no noirqdebug' did not stop irq 157 firing in a bt-on cycle. SCORE: aborted/partial, NOT scorable: only 4 post-settle samples (charger_online 0): current_now 125.9/114.1/60.0/142.4 mA, median 120, mean 111; gauge current_avg 29.4 mA; suspended 51 s of 81 s (63%) in the measure window, 442 s of ~702 s since USB left; instantaneous reads taken awake so biased high; vs 15/9 mA targets: unknown; Android reference not measured; sensorspd restore: never ran (run ended aborted; reboot restored it). HANG: after the stop, sxmo's own autosleep kept calling 'rtcwake -m mem -s 99999999' every 1-20 s while the QCA Bluetooth was in SSR/retry (setting up wcn399x, 'SSR or FW download time out', qca_suspend returned -110 at 22:41:05). Three 'rfkill' processes sat in D state on the misc_open mutex (26697, 26727, 26892; trace repeated every 21 s) until the journal ends at 22:45:01; no pstore, no panic, no hung-task panic: the phone wedged with the USB gadget gone, until the author's forced reboot at 23:56. Cause: a Bluetooth SSR stuck in hci_uart_qca holding the misc/rfkill path while sxmo kept suspending. Not shown: which exact lock holder; why USB died (journal shows no panic).

About
: deep-sleep


<a id="2026-11-18-sensorspd-stopped-no-adsp-crash"></a>
### 2026-11-18-sensorspd-stopped-no-adsp-crash

Date
: 2026-11-18

Brief
: With sensorspd stopped before and started after, 3 of 3 bt-on s2idle cycles crashed no processor; sensors came back each time

Question
: Does stopping hexagonrpcd-adsp-sensorspd around a suspend (what its Conflicts=suspend.target does) stop the ADSP crash on every suspend?

Found
: way-back.sh cycle 15 bt-on stop-sensors x3, watchdog armed, USB attached: no sensor_process/ADSP crash in dmesg (4 of 4 crashed before, with the daemon running); after each restart the daemon was active and iio-sensor-proxy still gave Accelerometer, AmbientLight, Proximity; hci0 present. Suite after: no-processor-crashes, motion-and-light, proximity-reads pass; soc-sleeps still fails (cxsd/aosd 0, adsp never asleep). The unit already carries Conflicts/Before=suspend.target, so a real systemd suspend does this by itself; rtcwake bypasses it, hence the new stop-sensors flag. Not done: a real systemctl suspend path (sxmo) and the sensors-across-suspend streaming read.

About
: deep-sleep


<a id="2026-11-18-systemctl-suspend-leaves-sensors-stopped"></a>
### 2026-11-18-systemctl-suspend-leaves-sensors-stopped

Date
: 2026-11-18

Brief
: A real systemctl suspend stops sensorspd and nothing restarts it; a hook start is refused mid-suspend; try 3 with a delayed start left the phone unreachable

Question
: Does a real systemctl suspend (RTC wake) keep the sensors working, as the manual stop/start did?

Found
: Try 1 (no hook): suspend returned at once (serial wakeup write 'echo 0' was invalid; fixed to 'disabled'), sensorspd stayed inactive after return: Conflicts=suspend.target stops it and Restart=always does not apply, so sensors are lost until a manual start. Try 2 (hook starting it in post): systemctl start refused 'destructive: suspend.target has start job queued'; an earlier suspend entry (09.33) still saw the daemon running and ADSP crashed (sensor_process); sensors gone until daemon started by hand, then restored. Try 3 (hook starts via systemd-run --on-active=3, lab/devlab-sensors-resume): phone stopped answering on USB for 10+ min after the try; fuse defuse ran only on return, so cause unknown (hang or wedge). Not proven; the hook is not landed as a fix.

About
: deep-sleep


<a id="2026-11-18-unreachable-after-suspend-journal"></a>
### 2026-11-18-unreachable-after-suspend-journal

Date
: 2026-11-18

Brief
: Previous boot's journal ends at 'PM: suspend entry (s2idle)' from sxmo autosleep (rtcwake -m mem); no pstore, so no crash proof

Question
: Why was surya unreachable on USB after the third systemctl-suspend try?

Found
: Phone came back (up 1 min, same kept kernel) after the author's power-cycle. /sys/fs/pstore is empty: no oops was stored. The previous boot's last journal line is 'kernel: PM: suspend entry (s2idle)' at 00:10:19, right after a systemctl suspend finished at 00:10:18 and sxmo autosleep ran 'rtcwake -m mem -s 99999999' (a second, nested suspend with no near wake). So: the phone went into a second s2idle straight after resume, because sxmo autosleep was still on, and did not wake on USB; the journal alone does not say whether that is a hang or a missing wake source. Not shown: a FastRPC/ADSP crash. Unproven.

About
: deep-sleep


<a id="2026-11-18-bt-suspend-how-it-stands"></a>
### 2026-11-18-bt-suspend-how-it-stands

Date
: 2026-11-18

Brief
: Surya's BT device tree already equals mainline's s2idle-capable sc7180 wiring (CTS bias aside); failures are sleep/SSR timeouts and a level irq storm; others fix it in user space

Question
: How do other mainline Qualcomm phones with QCA UART Bluetooth survive s2idle, and what is surya missing?

Found
: Read 2026-11-18. (1) Surya's device tree already is the mainline pattern: the live /sys/firmware/devicetree node serial@88c000 has interrupts-extended (GIC 604 + tlmm 41 edge falling), pinctrl default+sleep, bluetooth compatible qcom,wcn3998-bt. Its sleep state: CTS gpio38 bias-bus-hold, RTS gpio39 pull-down, TX gpio40 pull-up, RX gpio41 pull-up. The only mainline QCA UART Bluetooth built to sleep in s2idle, sc7180-trogdor (same GPIO 38-41, same qup03), has the same wiring; its sleep state differs in one pin: CTS gets bias-pull-down 'to match the pull of the Bluetooth module' (surya: bus-hold). So the DT is not what is missing; one pin bias is the only measured-nowhere difference. (2) Mechanism of the failures, from the code: qca_suspend waits only 200 ms for the chip's own HCI_IBS_SLEEP_IND and returns -ETIMEDOUT (suspend then refuses, as in r4 'qca_suspend returned -110'); during SSR it waits up to memdump+3 s then times out. qcom_geni_serial_isr returns IRQ_NONE while uport->suspended, and irq 157 is a level irq: any RX/CTS activity from the chip after the port is suspended, or while a crashed controller keeps talking, is the 'nobody cared' storm. Not measured: whether the storm comes before or after the controller crash (r4 shows both within 8 s, order unread). (3) What others do: mainline gives no hook - Chromebooks (trogdor) rely on in-band sleep plus the RX wake; every desktop/distro remedy found is user space: bluetoothctl power off before sleep (ArchWiki), rfkill block in a sleep hook (pop-os, which breaks BT peripherals and needs a power cycle), and for a QCA UART controller that loses state, unbinding only the serdev from hci_uart_qca before sleep and binding it after (SteamOS 2845, worked across S4). No postmarketOS/Mobian/Droidian rule for qca UART Bluetooth across s2idle was found in two searches (only our earlier note of a pmOS hook stopping Bluetooth for the Pixel 3a FastRPC crash); not found is not absent. (4) Local facts that bound the choice: wakeup off + BT up passed 4 of 4 15 s cycles (irq157-quiet-with-wakeup-off) yet r4 failed at its first long off-USB run; BT blocked (rfkill) hung suspend entry hard twice (surya-s2idle-bt-blocked-hang, sh0-bt-blocked-cycle-resets) - so closing the port is not safe; unbind and power-off by serdev remove were never tried; the r4 wedge was sxmo calling rtcwake in a 1-20 s loop while the controller sat in SSR, with three rfkill processes on the misc_open mutex, not a kernel panic. Ways it could go: A mirror trogdor exactly (CTS pull-down in sleep) and run with the wakeup switch on; B unbind hci_uart_qca (serdev) before suspend, bind after - a clean controller power-off and a full re-setup, never rfkill; C gate sxmo's autosleep on a healthy hci0 (no suspend while SSR or rfkill busy), which cannot fix the storm but removes the wedge; D take Bluetooth off the standby profile (bluetoothctl power off) - the ArchWiki remedy, loses BT peripherals; E patch hci_qca (longer sleep wait, reset on timeout) - upstream-shaped but needs the cause first.

Sources
: src-linux-hci-qca,src-linux-qcom-geni-serial,src-linux-sc7180-trogdor-uart3,src-steamos-2845-qca-uart-resume,src-archwiki-bluetooth-s2idle

About
: deep-sleep

Material
: research/deep-sleep/2026-11-18/


<a id="2026-11-18-bt-trace-20x15-no-crash"></a>
### 2026-11-18-bt-trace-20x15-no-crash

Date
: 2026-11-18

Brief
: 20 x 15 s bt-on s2idle cycles with hci_qca dyndbg and irq 157 trace: no controller crash in any; irq 157 storm in 1 (443 events), bursts of 29-72 in 3 more

Question
: In bt-on s2idle cycles, which comes first: the irq 157 storm or the Bluetooth controller crash (decision 2026-11-18-bt-suspend-way step 1)?

Found
: 20 cycles of 15 s (way-back.sh cycle bt-on stop-sensors, fuse 30 s, sxmo autosleep stopped) through the stopgap sleep/bt-trace.sh: all 20 returned rc 0 with hci0 present. irq 157 (qcom_geni_serial_uart0) entries per cycle: 9-13 in 14 cycles (normal wake exchange), 17-19 in two, 29/48/72 in three, 443 in cycle 10; none saw SSR, 'nobody cared' or a crash, hci0 up. With sensorspd stopped the storm is intermittent and led to no crash here, so there is no crash to order against it. Not done: 3 x 120 s (the fuse is 30 s; way-back.sh allows 15 s at most). Suite after: unchanged. Probe to remove: sleep/bt-trace.sh.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-18-bt-trace-20x15/


<a id="2026-11-18-cts-pulldown-dtb-hangs"></a>
### 2026-11-18-cts-pulldown-dtb-hangs

Date
: 2026-11-18

Brief
: CTS pull-down dtb (qup-uart3-sleep gpio38 bus-hold -> pull-down): phone booted it healthy, then vanished from USB during the first bt-trace 20x15 s run and did not return in 15+ min

Question
: Does the sc7180-trogdor CTS pull-down in qup-uart3-sleep stop the Bluetooth s2idle failures (bt-sleep-cts-pulldown)?

Found
: One-shot dtb built from the installed one with only gpio38 sleep bias changed, tried through devlab kernel try calls --dtb: booted healthy (37 pass, 0 fail), cts-pins bias-pull-down confirmed in the live device tree, way-back check passed. bt-trace.sh 20 15 started as unit bt-trace-cts; afterwards the phone never answered again, not on USB at all, 15+ min, well past the 30 s fuse, so the watchdog way-back did not rescue it. Result not scored: no cycle log read back. Author asked by notification to hold power.

About
: deep-sleep


<a id="2026-11-18-screen-blanks-by-itself"></a>
### 2026-11-18-screen-blanks-by-itself

Date
: 2026-11-18

Brief
: Screen blanking/relight was sxmo's autosuspend loop (swayidle 3 s idle, rtcwake mem) failing on USB; the devlab-usb wake lock stops it

Question
: Why does the screen turn off by itself and come back with no touch; is it ours?

Found
: Read-only, 11:20Z: the phone has devlab-usb-awake active and wake lock devlab-usb held. Boot suspend count 24 (fail 0) did not move over 20 s, so no loop now. sxmo runs swayidle (timeout 3 releases sxmo_not_suspendable) and sxmo_autosuspend.sh: idle blanks the screen and tries rtcwake mem; on USB a suspend aborts and the link drops, giving the lock-screen flicker the author saw. logind shows only the author's power-key presses (11:09-11:13), no bouncing keys. Cause: sxmo idle suspend, not our change; our wake lock is the fix. Plain idle screen-off by sxmo remains normal. soc-sleeps fails by design while awake (24 suspends, cxsd 0). Also seen, not this item: sound card, mic and call-audio-path checks now fail and adsp crashed 4 times after the loop; worth a look.

About
: deep-sleep


<a id="2026-11-18-screen-off-while-typing-key-events"></a>
### 2026-11-18-screen-off-while-typing-key-events

Date
: 2026-11-18

Brief
: Screen-off in use is not suspend or a job of ours; sxmo state follows key events and the volume-down key (pm8941_resin) chatters in 6 ms bursts

Question
: Why does the screen go off while the author is using sxmo (not idle)?

Found
: Read-only, 11:22-11:30Z, wake lock devlab-usb held, suspends steady at 24: not suspend. No lpoco job runs (lpoco-health timer ran once at 08:22; the 11:20 run was mine). sxmo state went lock->screenoff at 11:27:42 with no key, then screenoff->lock->unlock after a real power key at 11:27:49. Key capture: pm8941_resin (KEY_VOLUMEDOWN, event1) shows press/release pairs 6 ms apart in bursts (11:27:57 eight events; 11:25:03 and 11:25:09 alike), and at 11:27:26 and 11:29:16 power, volume-up and volume-down edges land within 20 ms of each other, not a finger. So cause (a) fits: phantom key edges on the PMIC keys that sxmo's input handler turns into state changes; (b) and (c) not seen. Not settled: whether the author touched the keys during the bursts; needs a capture with hands off, and the screenoff transition caught with its sxmo caller.

About
: deep-sleep


<a id="2026-11-18-suspend-flap-stopped-at-1117"></a>
### 2026-11-18-suspend-flap-stopped-at-1117

Date
: 2026-11-18

Brief
: Suspend loop (one per ~38 s) ended after the 11:17:41 resume once devlab-usb stayed held; the lock drops with USB at each suspend, which feeds the loop

Question
: What stopped the screen flapping around 11:17-11:26Z and what started it?

Found
: Journal: last of 24 suspends at 11:17:41, then none; devlab-usb held since 11:18:23 and sxmo_autosuspend blocks while a wake lock is held. Lab root sessions at 11:17:57 and 11:18:27 (content not logged) and sxmo idle daemons restarted 11:18:33 and 11:19:03. devlab-usb-awake (running since 08:20) holds the lock only while the USB gadget is configured, polling every 5 s; a suspend drops USB, so the lock is released and the next idle suspend follows: the loop feeds itself. Mechanism not proven; the weak point is that no lock is held across a resume. Possible fix: hold the lock regardless of USB state unless /etc/devlab-allow-autosleep.

About
: deep-sleep


<a id="2026-11-18-real-suspend-try4-phone-did-not-return"></a>
### 2026-11-18-real-suspend-try4-phone-did-not-return

Date
: 2026-11-18

Brief
: Try 4: real systemctl suspend, fuse 30 s armed, 15 s RTC alarm: the phone left USB and did not return in over an hour; the fuse did not reset it

Question
: Does a real systemctl suspend, with the watchdog armed and a 15 s alarm, return on its own and restore the sensors?

Found
: Run as transient unit sus-try (all of: way-back check ok; enable; devlab-usb-awake stopped, wake locks dropped, serial wakeup disabled, rtcwake -m no -s 15, way-back fuse 30, UDC soft_connect disconnect, systemctl suspend). The phone did not answer on any address nor appear on USB from ~11:46 to 12:49 (CET); no 30 s watchdog reset, no return. Sensors/ADSP not proven. Per the coordinator's rule it was not retried. Unknown: whether the fuse armed (the fuse ran just before the UDC disconnect; the unit's results in /var/tmp/sus-try could not be read) or whether the SoC wedged in a state where qcom_wdt does not bite. Next: an attended window - the author's power cycle, then read /var/tmp/sus-try/*, pstore, and last boot's journal.

About
: deep-sleep


<a id="2026-11-18-try4-read-back"></a>
### 2026-11-18-try4-read-back

Date
: 2026-11-18

Brief
: Try 4 read back: no reboot at all after 11:45:03 (fuse never bit); pstore empty; journal truncated; an rtcwake -m mem -s 99999999 ran after the fuse, replacing the 15 s alarm

Question
: Why did try 4 never return and why did the fuse not bite on the real suspend path?

Found
: Read only, phone booted after the author's power hold (boot 0 at 12:16; no boot between 08:20 and it). Facts: (1) boots list: boot -1 ends 11:45:03, next boot is the author's power cycle at 12:16: the watchdog never reset the phone in 30 s nor in 30 min. (2) pstore empty (expected: way-back-measured says pstore does not survive a reset; it also shows no panic). (3) the prior journal file is truncated; its last lines are the fuse marker 'way-back: marker before the fuse of 30 s', a write to wakeup_count, and 'rtcwake -m mem -s 99999999' run by user - not sus.sh's 'rtcwake -m no -s 15' + systemctl suspend. rtcwake -s sets the wake alarm, so the 15 s alarm was replaced by a ~3 year one; mem_sleep is s2idle only, so -m mem is s2idle by a different entry. Who ran that second command is not in the journal. sus-try/rtcwake shows the 15 s alarm (RTC 1970-01-16 18:42:24), t0 written, no t1/defuse/after: the script never passed systemctl suspend. (4) keep_armed_in_suspend was Y at check (after enable); N now (resets each boot, by design). So: the fuse was armed (marker) yet no reset: the watchdog stopped or was disarmed on this path, or the SoC hung below it. Not decided by logs. Not found: whether the watchdog counted, why the alarm was 99999999. Next, nothing suspended: (a) find who wrote 'rtcwake -m mem -s 99999999' (grep the lab and the phone's /var/tmp, the sleep-inhibitor and systemd-sleep hooks); (b) a dry run on the same entry (arm via way-back fuse 30, then only 'systemctl suspend' replaced by a mere wake lock/idle: proven before) tells nothing new; the missing proof is a fuse bite THROUGH a real suspend entry: way-back.sh cycle probe does exactly this on s2idle by rtcwake (proven 3+ times) - so run 'cycle probe' once attended, then the same with the systemctl entry only with the author present. No further real systemctl suspend unattended.

About
: deep-sleep


<a id="2026-11-18-who-runs-rtcwake-99999999"></a>
### 2026-11-18-who-runs-rtcwake-99999999

Date
: 2026-11-18

Brief
: rtcwake -m mem -s 99999999 is sxmo_suspend.sh (default suspend_time when no cron job), run in a loop by sxmo_autosuspend.sh (pid of the sxmo session); devlab-usb wake lock is what holds it back

Question
: Who runs rtcwake -m mem -s 99999999 on the phone, replacing try 4's 15 s alarm?

Found
: Read only on the phone (no suspend). /usr/bin/sxmo_suspend.sh sets suspend_time=99999999 ('far away') and only lowers it when sxmo_hook_mnc.sh finds a sxmo_rtcwake cron job (crontab has none), then runs 'doas rtcwake -m mem -s $suspend_time'. Its caller is /usr/bin/sxmo_autosuspend.sh (running now, started by the sxmo session): loop that reads /sys/power/wakeup_count (blocks while any wake lock is held), runs sxmo_hook_block_suspend.sh, writes the count back (the wakeup_count write seen in try 4's journal), then sxmo_suspend.sh. Wake locks held now: devlab-usb only (devlab-usb-awake service; /usr/local/bin/devlab-usb-awake says autosuspend blocks on it). So when a try stops devlab-usb, autosuspend sees no lock, writes wakeup_count and runs rtcwake mem -s 99999999: the 15 s alarm is replaced, the phone sleeps three years, in mem not s2idle, with whatever the fuse state. Nothing else (no unit, no cron) runs rtcwake. FIX: a try never stops devlab-usb; if the lock must drop, first hold sxmo's own: 'sxmo_wakelock.sh lock sxmo_not_suspendable infinite' (unlock after), or stop sxmo_autosuspend.sh for the try. way-back.sh cycle writes its own rtcwake -m freeze and leaves the lock alone, so it is not affected.

About
: deep-sleep


<a id="2026-11-18-health-cycle-probe-phone-did-not-return"></a>
### 2026-11-18-health-cycle-probe-phone-did-not-return

Date
: 2026-11-18

Brief
: Attended probe (fuse 30 s lit): phone stayed on USB, same boot, until 13:58:14, then vanished ~35 s after arming and did not return in 6+ min; whether the fuse bit is not read

Question
: Does the 30 s watchdog reset the phone after a real suspend entry (cycle 10 probe), with the author present?

Found
: 13:57:38 cycle started; script returned 13:57:49 ('back from the suspend; the fuse stays lit'). The phone then answered every 4 s with the same boot (up since 12:15:56, uptime 2516 s to 2537 s) until 13:58:14, then never again (lpoco lab phone find: no address at 14:03). So the link dropped ~30-35 s after arming, as a watchdog reset would; but the phone did not come back on USB in 6+ min, so a reset-and-boot is not shown, nor is a hang. keep_armed_in_suspend=N was read before the probe. Author's hands needed: hold power ~10 s, boot; then read pstore and the previous journal to say reset or hang. No real systemctl suspend try until then.

About
: deep-sleep


<a id="2026-11-18-probe-drop-1358-read"></a>
### 2026-11-18-probe-drop-1358-read

Date
: 2026-11-18

Brief
: 13:58 probe drop was a HANG after a clean resume (CPU1 RCU stall, pretimeout fired, no reset); not a reset that failed to boot

Question
: How did the 13:58 attended cycle probe drop end: a watchdog reset that failed to boot, or a hang?

Found
: Read only, from the phone (booted 13:09 after the author's power hold). Previous boot 12:16:06-12:58:15Z (local = Z+1): way-back cycle 12:57:41 (sleep 10 s, fuse 30 s); PM: suspend entry (s2idle) 12:57:44.77, suspend exit 12:57:47.29: the phone RESUMED cleanly. ssh sessions kept opening until 12:58:14.6; the journal's last line 12:58:15.25 is 'watchdog0: pretimeout event' (kernel 2538 s). Pstore console (console-ramoops-0, saved 13:09:33): after resume wcd9370 'IRQ sync failed to resume -16', ASoC card failed, q6v5_pas 'Handover signaled, but it already happened' x5, pretimeout, then RCU stalls on CPU 1 (rcu_preempt kthread starved) at 2560, 2633, 2716, 2789 s: the console kept printing 4+ minutes, so the kernel lived on other CPUs, CPU 1 never ran its timers, nothing reset the phone. No Oops/panic/BUG. So a HANG with the watchdog's pretimeout fired but no bite/reset (as in try 4); the author saw the hung phone, not a bootloader or crashdump. ramoops survived his power hold. (a) PR 225: the suspend entry was the way-back cycle's own (cycle line right before it), not sxmo_suspend.sh's rtcwake; wake locks devlab-usb, sxmo_modem_warming_up, sxmo_not_suspendable are held now. (b) way-back-inventory: qcom_wdt is stopped in late suspend; here it was armed yet could not reset a half-alive system, so it cannot be the way back from this hang. No suspend try unattended; the PMIC-watchdog/hardware-reset way is the coordinator's decision.

About
: deep-sleep


<a id="2026-11-18-probe-previous-journal-pretimeout-then-silence"></a>
### 2026-11-18-probe-previous-journal-pretimeout-then-silence

Date
: 2026-11-18

Brief
: Previous boot's journal ends 'watchdog0: pretimeout event' at 12:58:15 (31 s after arming); no pstore; the fuse bit, the phone then stayed down until power hold

Question
: Reset or hang after the attended cycle probe (health-cycle-probe-attended)?

Found
: Read after the author's power hold (boot 13:09:33). Previous boot b3c48d10 (12:16:06-12:58:15): 'watchdog: watchdog0: watchdog did not stop!' and 'PM: suspend entry (s2idle)' at 12:57:44, 'suspend exit' 12:57:47, then the last line 'kernel: watchdog0: pretimeout event' at 12:58:15 and nothing more; the journal ends there (no shutdown). /sys/fs/pstore is empty. So the kernel was alive and the watchdog ran to its pretimeout, i.e. the fuse was armed through the suspend and counted down as designed; a SoC reset followed the pretimeout, so it bit. What it does not show: why the phone did not boot again on its own after the bite (11 min down, 12:58 to 13:09 power hold): the reset lands in a state that needs a power hold (bootloader/crash-dump hang), so the fuse is a reset but not yet a way back. Next: attended window to read the reset reason (fastboot getvar / bootloader log) and whether qcom_wdt bark sets a download-mode flag; unattended retries are not worth it.

About
: deep-sleep


<a id="2026-11-18-resume-stall-how-it-stands"></a>
### 2026-11-18-resume-stall-how-it-stands

Date
: 2026-11-18

Brief
: The resume stall follows an ADSP crash (sensor_process) 3 s after resume with audio up; the wcd9370 -16 flood is a symptom, CPU1 is stuck, a bite cannot come, an RCU-stall panic can

Question
: Why does a resume from s2idle stall CPU1 (wcd9370 / ADSP resume errors, RCU stalls for minutes, no reset), and what is the way back and the way past it?

Found
: Read from the pstore console of the 12:57 cycle (saved in material, console-ramoops-0.txt; a read of the phone, nothing changed).
ORDER: 2507.9 'watchdog did not stop!' (suspend entry) -> 2510.0 resume, HS-PHY 'not in L2' -> 2510.45 the ADSP CRASHES: 'fatal error ... sensor_process:0x1:frpc_dsp:0xc9:PC=0xb2051d18' -> remoteproc recovers adsp -> q6afe 'packet not transmitted (-5)', va_macro 'unable to prepare mclk' -> wcd9370 'IRQ sync failed to resume: -16' x20 within 150 ms -> ASoC card 'failed to instantiate -16' -> q6v5_pas 'Handover signaled' x5 -> 2538.4 'watchdog0: pretimeout event' (the qcom_wdt bark) -> 2560 RCU: CPU1 '(1 GPs behind) idle=af5c/1/...' i.e. CPU1 is NOT idle and runs nothing, reported by CPUs 5/3/0 every ~75 s, console alive 4+ min, no Oops, no reset.
READ: (1) The stall is not in the resume of the codec: the resume itself was clean; what breaks it is the ADSP's crash right after, which came because the way-back cycle ran WITHOUT stop-sensors (sensorspd attached; research 2026-11-18-sensorspd-stopped-no-adsp-crash: 3 of 3 cycles with it stopped crashed nothing). (2) '-16' is regmap_irq_sync_unlock's pm_runtime_get_sync failing (source): the codec's parent chain (soundwire controller, LPASS macros, which need the ADSP's clocks) is down during the ADSP's recovery - a symptom, 20 times. (3) CPU1 stuck while others run, not idle, with the LPASS clocks gone: the likely shape is a CPU blocked on an access to an unclocked LPASS register (soundwire controller 62ed0000 / macros 62f20000) - not proven: arm64 has no backtrace of a stuck CPU without pseudo-NMI, and the stall report prints none. (4) Mainline offers nothing for it: wcd937x's runtime resume is a regcache sync only and the pas driver recovers the ADSP while the audio drivers stay bound (sources); no mainline phone with wcd937x was found to report or fix the same, and it is not reported for sm8250/sc7280 either - they are not sleeping with the ADSP crashing. (5) WAY BACK: the SoC watchdog bark came (pretimeout event) but this kernel has no pretimeout governor (CONFIG_WATCHDOG_PRETIMEOUT_GOV not set; read from /proc/config.gz) so nothing acted on it, and qcom_wdt's bite did not come with the system half alive. The kernel itself noticed the stall, 22 s after the bark: kernel.panic_on_rcu_stall=1 makes that notice a panic, and kernel.panic (now 120 s) a reboot; ramoops (4 MiB, survived) keeps the panic. Both are sysctl, no kernel change. Not covered: a hang of ALL CPUs (try 4 left no trace at all): that is the PMIC watchdog's (backlog surya-kernel-pmic-wdt).
UNKNOWNS: whether the panic path completes with CPU1 stuck (smp_send_stop times out, then PSCI reset); whether try 4's hang was the same shape (no console kept); what exactly CPU1 waits on.

Sources
: src-regmap-irq-sync-unlock,src-wcd937x-sdw-runtime-pm,src-q6v5-pas-adsp-ssr

About
: deep-sleep

Material
: research/deep-sleep/2026-11-18-resume-stall/


<a id="2026-11-18-surya-pon-s2-ctl-read"></a>
### 2026-11-18-surya-pon-s2-ctl-read

Date
: 2026-11-18

Brief
: surya PON S2_CTL=0x07 (hard reset), S2_CTL2=0x00 (S2 not enabled), read before the PMIC watchdog was opened

Question
: What reset type does the pm6150 PON hold for the S2 stage (walleye power-off caution)?

Found
: Booted pmicwdt kernel once (7.1.0-sm7150-pmicwdt+), read-only via debugfs regmap 0-00 (pmic-spmi, pon@800) before opening /dev/watchdog0: 0x856 S2_CTL=0x07 (hard reset), 0x857 S2_CTL2=0x00 (S2 enable bit clear), 0x852=04 0x854=20 0x85a=07. So the driver's probe write (0x07) matches or the value is the default; type 7 = restart not shutdown, but S2 enable is cleared at rest, so whether the bite restarts or powers off is still unproven; no bite armed. Walleye's suspicion (S2 enable not cleared before the write) is not excluded: the S2_CTL2 enable is set by the driver on open. Next: read the same registers with /dev/watchdog0 opened and armed long (no bite), then the bite only with the author present. Phone returned to kept kernel 7.1.0-sm7150-calls+, healthy, way-back check ok.

About
: deep-sleep


<a id="2026-11-18-surya-pmic-bite-restarts"></a>
### 2026-11-18-surya-pmic-bite-restarts

Date
: 2026-11-18

Brief
: surya's PMIC watchdog bite RESTARTS the phone (not power-off), but leaves a boot loop on a kernel without the driver

Question
: Does the pm8916 PON watchdog bite on surya restart or power off?

Found
: pmicwdt+ #4 (grenudi/linux f5bb57d27, dyndbg): probe ok; firmware's original S2_CTL was 0x01 (warm reset), driver set 0x07 and read back 0x07; S2_CTL2 0x00 at rest. Author witnessed (18:55-19:07Z). 18:56:46Z armed /dev/watchdog0 (PMIC wdt here; qcom_wdt is watchdog1, so sleep/way-back.sh's wd=/dev/watchdog0 hits the PMIC one on this kernel), 32 s unpetted: at ~18:57:18Z the phone restarted by itself = PASS. Afterwards it reset every ~35 s on the kept kernel calls+ (no pm8916-wdt driver: the PMIC S2 stage stays enabled across the warm restart and nobody pets it); from ~19:05Z not answering at all. Try of pmicwdt5 from a reachable window failed (no window caught). Likely cure: power hold to clear the PMIC, or pmicwdt kernel booted so the driver can stop S2 (unproven). Lesson: a bite test needs a way to stop S2 afterwards (driver kernel as the boot, or a magic close before the bite ends).

About
: deep-sleep


<a id="2026-11-18-sxmo-migration-diff-read"></a>
### 2026-11-18-sxmo-migration-diff-read

Date
: 2026-11-18

Brief
: The 4 migrated sxmo configs: the phone's live copies equal the package defaults (package NEWER); the .needs-migration files are the OLD ones; no lab change lost

Question
: For conky.conf, foot.ini, profile, bonsai_tree.json: is the package newer or ours, and did ours carry a deliberate lab change?

Found
: Read on the phone (read only): /home/user/migration-backup-20261118 holds each file twice. The plain copy (conky.conf, foot.ini, profile, bonsai_tree.json) is byte-identical to the package default (/usr/share/sxmo/appcfg, lab-20261118.1; profile vs profile_template) and, for conky/profile/bonsai, to the live ~/.config/sxmo copy (foot.ini: no live copy, package default is used). The .needs-migration copies are the OLD 1.18.1-era ones: older configversion hashes, conky own_window_colour instead of own_window_argb_value, foot [colors] with no key-bindings, profile with the 'countryu' typo, bonsai delay_duration 400000000 and power_released events instead of 400 + delay_unit millisecond and power_pressed. So the package is NEWER and the phone already runs it; ours carried no deliberate lab change in these four (nothing sleep-specific; no ~/.config/sxmo/hooks dir exists, so postwake/lock/screenoff hooks are the package defaults). Nothing to take, nothing to queue for upstreams. Note the older readings: the 'keep ours' of PR 297 kept the package-equal files, harmless.

About
: deep-sleep


<a id="calls2-s-clk-c-1047-boot-warning-is-new-vs-calls"></a>
### calls2-s-clk-c-1047-boot-warning-is-new-vs-calls

Date
: 2026-11-18

Brief
: calls2+'s clk.c:1047 boot warning is new vs calls+ (0 of ~45 calls+ runs), also on pmicwdt (184720) but not pmicwdt+; its bt crash line is not in any stored run

Question
: Are calls2+'s two suite fails (boot-warnings clk.c:1047, one bt controller-crash line) also in calls+?

Found
: Read only, from tests/results. boot-warnings: calls+ passed in every stored run (3 known warnings); clk.c:1047 failed only on calls2+ (20261118-212207) and 7.1.0-sm7150-pmicwdt (184720); pmicwdt+ runs (181312, 182313) passed. So NEW, not a calls+ warning, tied to a PMIC-wdt-series kernel build but not every one. Cause unread: the try boot's dmesg is not stored. bt: run 212207 itself shows bt-no-controller-crash pass (0 lines), as do the calls+ runs after it; the 1 line in the try's own health is in no stored run, so unconfirmed. Verdict: NEW for clk.c:1047, UNKNOWN for bt. Next: an attended try of calls2+ that saves its dmesg (clk.c:1047 stack) before kept-kernel-with-pmic-wdt promotes it.

About
: deep-sleep


<a id="clk-1047-is-the-dsi-pll-lock-failure"></a>
### clk-1047-is-the-dsi-pll-lock-failure

Date
: 2026-11-18

Brief
: calls2+'s clk.c:1047/1188 warnings come from the DSI PHY PLL failing to lock at msm_dsi_phy probe (display), not the PMIC wdt

Question
: What is the stack of calls2+'s clk.c:1047 boot warning?

Found
: Unattended one-shot try of calls2+ (health 20261118-232049, reproduced), no suspend, no wdt armed; full dmesg in material. Stack: dsi_phy_driver_probe -> devm_of_clk_add_hw_provider -> clk_core_reparent_orphans_nolock -> __clk_set_parent_after -> clk_core_unprepare on dsi0_phy_pll_out_dsiclk 'already unprepared' (1188: 'already disabled'). Just before: msm_dsi_phy ae94400.phy dsi_pll_10nm_vco_prepare 'DSI PLL(0) lock failed'. No PMIC wdt/pm6150/SPMI frame: the series is not the cause. Why calls+ never showed it (0 of ~45 runs) is unread: a DSI PLL lock race at boot is the lead; compare several boots of the same kernel before blaming a patch. Verdict: not the PMIC wdt series; boot-warnings fails on calls2+ until the DSI PLL is read or the warning allowed. bt crash line not seen. Phone returned to kept calls+.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-19-clk1047/


<a id="clk-1047-calls2-stable-built-with-gcc-not-clang"></a>
### clk-1047-calls2-stable-built-with-gcc-not-clang

Date
: 2026-11-18

Brief
: clk.c:1047 shows on calls2+ in 3 of 3 boots, 0 of 1 calls+ boots; same clk.c, same DSI PLL failure on both; calls2+ is built with GCC 16.2, calls+ with clang 23+LTO+CFI

Question
: Is calls2+'s clk.c:1047 warning stable, and what differs from calls+ (exact tree, clk.c lines, config)?

Found
: Correction to the 8b2283da3 reading: calls2+ is NOT built from 8b2283da3 (topic/pmic-wdt-wake-in-suspend, v7.3-based). It is built in ~/Projects/surya-audio/wt-pmic-wdt2, detached HEAD c88ed67e0196e49bbd8a7a10412de1c477224e20, no branch, no tag (describe fails), Makefile 7.1.0: calls+'s source 29d92793b (test/surya-calls, 'Modem calls: audio both ways') plus 7 commits: 99120e9bd, a3cf0db38, cf697da15, 0e8afe134, 9b2409744, ba3c275a9, c88ed67e0 = the PMIC wdt series. git diff 29d92793b..HEAD touches 5 files (qcom,pm8916-wdt.yaml, pm6150.dtsi, pm8998.dtsi, sm7150-xiaomi-common.dtsi, pm8916_wdt.c), 0 lines of drivers/clk. clk.c lines 1040-1050 of that tree: clk_core_unprepare() { lockdep_assert_held(&prepare_lock); if (!core) return; if (WARN(core->prepare_count == 0, "%s already unprepared\n", core->name)) return; } - the WARN is there (the 8b2283da3 tree is a different base with different clk.c). Stability: calls2+ booted 3 times (23:18, 23:43, 23:50Z, each one-shot, dmesg saved): clk.c:1047 and clk.c:1188 and 2 PLL lock-failed lines every time. calls+ checked once (23:45Z): the same 2 PLL lock-failed lines and the same clk.c:1188 'already disabled' warning (from clk_core_disable), but NO clk.c:1047. So the DSI PLL lock failure is old and in both; calls2+ adds only the second warning (the unprepare after the failed prepare). Config diff calls+ (wt-test-mic/.config) vs calls2+ (obj-pmic-wdt2/.config): the only non-toolchain difference besides LOCALVERSION is CONFIG_PM8916_WATCHDOG m->y (the series' driver built in); the rest is the toolchain: calls+ clang 23.1.5 with LTO_CLANG_THIN, CFI, SHADOW_CALL_STACK, COMPAT_VDSO; calls2+ aarch64 gcc 16.2.0, LTO_NONE, no CFI/SCS, ARM64_MTE, ARM64_LSUI, GCC_PLUGINS. Verdict: stable on calls2+; clk code identical, series does not touch it; the leading suspect is the build (gcc vs clang+LTO changes timing/inlining at the failed-PLL unwind) or PM8916_WATCHDOG=y probing earlier, not a patch. Untested: calls2's source built with clang+LTO like calls+ (would split toolchain from series). Phone left on stock calls+; no bite, no suspend, no wdt armed.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-19-clk1047/


<a id="clk-1047-calls3-clang-still-warns"></a>
### clk-1047-calls3-clang-still-warns

Date
: 2026-11-19

Brief
: calls2's source built with calls+'s clang+LTO config (calls3+) still warns clk.c:1047/1188: the toolchain is not the cause

Question
: Does building the calls2+ tree (c88ed67e0) with calls+'s exact clang 23.1.5 + thin LTO/CFI/SCS config remove the clk.c:1047 warning?

Found
: Built c88ed67e0 (wt-pmic-wdt2) out of tree in ~/Projects/surya-audio/obj-calls3 with calls+'s .config, only LOCALVERSION=-sm7150-calls3 and PM8916_WATCHDOG=y changed (clang 23.1.5, LTO_CLANG_THIN, SCS). One one-shot try on huaxing dtb (no suspend, PMIC wdt never armed): booted 7.1.0-sm7150-calls3+ in 79 s, health 20261119-003156 healthy 76 pass/3 known gaps/0 fail. dmesg (scratch-calls3/dmesg.txt): DSI PLL lock failed, clk.c:1188 clk_core_disable and clk.c:1048 clk_core_unprepare 'already unprepared' (the same WARN statement as 1047, line shifted by the build) all present at 0.95 s. So the warning is NOT a gcc-vs-clang artefact: it follows the source (the 7 PMIC wdt commits, most likely PM8916_WATCHDOG=y or its dtsi nodes changing probe order before the failed DSI PLL unwind). calls3+ is not a cure; whether the warning is harmful is open (it follows an old DSI PLL failure). Next: PM8916_WATCHDOG=m build, then bisect the commits. Phone returned to stock calls+ (healthy); calls3 entry removed; obj-calls3 kept.

About
: deep-sleep


<a id="surya-base-image-named"></a>
### surya-base-image-named

Date
: 2026-11-19

Brief
: Base image Nura v26.06 sxmo 20261030-1151: two copies differ (image/ f0261713..., fresh-stock 20229807...); source URL not found

Question
: What is surya's base image: hashes, source, version, which copy is canonical?

Found
: File 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img, Nura v26.06, 2845835264 bytes, in ~/Projects/surya-audio, two separate files (not hardlinked):
- image-fresh-stock/ (written Nov 8 21:44, born Nov 8): sha256 202298d9c2eba1aaa8265044072d91e07169a254c7daa0d99c6ca14bb0a31c85
- image/ (modified Nov 10 03:21, born Nov 5): sha256 f0261713e8366d659e05599694cc5362f300aba4b3203b646ba7bdf51e0b7f06
The hashes DIFFER: image/ has been written to since download (booted/flashed/mounted). image-fresh-stock/ is the likelier pristine copy, named so, but NOT verified: no hash of the downloaded .xz exists to compare (only image-plasma has a .xz.sha256, for another image).
Source URL: source not found. Not in shell history, surya-audio notes, the docs or surya-lab data; the Nura wiki page for xiaomi-surya (wiki.nura.eco) links no image download. nura.eco is the project site; the build is v26.06 sxmo-de-sway-qcom-sm7150 dated 2026-10-30 11:51.
Canonical copy: image-fresh-stock/ (provisional). Whether image/ may go later is the author's call via the coordinator; both files kept, nothing deleted or copied.

About
: deep-sleep


<a id="clk-1047-calls4-wdt-module-still-warns"></a>
### clk-1047-calls4-wdt-module-still-warns

Date
: 2026-11-19

Brief
: calls4+ (c88ed67e0, clang+LTO, PM8916_WATCHDOG=m) still warns clk.c:1188/1048 with the DSI PLL lock failure: not timing of a built-in wdt

Question
: Does c88ed67e0 built with PM8916_WATCHDOG=m (clang+LTO, like calls+) lose the clk.c:1047 warning, i.e. is it timing?

Found
: No. One one-shot try of calls4+ (unattended, no suspend, wdt never armed): DSI PLL(0) lock failed at 0.84 s, then 'already disabled' (clk.c:1188) and 'already unprepared' (clk.c:1048, the line moved by one) at 0.87 s; pm8916_wdt loaded as a module. Healthy 76 pass/0 fail. So the =y vs =m and toolchain explanations are both out; the warning stays with c88ed67e0's source. Next: build the parent of the series, then bisect the 7 dtsi commits; the root is the display-side DSI PLL lock failure either way.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-19-clk1047/


<a id="clk-1047-pm6150-wdt-disabled-dtb-does-not-boot"></a>
### clk-1047-pm6150-wdt-disabled-dtb-does-not-boot

Date
: 2026-11-19

Brief
: calls4's dtb with the pm6150 watchdog node disabled: boot stops before any log (1 try); the same dtb round-tripped through dtc boots and still warns clk.c:1048

Question
: Does disabling the pm6150_wdt node in calls4+'s dtb remove clk.c:1047/1048?

Found
: calls4 had modules on the phone but no boot entry: installed (Image, huaxing dtb, scratch-calls4/modules.tgz), its own try booted calls4+ and warns. dtb try 1 (decompiled, node at dts line 3514 'watchdog' compatible qcom,pm8998-wdt, status disabled): entry chosen, nothing logged, stock came back. Control (same dts, status okay, 4 bytes shorter): boots, calls4+ warns clk.c:1048/1188 once, bt unhealthy (known on calls4). So the dtc round trip is fine; the disabled node stops the boot silently. Not answered: whether the warning depends on the node. One failed try, cause unseen: a second would be a turning point for the coordinator.

About
: deep-sleep

Material
: research/deep-sleep/2026-11-19/


<a id="clk-1047-display-side-series-cleared"></a>
### clk-1047-display-side-series-cleared

Date
: 2026-11-19

Brief
: clk.c:1047 is display-side (DSI PLL lock failure), present with no driver, gcc/clang, wdt built-in or =m: the PMIC wdt series is cleared as far as measurable

Question
: Is clk.c:1047/1048 caused by the PMIC wdt series or the pm6150_wdt node?

Found
: Warning and DSI PLL lock failure appear on kept calls+ (no driver), calls3+ (clang), calls4+ (=m). The one-shot discriminator (calls4 dtb with &pm6150_wdt disabled) did not boot (silently, 1 try); the control dtb (dtc round trip, node okay) boots and warns. 'lpoco lab kernel log' reads empty: the failed try left no log, so the cause is unseen, not trivial to fix in the dtb copy (the node holds wakeup-source; no label dependency seen in the dts, line 3514). Per coordinator decision: no second try, no bisect, no suspend, no bite. Real fix belongs to dsi-pll-lock-failed-sm7150. Series cleared of authorship of the display bug.

About
: deep-sleep


<a id="host-check-stale-pieces-drift"></a>
### host-check-stale-pieces-drift

Date
: 2026-11-19

Brief
: host check's 4 STALE pieces: 3 were comment-only drift (phone had older comments), devlab-usb-awake was a declaration that outlived its piece

Question
: Which of the 4 STALE phone pieces are real drift, which declarations stale?

Found
: Diffed phone vs lab/: devlab-pd-mapper.conf, 90-lpoco-way-back.conf, devlab-audio-heal(.service) differ only in comments (main newer); reinstalled by put + root cp, no restart, wake lock held, suite after: healthy 86 pass 0 fail. devlab-usb-awake(.service) were replaced by the lpoco-awake package (active on phone, old units not found): declarations, overlays and lab files removed. Class: a declaration that outlives its piece. host check still reads STALE until the next boot reports pieces and this lands (it compares main plus the last boot's report).

About
: deep-sleep


<a id="surya-base-image-source-recorded"></a>
### surya-base-image-source-recorded

Date
: 2026-11-19

Brief
: Base image source: images.nura.eco/bpo/v26.06/qcom-sm7150/sxmo-de-sway/BUILD/; our build 20261030-1151 rotated off; image-fresh-stock/ is the only copy

Question
: Where does surya's base image come from, and can it be fetched again?

Found
: Source pattern (given by orchestration, checked 2026-11-19): https://images.nura.eco/bpo/v26.06/qcom-sm7150/sxmo-de-sway/BUILD/ (the old images.postmarketos.org name also answers). The server keeps only the two newest builds: 20261106-0727 and 20261113-1159 answer 200; 20261030-1151, the build surya was flashed from, answers 404.
So ~/Projects/surya-audio/image-fresh-stock/ (sha256 202298d9c2eba1aaa8265044072d91e07169a254c7daa0d99c6ca14bb0a31c85) is the ONLY copy left of that image; it is not to be deleted or touched. image/ (sha256 f0261713...7f06) was written since download; whether it may go is the author's call.
The nearest replacement is a newer v26.06 build from that folder; using it means re-measuring every proof. Suggestion for the author (through the coordinator): a second copy of image-fresh-stock/ on another disk, off this machine.
Other facts stand: file 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img, 2845835264 bytes.

About
: deep-sleep

Supersedes
: surya-base-image-named


<a id="2026-11-19-sxmo-live-configs-drift-from-new-package"></a>
### 2026-11-19-sxmo-live-configs-drift-from-new-package

Date
: 2026-11-19

Brief
: The phone's live conky.conf, bonsai_tree.json and profile now DIFFER from the package defaults (lab update 2026-11-19 05:03 moved the package on); sway equals its template

Question
: Do the live ~/.config/sxmo files equal the package defaults the manifest now expects?

Found
: Read only on the phone: diff of conky.conf (configversion line), bonsai_tree.json (delay_duration 400/delay_unit lines) and profile vs profile_template (configversion line) shows the package newer than the live copy (migrated 2026-11-18 18:11; package files date 2026-11-19 05:03 lab update). sway equals sway_template. So once the lab reports user_config, three will read DRIFTED: expected, honest, not a lab change lost. The phone was not touched; migrating them is a phone change for a later try.

About
: deep-sleep


<a id="surya-kernel-pin-and-config"></a>
### surya-kernel-pin-and-config

Date
: 2026-11-19

Brief
: The running kernel is commit 29d92793b (tip of test/surya-calls, already on origin); its config reduces to a 1061-line defconfig that round-trips exactly

Question
: Which exact commit and config does surya run, as [layer.kernel] needs them?

Found
: uname -v '#5 ... Nov 17 10:18:53' follows the commit of 10:12:38 (reflog) = 29d92793b81fd563a875ab6d36c27cf0b852155f, on origin as test/surya-calls. Config read from the phone's /proc/config.gz, savedefconfig'd in a scratch worktree (build tree untouched): 1061 lines, olddefconfig gives the same config back. The tracked arch/arm64/configs/sm7150.config is NOT what runs: 615 of its 1019 options differ in the running config, so it was not used. Not done: no tag pushed (the schema's tag field takes the exact sha); no rebuild from the fragment yet.

About
: deep-sleep


<a id="key-chatter-idle-capture-no-edges"></a>
### key-chatter-idle-capture-no-edges

Date
: 2026-11-19

Brief
: 22 min idle capture on surya: 0 key events on pwrkey/resin/gpio-keys, both PMIC key IRQ counts 0 since boot (6.7 h): no phantom edges seen

Question
: Does pm8941_pwrkey/pm8941_resin produce phantom key edges (screen off by itself)?

Found
: Read-only, no suspend, USB charger online (chg=1) all along, temp 26-28 C. evtest on event0 (pwrkey), event1 (resin), event3 (gpio-keys) 08:08-08:30: no EV_KEY events. /proc/interrupts: pm8941_pwrkey (21) and pm8941_resin (22) at 0 on all CPUs after 6h37 uptime, so no edge at all since boot at 01:33, incl. while lab-used. No 'nobody cared'. Limits: author not using the phone in the window; screen was off (swaymsg probe printed 0, unreliable); sxmo screenoff lines not in journal at those times; DT nodes not read (kernel tree not checked here). Reading: the PMIC key lines are not the source of the author's symptom as far as measured; remaining candidates are software (sxmo idle blanking/proximity/other input) or an attended-use event. Backlog item stays open.

About
: deep-sleep


<a id="2026-11-19-surya-cmdline-source"></a>
### 2026-11-19-surya-cmdline-source

Date
: 2026-11-19

Brief
: surya boot-deploy: deviceinfo_kernel_cmdline, when non-empty, is used alone; else generate-kernel-cmdline reads kernel-cmdline.d. Never both, no doubling

Question
: Which kernel cmdline source does Nura's boot-deploy read on surya, and do both together double it?

Found
: Read only, no reboot. /usr/share/boot-deploy/boot-deploy-functions.sh get_cmdline(): if deviceinfo_kernel_cmdline is non-empty it is the cmdline (the _append variable is deprecated, warned); otherwise generate-kernel-cmdline builds it from kernel-cmdline.d files. The two are exclusive, so lpoco-layer-pack writing both does not double: deviceinfo wins and the .d files are then ignored. Phone now: /etc/deviceinfo has no cmdline line, /usr/lib/kernel-cmdline.d holds 00-base.conf (quiet) and 20-plymouth.conf; /proc/cmdline shows exactly those, once, plus fstab-derived pmos_boot_uuid/root_uuid/rootfsopts. Consequence: set only one; if deviceinfo is also set, the .d files are silently dropped. Not read: the generate-kernel-cmdline directory list (binary); /etc/kernel-cmdline.d is named by the boot-deploy warning.

About
: deep-sleep


<a id="2026-11-19-calls4-boot-nothing-arms-pmic-wdt"></a>
### 2026-11-19-calls4-boot-nothing-arms-pmic-wdt

Date
: 2026-11-19

Brief
: Booting calls4 arms nothing: pm8916_wdt is watchdog1, PON S2_CTL2 (0x857) stays 00; calls+ back healthy

Question
: Is booting calls4 risky by itself: does anything arm the PMIC watchdog?

Found
: On calls+: no systemd watchdog config, no holder of /dev/watchdog*, 0x857=00. One-shot try of calls4 (64 s): pm8916_wdt registered as watchdog1 (qcom_wdt stays watchdog0; way-back picks by identity), 0x857 still 00, way-back check ok; one bt-no-controller-crash fail (1 line). Return by lpoco lab phone reboot: calls+ healthy, suite 20261119-135028 (86 pass, 0 fail).

About
: deep-sleep


<a id="2026-11-19-initramfs-stuck-read-only-look"></a>
### 2026-11-19-initramfs-stuck-read-only-look

Date
: 2026-11-19

Brief
: calls4 was not stuck in the initramfs: it boots to a full system, up and answering by 14:48 UTC; ssh port open, 23 closed

Question
: Is surya stuck in the initramfs after the calls4 try? Which channels answer?

Found
: Read-only look 2026-11-19 15:48 CET, nothing changed. Host saw 18d1:d001 'Qualcomm SM7150 Device' serial postmarketOS: one config, CDC NCM only (no mass storage, serial or log); it re-enumerated at 15:47:45 and 15:48:08 (booting systemd re-creates the gadget). 172.16.42.1 pings (1.8-3.8 ms), tcp 22 open, 23/2323/8080 closed; no ttyACM/ttyUSB. lpoco lab phone sh/root answered: kernel 7.1.0-sm7150-calls4+, boot 1b066a91 from 14:48:04 UTC, full systemd to Graphical Interface, cmdline initrd=initramfs-calls4, so the initramfs was passed. Earlier 'no answer' and the initramfs gadget were the boot window (or the earlier state before a cycle). Previous boot (calls+ dc2066a4) ended cleanly 14:32:00 UTC (reboot, sshd stopped); pstore console-ramoops from it is the old calls+ run, no panic. Not known: why calls4 sat unreachable on 2026-11-19 run 3 for 10 min, and whether this boot was a power cycle or boot counting; the earlier boots 14:06-14:25 are in journal -2..-4. Phone is now on calls4+ (the try), not the kept calls+; boot counting returns it.

About
: deep-sleep


<a id="2026-11-19-calls4-after-power-cycle"></a>
### 2026-11-19-calls4-after-power-cycle

Date
: 2026-11-19

Brief
: After the author's power cycle surya runs calls4+ healthy (88 pass, 0 fail); the failed calls4 boot left no journal or pstore

Question
: What did the failed calls4 boot leave, and what kernel is the phone on after the power cycle?

Found
: 2026-11-19 14:50 UTC, read only plus lpoco lab suite run. Kernel is 7.1.0-sm7150-calls4+ (not calls+): boot 1b066a91 from 14:48:04 UTC, bootctl Current Entry pmos-calls4.conf, cmdline initrd-calls4. Suite 20261119-145029: healthy, 88 pass, 3 known gaps, 9 not measured, 0 fail (no SIM). Left of the failed boot: journal boots end at 14:32:00 (calls+, clean stop) and the next starts 14:48:04, so the failed calls4 boot wrote no journal; /var/lib/systemd/pstore holds only console/pmsg-ramoops of the calls+ run (14:31), no panic; /sys/fs/pstore empty (no crash this boot). lpoco lab kernel log prints nothing. Boot entries on /boot: pmos-calls4+0-1.conf (counter 0 left, 1 tried, file stamped 2000-01-01) and pmos-calls4-dt+0-1.conf. So the black screen was before userspace logging, or the boot did not complete the first time; the same image booted fully after the cold power cycle. Not known: why the first boot hung (hypotheses: a power-state the warm reboot left, not the image); no calls4 retry made.

About
: deep-sleep


<a id="2026-11-19-calls4-failed-boot-read"></a>
### 2026-11-19-calls4-failed-boot-read

Date
: 2026-11-19

Brief
: The failed calls4 boot left no trace; calls4 ran healthy after a cold start; phone rebooted back to calls+, healthy, way-back check ok

Question
: What did the failed calls4 boot leave, and is surya clean to go back to calls+?

Found
: 2026-11-19 14:50-14:56 UTC. way-back.sh check on calls4+: watchdog, RTC, ramoops, pstore ok; note: qcom_wdt is the STOCK module there (stops the watchdog in suspend), so calls4+ had no patched module - a suspend on it would have no way back. Journal: boot -1 (calls+) ends 14:32:00 clean, boot 0 (calls4+) starts 14:48:04; no boot between, so the failed boot wrote no journal. pstore: only console/pmsg-ramoops of the calls+ run (14:31), no panic; /sys/fs/pstore empty. Boot counter: pmos-calls4+0-1.conf (0 left, 1 tried); bootctl Current Entry pmos-calls4.conf. lpoco lab kernel log prints nothing (the subcommand takes no name). Suite on calls4+ 20261119-145029 healthy, 0 fail. Then reboot (fuse armed beforehand, systemctl reboot): up on 7.1.0-sm7150-calls+ (kept), suite 20261119-145500 healthy 88 pass 0 fail, way-back check ok including patched qcom_wdt keep_armed_in_suspend=N. Conclusion: no evidence of a calls4 fault in the image; the first hang is unexplained (nothing recorded before userspace). Next time calls4 is tried, arm a console or ramoops path that survives a hang. No retry made.

About
: deep-sleep


<a id="2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus"></a>
### 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus

Date
: 2026-11-19

Brief
: The calls4 'hang' was the reboot OUT OF calls+: the phone froze after a clean userspace stop, USB still up, calls4 never selected; no initramfs trace could have caught it

Question
: What would capture the next occurrence of the failed calls4 boot (initramfs console, serial, ramoops, earlycon, ESP hook, boot counting) - and what exactly hung?

Found
: Read-only, 2026-11-19, nothing changed. (1) Host USB log (journalctl -k --utc on the lab machine, port 3-1): the calls+ boot -2 (phone journal 14:25:48-14:32:00 UTC, clean stop) enumerated d001 at 14:25:41, re-enumerated at 14:25:54 (device 38, the switch_root pattern every normal boot shows 12 s apart) and then device 38 stayed connected, no disconnect, until the author's power cycle at 14:47:45. After 14:32:00 the host saw NO new enumeration: the gadget of the stopped calls+ stayed pulled up for 15 min, the SoC frozen, black screen. The 'initramfs gadget 18d1:d001 postmarketOS' the Top Coordinator saw is the same ID the RUNNING system uses (the initramfs and systemd both make it), so it did not show an initramfs. (2) Counter arithmetic: the boot loader decrements 'tries left' before the kernel starts (UAPI spec); pmos-calls4+0-1 means ONE boot of calls4 was counted, and the 14:48:04 cold boot is it (it booted fully, journal and suite fine). So the frozen boot never reached systemd-boot's entry choice: calls4's kernel and initramfs never ran. (3) The earlier questions fall away: why no stock fallback (the entry was never tried), why no journal/pstore/ESP log (calls4 never ran; calls+ stopped clean at 14:32:00). (4) Where it froze: after userspace shutdown, in the kernel's reboot or the reset into the boot chain (PSCI/PMIC/firmware) - not known which. systemd's RebootWatchdogSec defaults to 10 min yet the freeze lasted 15 min, so either the APSS watchdog was not armed in systemd-shutdown (the phone's /dev/watchdog0 and its timeout were not read at that moment) or a bite cannot reset this freeze (as at 13:58 on 2026-11-18: pretimeout fired, no reset) - not known yet. (5) pstore: /var/lib/systemd/pstore/console-ramoops-0 (5.7 KB) survived the power cycle (RAM kept across the long-press reset), but its tail stops at kernel time 142 s with no shutdown line - the console ring does not hold the reboot path, so it cannot answer where it froze; mtime 14:31:30 and the boot it belongs to are not settled. (6) Channels for a hang INSIDE a try kernel or its initramfs: pmos.debug-shell is the only built-in one and it halts the boot (never unattended); a serial console (earlycon / console=ttyMSM0 on uart8) needs a cable no one has (tad q hardware is empty); ramoops needs a reset that keeps DRAM (a panic, a bark, a PMIC hard reset - the author's power cycle did keep it); the lab's own 5-minute hook (lab-tools devlab/src/kernel.rs TIMEOUT_HOOK) writes to the ESP only after 300 s and only from the initramfs, so a hang before the initramfs or during the first minutes leaves nothing - the ESP (FAT) is the one store that survives a power cycle with no reset help. Not known: whether the reboot freeze repeats on calls+ (about 1 in 10 reboots today: one freeze, the others returned) or is tied to the try (reboot right after kernel try's install).

Sources
: uapi-boot-loader-spec-boot-counting,nura-wiki-initramfs-inspecting,kernel-doc-ramoops,systemd-system-conf-rebootwatchdog

About
: deep-sleep


<a id="bite-pon-and-calls4-choice"></a>
### bite-pon-and-calls4-choice

Date
: 2026-11-19

Brief
: 0x03 = HARD_RESET+SMPL; the fuse arms the APSS wdt, never the PMIC one; the one try of calls4 was spent by the boot, so any reset lands on calls+

Question
: Would a pm8916-wdt bite read as PON 0x03, and why did calls4 not boot after the reset?

Found
: The reset was an APSS qcom_wdt bite (pick_wd refuses the PM8916 node), not a PMIC bite: POFF 0x00 has no PMIC_WD bit. PON_REASON1 0x03 = bit0 HARD_RESET + bit1 SMPL (qpnp table, ffs-1). What an APSS bite leaves on PM6150 is not known yet: settle by comparing with a plain reboot. calls4 not chosen: kernel try boots pmos-calls4+1-0, systemd-boot counts it to +0-1 and it sorts last, so every later reset boots calls+; the program's belief 'after a bite the next boot is a pm8916_wdt kernel' is false with one try. The pon_reason check (bite_seen) looks for strings the script never prints. Details: material README.

Sources
: qpnp-power-on-android-msm,linux-v7-3-pm8916-wdt

About
: deep-sleep

Material
: research/deep-sleep/2026-11-19-bite-pon/


<a id="surya-way-back-copied"></a>
### surya-way-back-copied

Date
: 2026-12-23

Brief
: The kept image and both U-Boot images have a second, checked copy on the lab machine; it is on the same disk, the only one there

Question
: Is there a second, checked copy of surya's way back, and what does it guard against?

Found
: Copied on 2026-12-23 with cp --reflink=never (btrfs: a plain cp would share the original's blocks) to ~/.local/share/devlab/xiaomi-surya/way-back/, files read-only, SHA256SUMS beside them: the Nura image 20261030-1151 (202298d9...1c85), U-Boot huaxing (279902a1...e5e4) and tianma (452d55e3...5545). All three hashes OK read back from the disk; the image compared byte for byte with image-fresh-stock and shares no block with it; its huaxing device tree is a43d069d0a49adcd, the known one. The originals were only read.
The copy in surya-audio/image/ under the same name is NOT a copy: f0261713..., written since its download.
Bound: the lab machine has one disk (nvme0n1), so this guards against a deletion or a damaged file, not against the disk's loss. The image holds firmware with no licence to pass on, so it goes to no public place. A copy on another disk needs a person to plug one in.
The reflash is written in procedures/way-back-to-the-kept-image.md, from the retired flash.sh and devlab's flash.rs: U-Boot to boot, the image to userdata, nothing else. Not run on the phone in this form.

About
: surya-stock-image-second-copy


<a id="surya-kernel-topics-equal"></a>
### surya-kernel-topics-equal

Date
: 2026-12-23

Brief
: Surya's running kernel is four topics on sm7150-mainline's tree; assembled, its tree equals 29d92793b

Question
: Which topics make surya's running kernel, and do they give the same source?

Found
: Four topics on fd78d17954a8 (the tip of sm7150-mainline's v7.2 branch when it was cut) take the place of the nine commits in a line up to 29d92793b: topic/surya-wcd9375-sound f80af642f (cadeb5a68, 7089300651, 12102e524, 413fc07dd, c93385cd9), topic/sm7150-lpass-lpi-swr-data f229a360f (35f292752), topic/tas2562-i2s-slot-and-volume 4f34c5fab (c2815377c, 2e6c6521d), topic/surya-voice-calls 8a91c800a (29d92793b, by pulpoff, on the first topic because it extends its device tree).
rhizoid 0.4.0 assemble running --reproduces 29d92793b: reproduces=equal, tag int/surya/running/fd78d17954a8/1, commit f36afe6d2; both trees are af3dc60f6. Every commit has the same stable patch-id, author, author date and message as the one it stands for. None of the nine carries a Signed-off-by, so there was none to keep; one is needed before any goes upstream.
The topics are pushed to linux-phone-oco/linux. The old branches (feat/, dt/, fix/, test/surya-*) are left.
Not built yet at this record.

About
: surya-kernel-split-into-topics


<a id="surya-debian-pieces-fit"></a>
### surya-debian-pieces-fit

Date
: 2026-12-23

Brief
: Surya's firmware and sensor daemon are Debian packages; they and our files install and verify in an arm64 trixie root; the plan's 180 degree rule must not be carried

Question
: Do surya's packages and files fit Debian trixie on arm64, and what did the plan miss?

Found
: Built and checked on the lab machine, no phone (surya-lab debian/ and rootfs/).
Packages, each built twice with the same bytes: firmware-xiaomi-surya 2026.05.17+git971dfbf-1 (sha256 10de51b8...7057, never published) and hexagonrpcd-sns 0.5.0+24.g40e5041-1 (69b1770a...4fee), kept in ~/.local/share/devlab/xiaomi-surya/packages/.
debian/check.sh, from a fresh root of the official trixie arm64 image: both install beside Debian's packages; testing brings exactly tqftpserv 1.3-1, iio-sensor-proxy 3.9-1 and libssc2 0.4.4-2.1, no dependency of theirs from there; systemd-analyze verify is silent on our three units, q6voiced with our setting, and Debian's modem, sensor and network units; the udev rules verify; the writable sensor copy is made, owned by fastrpc, and a second start leaves what the DSP wrote; the daemon runs under emulation as far as its options. It ran in an unprivileged user namespace: nothing was registered on the lab machine.
What the plan (docs research surya-on-debian) had otherwise, read from the kept image 20261030-1151:
1. There is no 180 degree udev rule in the image. The turn is in the firmware's sensor registry, set by the firmware repository's newest commit 971dfbf ('Set mount matrix'); the image's surya files equal that commit byte for byte. Taking 971dfbf AND a rule would turn it twice. So: 971dfbf, no rule.
2. A rule the plan did not list is needed: iio-sensor-proxy 3.9 asks a sensor hub only for light and compass; the image switches accelerometer and proximity on by a rule of postmarketos-base-ui. Ours: 90-surya-sensors.rules.
3. wireless-regdb belongs in the root's packages: the image has it, no Debian package named so far brings it.
4. qcom-phone-utils: q6voiced's device is set by a drop-in. qbootctl.service is enabled by Debian and must be switched off by the part. zz-qcom-bootimg writes the boot partition on a kernel install only if the command line holds mobile.model=: surya's must never.
Not known yet: that any of it works on the phone; whether Debian's ath10k firmware-5.bin (fef6539e..., another file than the image's 0bf0888b...) works with surya's board file.

About
: surya-debian-packages-and-files


<a id="surya-kernel-topics-built"></a>
### surya-kernel-topics-built

Date
: 2026-12-23

Brief
: Surya's kernel builds from its topics with the running configuration, no error or warning; its files are kept; not booted

Question
: Does the kernel assembled from surya's topics build with the running kernel's configuration?

Found
: Tag int/surya/running/fd78d17954a8/1 (tree equal to 29d92793b) with kernel/surya.config after olddefconfig, LLVM=1, clang and LLD 23.1.7, fixed build user, host and date: make Image.gz modules dtbs ended 0, no error, no warning, 838 modules, release 7.1.0-sm7150-calls+ as the running kernel says.
Image.gz 6375f99d...8d8b; sm7150-xiaomi-surya-huaxing.dtb ed6fce64...7107; tianma f0d11ffd...55b5; modules.tgz 8c8e2987...e355. Kept with config and System.map in ~/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/.
Not the phone's own kernel byte for byte, nor compared with it: that one was built with an older clang and its files are not on the lab machine. Same source and configuration, another compiler version. Not booted; built once, so not shown to repeat byte for byte.

About
: surya-kernel-split-into-topics


<a id="surya-fastboot-serial-read"></a>
### surya-fastboot-serial-read

Date
: 2026-12-23

Brief
: Surya's fastboot serial is fcbd04b4, read with product=surya in one answer on 2026-11-05; dc21014b was the chip number in hex, a guess

Question
: Which serial does surya have in its bootloader, where did the other come from, and what checks the product?

Found
: fcbd04b4. On 2026-11-05 `fastboot getvar all` answered product=surya and serial fcbd04b4 in one answer (docs session log first-fastboot-probe). On 2026-12-23 the lab machine's kernel saw 18d1:d00d with serial fcbd04b4 on port 3-2 at 03:01:47 and 03:11:30, and between them, on the same port, the old system (18d1:d001, "Qualcomm SM7150 Device"), which the read-off then read.
WHERE THE WRONG ONE CAME FROM: dc21014b is /sys/devices/soc0/serial_number (3693150539) in hex. On 2026-11-17 it was written into surya-fastboot-serial as "likely, not yet read from fastboot"; nobody had looked in the November log, which held the answer. Later pages repeated it.
The old system itself says neither: its USB serial is the word postmarketOS, its command line has no serial, and the read-off holds none. So a running phone and the phone in its bootloader are tied by the cable and by product, not by a common number.
WHAT CHECKS PRODUCT: nothing in lab-tools. fastboot state prints it; fastboot boot and flash reach the phone by the manifest's serial and compare nothing else. walleye's osfact declarations do ask getvar product. Filed: docs fastboot-asks-the-product (lab-tools).

About
: surya-fastboot-serial


<a id="surya-tables-laid-by-idealkb"></a>
### surya-tables-laid-by-idealkb

Date
: 2026-12-23

Brief
: idealkb lays its part of tables.toml in surya-lab again; composed pages have a table; hardware can no longer be about a part until idealkb frees that rule

Question
: What does it take to let idealkb lay its part of tables.toml in a device base, and what changes?

Found
: Done on idealkb 0.40.1, in this order:
1. Compared the marked part with the release: ours lacked only things (turns, hardware, composed_pages, four rules, comments); it had no field of its own.
2. Outside the markers: our copies of turns and hardware were field for field the release's, and taken out, with the rules decisions.supersedes, decisions.amends, decisions.tracked_by and turns.after. Kept: the *.about rules, decisions.research, the device part, turns.about.
3. own = [] in idealkb.toml, its [why] gone; records/backlog.sql left own too (only help texts differed).
4. bin/follow.sh . 0.40.1: the first run ends 3 (our copies replaced, as wanted), the second 0.
Checked: 13170 rows before and after, tad check and make verify pass; turn, hardware and composed-page record (composed-page had no table before).
CHANGED FOR THE WORSE: the release's rule hardware.about -> backlog stands inside the marked part, and tad asks every rule of a field at once, so our wider rule (backlog or parts) no longer helps: a hardware row about a part is refused. This base has no hardware row. A base that has some must look first.
The key machine in idealkb.toml is read by ikb but missing in its schema, so land refuses the file; landed with LAND_SCHEMA_OK=1. Both told to idealkb's owner, 2026-12-23.

About
: surya-tables-from-idealkb


<a id="surya-small-image-facts"></a>
### surya-small-image-facts

Date
: 2026-12-23

Brief
: Nothing on the phone stands in a direct start's way as far as it can be read: dtbo is empty, vbmeta asks no check; only gadget functions and the watchdog are modules

Question
: What must surya's small image hold, and what on the phone could stop it?

Found
: Read from the phone's own partitions and boot log (read-off 2026-12-23) and from our kernel; nothing was sent to the phone.
dtbo: 25165824 bytes, all zero: no overlay table, so the bootloader has nothing to lay over an appended device tree. vbmeta: AVB0 header with flags 3 (hashtree and verification disabled). recovery: an Android image with header version 2, a 17.8 MB kernel and a 14.3 MB ramdisk: another system's, so this bootloader is built to start Linux from such an image. boot: header version 0, kernel 0x8000, ramdisk 0x1000000, tags 0x100, page 4096, no ramdisk.
Our kernel's USB path (dwc3-qcom, qusb2 and qmp PHYs, gcc, rpmh regulators and clocks, interconnect, type-c, role switch) is built in; modules are only libcomposite, u_ether, u_serial, the usb_f_ functions and qcom-wdt. The old system's ramdisk carries just such gadget modules and raises NCM with the same kernel source.
Not known: that the bootloader takes an unsigned image from memory or from boot; when nothing watches, before qcom-wdt is loaded.

About
: surya-bare-root-first-boot


<a id="surya-small-image-emulated"></a>
### surya-small-image-emulated

Date
: 2026-12-23

Brief
: The small ramdisk starts on an emulated arm64 machine: kernel 7.1.0-sm7150-calls+ loads its six .zst modules and makes the ECM and ACM gadget; no watchdog, USB or device tree there

Question
: Does surya's small ramdisk start with the kept kernel before any phone sees it, and does its busybox insmod read .zst modules?

Found
: Yes to both. On QEMU virt: init runs, qcom_wdt, libcomposite, u_serial, usb_f_acm, u_ether, usb_f_ecm load, acm.usb0 and ecm.usb0 are made with our gadget strings, no storage mounted; NO UDC there, so usb0 does not come up and telnetd cannot bind, yet init says telnetd and ready. busybox 1.37.0 of lab-tools' pinned nixpkgs loads a .ko.zst as it is. Not shown: the bootloader, our device tree, the watchdog, USB, any petter.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-emulated/


<a id="surya-start-shell-emulated"></a>
### surya-start-shell-emulated

Date
: 2026-12-23

Brief
: The start program's real shell and lease work on surya's ramdisk under QEMU; this kernel has no watchdog attributes in sysfs

Question
: Do osfact's shell and lease keeper work with the small image's init, and what can the run read of the watchdog?

Found
: Yes: osfact 0.48.0 device::Live and lease::Keeper speak with the image's telnetd (busybox 1.37.0, kernel 7.1.0-sm7150-calls+), and the deadline in /run/surya/lease was renewed. CONFIG_WATCHDOG_SYSFS is not set, so watchdog0 has no identity, timeout or state files: the run reads the driver from the device link and whether a process holds /dev/watchdog0. Not shown: a real watchdog, the petter, USB.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-start-shell/


<a id="surya-debian-how-it-stands"></a>
### surya-debian-how-it-stands

Date
: 2026-12-23

Brief
: Surya's move to Debian: small image and its start program are ready but for lab-tools' petter, restart tool and init feature; the root waits for osfact; our system has never started on the phone

Question
: Where does surya's move to Debian stand, what waits on whom, and what must never be done?

Found
: WHERE IT STANDS, 2026-12-23, 06:30. Our own system has never started on the phone.
DONE: device.toml cleaned; the kernel as four topics, built (surya-kernel-topics-built); Debian packages and files by part, checked in an arm64 trixie root of 2026-12-18 (debian/, rootfs/); everything only the phone holds read off it, all sums equal (read-off/2026-12-23); its fastboot serial, fcbd04b4 with product surya (surya-fastboot-serial-read); the small image packed WITHOUT the petter (#527) and the program that starts it from memory twice (#528), tested with stand-ins and an emulated machine.
KEPT ON THE LAB MACHINE, ~/.local/share/devlab/xiaomi-surya/: way-back, packages, kernel, read-off (private), small-image. One disk holds them all.
WAITS:
- the first start from memory: lab-tools' lease-petter-shared, reboot-to-a-word-shared, init-starts-a-program. Then: the petter's line into the image, image_sha256 in device.toml, the dry run, then the author with the phone in fastboot: procedures/start-from-memory.rs, about 10 minutes.
- the Debian root in a virtual machine: osfact's landings 3, 6 and the USB piece; what it must show is debian/first-start.md, what surya's parts say is on surya-osfact-parts.
- the author's disk or stick, 8 GB, for way-back and read-off: before the first start of the root and the wipe.
- orchestration: sound checks without a session.
AGREED: walleye's lane makes USB access, surya the Debian modem part; four packages from forky by name; surya's own address 172.16.44.1, never the old system's 172.16.42.1; if the bootloader refuses, only boot is written, on the author's go.
NOT KNOWN: whether the bootloader starts our image; whether USB comes up by our init (ECM); whether the petter restarts surya; whether the old system reaches the bootloader by command.
NEVER: a 180 degree sensor rule beside firmware 971dfbf; mobile.model= on the command line; surya-audio/image/ as a way back; the nopetter image on the phone; opening a watchdog whose driver is not qcom_wdt (opening arms it; the PMIC one left a restart loop in November).

About
: surya-debian-packages-and-files


<a id="surya-modem-units-read"></a>
### surya-modem-units-read

Date
: 2026-12-23

Brief
: qrtr-tools stays out of surya's root: the kernel has the name service built in and qrtr-ns only sleeps beside it; rmtfs and tqftpserv only read the phone's partitions

Question
: Which of Debian's modem and network units does surya's root need, and do any write to the phone's partitions?

Found
: Read 2026-12-23 after osfact's builder started a Debian root with surya's files in a virtual machine (docs research debian-root-first-start-in-a-virtual-machine).
qrtr-ns: the kernel has the QRTR name service built in (net/qrtr/ns.c; CONFIG_QRTR=y in ours and in walleye's). Beside it Debian's qrtr-ns (1.1) goes dormant: it finds the port taken, says so and sleeps (qrtr commit 7bd5cf3, 2020); walleye's runs 42 and 44 saw it alive to the end. Its authors dropped it as superseded (3edda0e, 2025-11-21). So it does nothing on surya, and the package is left out: rmtfs, tqftpserv and their units do not name it, and the old system, whose modem worked, had qrtr-libs alone. Whoever wants qrtr-lookup adds the package.
CORRECTED the same day: this row first said it could not start beside the kernel's and would fail on the phone; that was read off the kernel alone. In the virtual machine it failed because Debian's cloud kernel has no QRTR (CONFIG_QRTR is not set; its log: address family not supported), and tqftpserv most likely for the same reason: that machine says nothing about the modem's services.
rmtfs 1.3-1: only rmtfs.service is enabled (-r -P -s: reads the modem's partitions, writes nothing to them), started by a udev rule when its memory device appears; rmtfs-dir.service, which serves copies from a folder, stays off.
tqftpserv 1.3-1: tqftpserv-populate-readwrite mounts persist once, read-only, and copies rfs/msm/mpss from it. The phone's persist is clean (dumpe2fs on the read-off), so even its journal is not replayed: nothing is written.
dnsmasq Requires and is ordered after network-online.target; with NetworkManager in the root that means NetworkManager-wait-online, so the cable's address would wait for Wi-Fi. No other unit of these packages asks for that target: it is kept off.
Not known: any of this on the phone; how long the address takes there.

About
: surya-debian-packages-and-files


<a id="surya-petter-emulated"></a>
### surya-petter-emulated

Date
: 2026-12-23

Brief
: On emulated machines the released petter held what was tried of its contract, guarded and not; killed while holding, the emulated imx2 watchdog ends the machine

Question
: Does lpoco-lease-petter v0.1.0 keep its contract in our ramdisk and with a watchdog, and does the watchdog end the machine when the petter dies?

Found
: Unguarded (our kernel, QEMU virt): the UNGUARDED line read by petter.rs, a lease not read (renewed in the 180 s run), restart at the window (125 s, 181 s for 180). Guarded (Debian 6.12 on imx8mp-evk, imx2-wdt): GUARDED with three fields, held past the window, lapse after let go, a too-far deadline refused, the hard limit, a wrong driver arms nothing, and a killed petter is followed by the watchdog's reset. Each refused lease was said twice (from the source: without --root both lease places are one file). restart2 restarts the machine. Not tried: a watchdog taken late, --root, a lease that is no file, a line missing an option. No phone is shown.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-petter/


<a id="surya-first-root-starts"></a>
### surya-first-root-starts

Date
: 2026-12-23

Brief
: surya's trial root (core, way-back, usb access) starts in a virtual machine and holds first-start.md, but health; osfact's Debian lacks udev

Question
: Does surya's first Debian root, made by osfact 0.54.0 from the lab's parts, show what debian/first-start.md asks in a virtual machine?

Found
: Packed twice equal (38f2832a506b), osfact verify 16 of 16, running with no failed unit; keys and id made at first start, kept at second, different in two copies; key only; usb0 172.16.44.1 with the lab machine's lease after 23 s; way-back set; no path to the boot partition. Health (package put in by hand) says fail for absent hardware: 35 of 82. osfact's distributions/debian has no udev: named in parts/core. Not the root for the phone: no health check in it.

About
: surya-bare-root-packed

Material
: research/surya-bare-root-packed/2026-12-23/


<a id="surya-kernel-is-a-deb"></a>
### surya-kernel-is-a-deb

Date
: 2026-12-23

Brief
: Surya's kernel with its modules is a Debian package from the kept build, twice equal; in an arm64 trixie root its modules resolve in the right order

Question
: How do surya's kernel modules get into its Debian root?

Found
: linux-xiaomi-surya 7.1.0+fd78d17954a8.1 (sha256 e4e8ef90...c15b, 26 MB, 838 modules, both device trees), made by debian/pack-kernel.sh from the kept build running-fd78d17954a8-1 with lpoco-layer 0.62.11: twice the same bytes. Installed in an arm64 trixie root under emulation: qcom_q6v5_pas, ath10k_snoc, qcom_wdt, fastrpc, usb_f_ecm and snd_soc_wcd937x_sdw are found, depmod has nothing to say, and qcom_pd_mapper stands before qcom_q6v5_pas in the load order, as surya-pd-mapper.conf asks.
Seen on the way: lpoco-layer wants the release's own content under --kernel-build's modules/. A folder named by the release in it installs without a word one level too deep, and no module is found: "installed" alone showed nothing.
The layer's xiaomi-surya-config is not used: rootfs/ has its files, and it depends on qrtr, hexagonrpcd, q6voiced and pd-mapper, which are no Debian packages by those names.
Not shown: a start of this kernel from this package, on any machine.

About
: surya-osfact-parts


<a id="surya-petter-started"></a>
### surya-petter-started

Date
: 2026-12-23

Brief
: The generated init starts the petter from the packed image and restarts on its end, emulated; a new boot answering at the image's address had been read as the image staying up

Question
: Does surya's packed image start the petter by its init, and does the start program read it through both starts?

Found
: Yes on QEMU virt, unguarded: started at 3 s, UNGUARDED, own restart at 180 s, both starts read; a killed petter is followed by 'ended (137)' and a sysrq restart in 3 s; qcom-wdt not listed or failing still starts it; without usb0 the init still says ready. Found: a second boot of the image at the same address was taken for the first staying up; an uptime gone back is now another boot. Not shown: a phone, a watchdog, USB, the bootloader.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-petter-started/


<a id="surya-first-from-ram"></a>
### surya-first-from-ram

Date
: 2026-12-23

Brief
: Surya's small image starts from memory and is guarded; the old system's reboot to bootloader did not reach fastboot in 60 s, so the lease lapse was not tried (outcome b)

Question
: Does surya's small image start from memory, come back, and restart itself when its lease lapses?

Found
: Run of 2026-12-23 14:52-14:54 by surya-keeper, program start-from-memory.rs at 9140f8c, outcome (b), used the go of item surya-small-image-started. Measured (the program's lines and the run's files): battery as the bootloader said it 3757 mV at the lease step and 3751 mV before the start, soc-ok yes, floor 3700; left fastboot 3 s after the start, on USB as 1d6b:0104 after 9 s; answered on 172.16.44.1 3 s after fastboot boot returned, 8 s after its kernel began, as surya-small 7.1.0-sm7150-calls+; petter GUARDED on /dev/watchdog0, driver qcom_wdt (17c10000.watchdog), at 5.0 s of its uptime; lease written once; image restarted by command; old system's words read by 14:53:14, and /sys/fs/pstore and /var/lib/systemd/pstore gave no file, so the last start's words are not kept; then systemctl reboot --reboot-argument=bootloader and no fastboot serial within 60 s; old system seen by ssh at 14:54:15. Kernel log of the image: arm-smmu context faults (SID 0x800) between 2.3 and 3.2 s, DSI PLL lock failed, a630_sqe.fw and touch firmware not found. Read on the lab machine, not on the phone: the running kernel's DTBs declare mode-bootloader 0x02 on qcom,pm8998-pon and its config has POWER_RESET_QCOM_PON=y. Not known: whether the old system restarted at all after that command (the program keeps neither the command's answer nor a boot id), why it did not reach fastboot, and why pstore was empty.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-first-run/


<a id="surya-word-misses-abl"></a>
### surya-word-misses-abl

Date
: 2026-12-23

Brief
: surya restarted normally on systemctl's bootloader word but came up as the old system; not settled: restart2 is tried next, then the IMEM word Xiaomi's kernel also writes

Question
: Why does surya's restart not reach its bootloader by command, and what else could?

Found
: Not settled. Measured 2026-12-23: `systemctl reboot --reboot-argument=bootloader` on the old system restarted it normally (34 s from the order to the next kernel's start, by the lab machine's clock; the phone's own clock was behind and misled at first) and the old system came up again. The qcom-pon reboot-mode driver is bound and mode-bootloader = 2 is in the device tree. PMIC register 0x88f read 00 in the boot that followed: never written, lost in the reset, or cleared by the bootloader. systemd's known ways to lose the word were not there in that next boot: no /run/initramfs/shutdown, no kexec kernel loaded.
From the sources: systemd 261 writes the word itself to /run/systemd/reboot-param and calls RESTART2 with it. Our kernel writes the same bits as Xiaomi's kernel to 0x88f; Xiaomi's (surya-q-oss, msm-poweroff.c) also writes 0x77665500 to IMEM at 0x65c, programs a hard PMIC reset and resets by PS_HOLD, not PSCI. Which of the two Xiaomi's bootloader reads is in closed code. walleye reaches its bootloader by reboot(2) RESTART2 with the word, through the same driver, on another phone and bootloader.
Next, in this order: restart2 on the old system, 0x88f read before and after; if the old system comes again, a kernel that writes the IMEM word too; Power and Volume Down by hand only when both have failed.

About
: surya-small-image-started


<a id="surya-restart-loses-words"></a>
### surya-restart-loses-words

Date
: 2026-12-23

Brief
: Both kernels name the same ramoops with a console part and nothing moved the files away: today's ordered restarts lose the words; six ends in November kept them, which kind is not known yet

Question
: Why were no words of the small image kept over its restart?

Found
: Read on the phone and in the run's kernel log, 2026-12-23. Both kernels (our small image and the old system) name the same region, ramoops@9d800000, 4 MiB: record 512 KiB, pmsg 2 MiB, console 1 MiB; both say "Registered ramoops as persistent store backend" and enable the console part. The old system's systemd-pstore did not take files away before the run read them: the run found /sys/fs/pstore empty in the boot that followed our image, and in the boot after the old system's own ordinary restart systemd-pstore was skipped because it was empty. So these restarts lose the words. In November they were kept: the old system's journal has six archived console-ramoops-0 (four on 2026-11-18 between 19:04 and 19:06, two on 2026-11-19); which kind of end came before each is not known yet. The kernel's restart mode is `cold` (/sys/kernel/reboot/mode), PSCI 1.1.
What follows: no ending of a start may rest on kept words until they have been seen kept once over that very kind of end. The image's log is taken over its shell while it lives.
Not tried: a warm restart. On this chip a warm reset with the download flag set may end in a dump mode that needs hands (inferred, not measured); the flag reads `off` on the old system, not read on our image.

About
: surya-small-image-started


<a id="surya-to-fastboot-emulated"></a>
### surya-to-fastboot-emulated

Date
: 2026-12-23

Brief
: Emulated, the released restart2 says its dry run word for word and restarts; the kept image's one start runs through the program and ends unguarded (c)

Question
: Does the program for the way to fastboot and the lease start hold against the released restart2 and the kept image, without a phone?

Found
: Yes, for what can be asked there. The released restart2 in the kept image answered --dry-run with 'restart2: dry run: sync, then reboot(RESTART2, "bootloader")', the words the program requires, and restarted the machine. The one start of the program on the kept image ran through: started, UNGUARDED (no watchdog there), the image's log kept at each look, ended at its window, outcome (c), two kernel starts. Not shown: the phone's bootloader reading the word, the remount of surya's own root, busybox or the old system's sh running the send script.

About
: surya-small-image-started

Material
: research/surya-bare-root-first-boot/2026-12-23-to-fastboot-emulated/


<a id="surya-way-into-root"></a>
### surya-way-into-root

Date
: 2026-12-23

Brief
: Surya's root is entered from memory by osfact's pack and image-install's run into a tmpfs; one gap: the generated init has no hand-over to switch_root

Question
: How is surya's Debian root entered from memory with nothing written to the phone's storage?

Found
: The way in is a declared plan of the existing tools, no program of ours: surya's device.toml gets [install]; `osfact pack now` (0.57.0, the pin unchanged) writes boot.img, root.tar.gz and image-set.json; `image-install plan now`, then `run` boots the image from memory, pushes root.tar.gz into RAM, unpacks it into a tmpfs and enters it by switch_root. Nothing is written to the phone's storage. No overlay and no overlayfs module: a root that is pushed lives in the tmpfs itself. The petter is started by the image's init with `--root /mm`, stays alive over the switch and holds the watchdog; image-install keeps its lease (reach 90, period 30, hard limit 900) and lets it lapse at the plan's end. The root is up when root's sshd answers on 172.16.44.1; the run ends by `reboot` over ssh, or the lapse, and the old system comes back. One gap in the shared tools: the init `lpoco bringup` generates has no hand-over, and the telnet shell is not PID 1. Not run on any phone.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23/


<a id="surya-lease-lapse"></a>
### surya-lease-lapse

Date
: 2026-12-23

Brief
: surya's small image from memory, lease held past its window and let go, restarts by itself and the old system comes back (outcome a)

Question
: Does surya's small image restart itself when its lease lapses, and does restart2 bring the old system to fastboot?

Found
: Run of 2026-12-23 14:56:53-15:04:05 UTC by surya-keeper, start-from-memory.rs at dac261c, outcome (a), test run 20261223-145653. Read: restart2 behind a 30 s fuse brought the phone to fastboot about 11 s after the send; battery 3831 mV (old system), 3813 mV (bootloader); the image answered 8 s after its kernel began, petter GUARDED on qcom_wdt; the lease was written 9 times and held it to uptime 249 s; 95 s after the renewals stopped it stopped answering; the old system was on USB 12 s after the image's gadget left. pstore gave no words after the petter's own restart either. So the layer 'the image restarts itself when the lab machine goes quiet' is shown on surya. Not shown: a kernel or petter that hangs (the watchdog's bite), the 900 s hard limit, whether the fuse stays armed in the bootloader.

About
: surya-small-image-started

Material
: research/surya-bare-root-first-boot/2026-12-23-lease-lapse/


<a id="surya-restart2-reaches"></a>
### surya-restart2-reaches

Date
: 2026-12-23

Brief
: restart2 reaches surya's fastboot where systemctl's bootloader order did not; why systemctl's word was lost is still not known

Question
: Why does surya's restart not reach its bootloader by command, and what else could?

Found
: SHOWN, 2026-12-23, the same old system and day: restart2 --command bootloader (reboot(2) RESTART2 with the word, after a sync and a read-only root) reached fastboot about 11 s after the send (run 20261223-145653, research surya-lease-lapse); systemctl reboot --reboot-argument=bootloader restarted it into the old system (run 20261223-145219, and a later try measured by boot time, 34 s from the order). PMIC 0x88f read 00 before the restart2 send. So the bootloader can be reached by command: neither the IMEM word nor the keys are needed for this way.
NOT SHOWN: why systemctl's word was lost. 0x88f was not read while the word was in it, in either way, nor after the restart2 one. restart2 also differs from systemd's order in more than the call: no services are stopped, and a watchdog fuse was armed (fastboot was reached before it could run out). Which difference matters is not known.
From the sources (surya-word-misses-abl): systemd 261 writes the word to /run/systemd/reboot-param and calls RESTART2 with it; our kernel writes the same 0x88f bits as Xiaomi's, which also writes 0x77665500 to IMEM at 0x65c and resets by PS_HOLD.

About
: surya-small-image-started

Supersedes
: surya-word-misses-abl


<a id="surya-root-enters-ram"></a>
### surya-root-enters-ram

Date
: 2026-12-23

Brief
: surya's packed root, unpacked into tmpfs and entered by switch_root in a VM, runs with no failed unit and touches no disk; 97 MB pushed, 265 MB unpacked (a trial, not for the phone)

Question
: Does surya's root.tar.gz, entered from memory as the phone would take it, come up and mount or swap nothing of a disk?

Found
: Pack c6120bb17c78 (root.tar.gz 9043e789, 96968972 bytes, rootfs d9377c01, boot the small image 1bff0dfc), packed twice equal in two separate runs. In qemu with Debian's cloud kernel: running, no failed unit, the [install.root] check status 0, no findmnt source under /dev, /proc/swaps empty, GPT generator masked, pm8916_wdt blacklisted, keys differ between two starts. debian/first-start.md marked line by line. Not shown: the phone, the push, the switch_root from the image's shell (no hand-over in the generated init), the petter across it.

About
: surya-bare-root-packed

Material
: research/surya-bare-root-packed/2026-12-23-ram/


<a id="surya-kmsg-outlives-the-switch"></a>
### surya-kmsg-outlives-the-switch

Date
: 2026-12-23

Brief
: A sender of /dev/kmsg started in surya's ramdisk shell outlives switch_root, systemd and the root's network restart (virtual machine); a panic's first lines got through

Question
: What tells us when surya's Debian root dies early, with no words kept over a restart and telnet gone at the switch?

Found
: SHOWN in qemu with surya's own kernel, the second image's ramdisk and the packed root (a STAND-IN hand-over): 'setsid nc -l -p 9002 < /dev/kmsg &' from the image's shell stays through switch_root, systemd's start, a restart of systemd-networkd and dnsmasq (run c) and a failed unit, and ends at systemd's shutdown. It carries the kernel's and petter's lines and systemd's early words; with printk.devkmsg=on systemd.journald.forward_to_kmsg=1 also journald's and a failed unit's. After 'echo c > /proc/sysrq-trigger' the first four lines of the panic arrived. The shared init need only leave running the processes it did not start. NOT SHOWN: the USB gadget on the phone (a panic's words need a USB transfer to complete), a link that goes down. netconsole: CONFIG_NETCONSOLE is not set in surya's kernel.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-log-stream/


<a id="surya-way-back-two-places"></a>
### surya-way-back-two-places

Date
: 2026-12-23

Brief
: surya's way back lies on two devices, the lab machine and the Pixel 2, one archive with the same sha256, read back after a restart; it guards against the loss of the lab machine's disk

Question
: Is there a second, checked copy of surya's way back, and what does it guard against?

Found
: Yes, on two devices since 2026-12-23. One archive holds the stock image, both U-Boot images, their SHA256SUMS and the page that says how to flash them: surya-way-back.tar.zst, 688858621 bytes, sha256 f1a46ab7ae5697d3ddcbd2eeeef0c63cfbfcdf7e3d4a7cccda968f2fddb0d98d. It was unpacked again on the lab machine and the three files matched their sums.
Where: the lab machine, ~/.local/share/devlab/xiaomi-surya/way-back-copy/ (the unpacked files beside it in way-back/); and the lab's Pixel 2, /data/local/tmp/surya-way-back/surya-way-back.tar.zst, its sum read on the phone before and after one Android restart (google-walleye-lab run 50, #2143, research walleye-way-back-copy; reported by walleye's coordinator, not read by surya's lane).
What it guards against: the loss of the lab machine's one disk. Not against the loss of both, which lie on one desk, nor against a factory reset or `fastboot -w` of the Pixel, which walleye's plan does not hold.
Not encrypted, on purpose: a key kept only on the lab machine would be lost with the disk this copy is for. The files are as downloaded and hold nothing private. They are never published, because of the firmware in the image.

About
: surya-stock-image-second-copy

Supersedes
: surya-way-back-copied


<a id="surya-unpack-time"></a>
### surya-unpack-time

Date
: 2026-12-23

Brief
: Surya unpacks the 266 MB root in tmpfs in 3.2 s (8.6 s on one little core, 6.8 s on six) and takes its 93 MiB push in 3.3 s: far inside image-install's 60 s

Question
: How long do the push of surya's packed Debian root into memory and its unpacking by busybox take on the phone?

Found
: -

About
: surya-bare-root-first-boot


<a id="surya-root-run-rehearsed"></a>
### surya-root-run-rehearsed

Date
: 2026-12-23

Brief
: The run that starts surya's root from memory went through to outcome (a) in a virtual machine, with image-install 0.1.0 and lab-tools' unreleased hand-over

Question
: Does the program, its hand-over and its log sender work as one, before a phone is touched?

Found
: SHOWN in qemu with surya's kernel, the second image's ramdisk and root 3a360b511ba6: the whole program ran against stand-ins for fastboot and lpoco and ended on (a): plan accepted, push after the petter's GUARDED line, switch_root taken by the init as PID 1 (as written in lab-tools' unreleased worktree), the kernel log sender outliving it, the root running with no failed unit and nothing of a disk mounted, restarted by command. Lease writes failed during the hand-over; the petter keeps the furthest deadline it has read, so what was written before still holds. Run with the lease of that day (90 s every 30 s) and a receiver that did not wait for the log reader. NOT SHOWN: petter, watchdog, restart2, USB gadget, the phone.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-root-rehearsal/


<a id="surya-root-health-vm"></a>
### surya-root-health-vm

Date
: 2026-12-23

Brief
: In a virtual machine lpoco-health ran in surya's packed root and said storage-untouched pass, then fail with a loop device mounted; its other fails are hardware the machine lacks

Question
: Does the health check run in the packed root, and can its storage line fail?

Found
: SHOWN in qemu with Debian's cloud kernel, root 27a8f900236f: lpoco-health 0.64.2 ran over ssh by the one command and wrote /var/lib/lpoco-health/latest.jsonl; storage-untouched passed with nothing from /dev mounted and failed with /dev/loop0 on /mnt. The fails were of hardware the machine lacks (panel, haptics, NFC, USB, PMIC, buttons, battery, thermal, ramoops, watchdog), the known gaps, and the keep-awake service, which that root did not have. NOT SHOWN: surya's kernel, the phone.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-root-health-vm/


<a id="surya-root-start-rehearsed"></a>
### surya-root-start-rehearsed

Date
: 2026-12-23

Brief
: The root's start, whole, with the phone's own files in a virtual machine: handed over, running, restarted, and a let-lapse lease restarts it; it ends (n) only by health lines the machine lacks

Question
: Do the program, the second image, the packed root and the plan work as one, and does a lapsed lease bring the root back?

Found
: SHOWN with boot-surya-root.img d1b32c25, root.tar.gz 7f90ec9c, image-install 0.1.0 and surya's kernel: the program accepted the files, pushed after GUARDED and the log's reader, unpacked, handed over, read systemd running with no failed unit and nothing of a disk mounted, ran the health check, restarted the root and saw the old system (stand-in). It ended (n) only because the health check fails lines of hardware the machine lacks. Let lapse, the petter restarted the machine at 220 s uptime, 111 s after the hand-over was asked. One earlier run ended (j) on image-install's 60 s for the unpack, a busy emulating host. Waits widened in the rehearsal only. NOT SHOWN: USB gadget, real watchdog, restart2, the phone.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-vm-rehearsal/


<a id="surya-root-from-memory"></a>
### surya-root-from-memory

Date
: 2026-12-23

Brief
: surya's Debian root started from memory by a keeper: running, 0 health fail, restarted, old system back (outcome a); nothing written

Question
: Does surya's Debian root, started from memory and handed over to, come up, answer, pass its health check and restart?

Found
: Run of 2026-12-23 20:56-20:58 CET from main ac83a71, outcome (a), test run 20261223-195612. Read: push 3.4 s, unpack 3.3 s, hand-over at uptime 16.9 s, systemd at 20.1 s, sshd at 24.1 s, running with no failed unit; health 35 pass, 3 known gaps, 18 not measured, 0 fail; USB gadget, usb0 and the kernel log stream stayed through switch_root; petter GUARDED on qcom_wdt; old system back. Two faults: lab-pieces asks apk only and says lpoco-health missing; the root has no time source. Not shown: the lease lapsing in the root, anything past uptime 50 s, a password login refused.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-root-from-memory/


<a id="surya-firmware-radios"></a>
### surya-firmware-radios

Date
: 2026-12-23

Brief
: Wi-Fi needs the modem, rmtfs -r and tqftpserv and by the sources no write to storage; held by read-only block devices and write counters, which do not cover SCSI passthrough; BT needs only firmware

Question
: What do Wi-Fi and Bluetooth need in surya's Debian root started from memory, and can they run with nothing written to the phone's storage?

Found
: Read 2026-12-23 from sources; nothing run, the phone not touched. Sources: linux-phone-oco/linux at 29d92793b81f (sm7150*.dtsi, rmtfs_mem.c, qcom_q6v5_pas.c, qcom_pd_mapper.c, hci_qca.c, btqca.c, ath10k core.c) and the kept build's config; linux-msm/rmtfs v1.3 (rmtfs.c, storage.c, rproc.c, rmtfs.service.in, rmtfs.rules); linux-msm/tqftpserv v1.3 (translate.c, populate-readwrite.sh, its units); file lists of Debian's firmware-atheros (trixie), rmtfs and tqftpserv (forky); our firmware package; walleye's build/initramfs-modem/modem-up; lab-tools health/suite/checks. Debian's own patches to rmtfs and tqftpserv were not read: the built root's units are what the pack must hold.

WHAT IT NEEDS. Wi-Fi (WCN3990, ath10k_snoc): its firmware runs on the MODEM processor (wlanmdsp.mbn, domain msm/modem/wlan_pd). So: (1) remoteproc_mpss (PAS, modem.mbn; no auto boot, something must write start); (2) rmtfs, which serves the modem its four EFS partitions and with -s writes that start; (3) tqftpserv before it, serving wlanmdsp.mbn from /lib/firmware beside the modem's firmware, and /readwrite from /var/lib/tqftpserv (in the root's memory); (4) the PD mapper: the kernel's own (CONFIG_QCOM_PD_MAPPER=m, sm7150 lists wlan_pd), so no pd-mapper package; (5) the QRTR name service: the kernel's (qrtr-tools stays out); (6) ath10k's own files from Debian's firmware-atheros (WCN3990 firmware-5.bin; our board-2.bin in updates/ wins over Debian's), wireless-regdb, iw. Bluetooth (wcn3998-bt on uart3): no remote processor and no daemon of the modem; Debian's qca/crbtfw21.tlv and crnv21.bin, bluez, the power sequencer module. Packages: rmtfs and tqftpserv 1.3-1 (testing, already named); firmware-atheros is in non-free-firmware (the root's sources must have that component: not checked); our firmware-xiaomi-surya.

THE FIRMWARE PACKAGE BRINGS MORE THAN RADIOS: with adsp.mbn and cdsp.mbn present those two processors start by themselves (inferred from their PAS data), and the GPU, IPA, video and touchscreen files get loaded. The sensor DSP has crashed on the old system when its helper stalled (research 2026-11-17-sensors-lasting-install-three-boots); with no helper at all nothing is expected to ask for the sensor registry (inferred). One unproven part per image still holds, but this part is wider than its name.

STORAGE. rmtfs -r (Debian's and upstream's unit is -r -P -s; surya's old system ran rmtfs 1.3): each partition is opened O_RDONLY, read whole into rmtfs's memory and closed; the modem's writes go to that copy; sync does nothing. Certain from storage.c. The kernel's rmtfs region (0xfde01000, 2 MiB) is RAM handed to the modem. What it READS: modemst1, modemst2, fsg, fsc under /dev/disk/by-partlabel. What would WRITE: nothing of rmtfs with -r. tqftpserv-populate-readwrite mounts persist with -o ro,noatime and no noload: a dirty ext4 journal would be replayed, a write; surya's persist was clean on 2026-12-23. Proposed: that unit and rmtfs-dir masked, persist never mounted; the modem then gets no file of persist's rfs/msm/mpss (walleye ran the same way, with an empty ota_firewall/ruleset). Whether the modem needs any of them for Wi-Fi: not known.

WALLEYE served rmtfs -r -s -o on copies in its ramdisk and never opened the phone's storage. Not proposed here: it means carrying surya's private EFS copies from the lab machine into the image; -r -P reads the same bytes on the phone and carries nothing.

HOW NOTHING WRITTEN IS HELD, strongest that is simple: (a) a unit of ours sets every block device read-only and reads the flag back (blockdev --setro on each disk and each partition: a whole disk's flag does not cover its partitions), RequiredBy and Before rmtfs.service, so a failure keeps rmtfs off with no drop-in to Debian's unit (the udev rule of rmtfs starts it on device add); a udev rule of ours does the same for a device that appears later; tqftpserv is ordered before rmtfs by the same unit; (b) the pack's tests read the built root: the unit and rule are there, rmtfs's ExecStart has -r, the two units masked, no fstab line, no sg3-utils or ufs-utils; (c) at run time storage-untouched reads, for every block device but ram, loop and zram, queue/iostats = 1, sectors written AND discarded since boot = 0 (fields 7 and 14 of /sys/class/block/*/stat) and ro = 1, besides mounts and swaps, and fails where it cannot read: item surya-storage-check-wider, done in this part; the start program reads it again after the health run.
THE LIMITS. The read-only flag is no barrier: the kernel only warns and lets a write through it (block/blk-core.c bio_check_ro). It refuses opens for writing, discards and a read-write mount, but a filesystem mounted read-write before the flag was set would go on writing: the counter only shows that afterwards. SCSI passthrough (SG_IO on /dev/sd* or /dev/bsg/H:C:T:L, CONFIG_BLK_DEV_BSG=y; ufs-bsg) ignores the flag for root (drivers/scsi/scsi_ioctl.c) and is not counted by default: nothing here would show it, only that no tool for it is in the root; this kernel has no sg. Not covered either: writes the UFS controller or TrustZone make on their own. rmtfs also serves the names study, tunning and oem_* (storage.c), read the same way under -r; which of them surya's modem asks for is not shown. The modem has no path to UFS but rmtfs (inferred).

PRIVATE DATA. The EFS holds the IMEI and radio calibration: it is read into RAM; rmtfs without -v prints no content; no ModemManager, so nothing asks the modem for the IMEI. persist (where Android keeps MAC files) is not read. Wi-Fi's MAC comes from the firmware, random if invalid (ath10k core.c, mac.c); no check prints it, and the start program's questions ask for no address. The new check wifi-scans reports a COUNT of networks, never a name or BSSID. The kernel log may print what we have not seen: the run's folder stays private.

NO NETWORK IS NEEDED: the interface comes up and scans; nothing joins, no password. Scanning sends probe requests. With the SIM in, the modem may attach to the mobile network by itself after its start (not known); no data call is made without a request from the AP, and none is made here.

EXPECTED HEALTH LINES, not measured to pass: wifi-interface; bt-controller; bt-powered (see below); wifi-scans (new); the processors' NAME-running once [health.remoteprocs] declares them (adsp, cdsp, modem; the sysfs names are read on the phone); touch-device, as a side effect of the package. Stay skip: wifi-connected and wifi-reaches-gateway (no network configured), modem-seen, modem-registered, sim-ready (modem stays in absent). wifi and bluetooth leave [health] absent. bt-powered: surya's device tree gives no address; if the chip's NVM holds the default one the kernel leaves the controller unconfigured and bluetoothctl shows none. Which it is: not known; the first run shows it, and the remedy would be a locally administered address set at boot, never one from persist.

FIRMWARE PACKAGE: [package_files.debian.firmware-xiaomi-surya] with may_be_passed_on = false written out, so the kept pack carries osfact's mark from its first pack; a root that holds it never leaves the lab machine.

VERDICT: by the sources Wi-Fi needs no write to storage, so it can go first. Certain: rmtfs -r writes nothing; the kernel's pd-mapper and name service serve; nothing but the modem's start stands between rmtfs and Wi-Fi's processor. Not certain, only a run shows: that the modem comes up and stays up on surya with its writes kept in RAM (it did on walleye, msm8998, another chip and modem); that Wi-Fi's firmware needs nothing of persist; the Bluetooth address; which warnings the new drivers print.

About
: surya-osfact-parts


<a id="surya-old-as-reference"></a>
### surya-old-as-reference

Date
: 2026-12-23

Brief
: Old system read before the wipe: suite as in run 20261119-174310; rmtfs -r holds no modem partition, 0 sectors written; time is RTC plus swclock-offset's file, then NTP

Question
: What does the old system show that Debian's parts are compared with, read without changing it?

Found
: Read 2026-12-23 under the lease; tables in the material (old-as-reference.md), whole captures private on the lab machine. WHAT DEBIAN IS COMPARED WITH: health 89 pass, 3 known gaps, 8 not measured, 0 fail (run 20261223-202146), test by test as run 20261119-174310. Processors: cdsp up 11.22 s, adsp 11.32 s, modem 13.41 s (started by rmtfs -s), Wi-Fi firmware WLAN.HL.3.2.2-00947, modem MPSS.AT.4.4.c6-00071. Storage: rmtfs -r -P -s holds no block device (opens O_RDONLY, reads to memory, closes); persist, modemst1, modemst2, fsg, fsc 0 sectors written over 1509 s with modem and Wi-Fi up, mounted nowhere; partition names by label, sd letters move. Time: RTC reads 1970; swclock-offset adds a kept offset (60 s short here), then timesyncd over Wi-Fi. Touch: firmware asked at 8.888 s and loaded from the initramfs, before the root. Sound: MultiMedia1..3 and VoiceMMode1, UCM HiFi and Voice Call. Sensors through libssc: light, accelerometer, proximity, compass. Power, USB 500 mA: into the battery 33 mA screen on, 110 mA off; battery 28 C; no draw on battery alone measured. Start: userspace 13.2 s to graphical.target. NOT READ: the mixer while a sound plays; sensor chip names.

About
: surya-bare-root-default

Material
: research/surya-bare-root-default/2026-12-23/


<a id="surya-recovery-kind"></a>
### surya-recovery-kind

Date
: 2026-12-23

Brief
: recovery holds /e/OS 3.1.4's recovery (boot header v2, 128 MiB as boot), misc has no command; its power-off is our one way out of a PMIC watchdog loop; fallback by the bootloader not known

Question
: Which recovery is on surya's recovery partition, and does misc hold a command for the bootloader?

Found
: Read only, not started (material: recovery-partition.md). recovery: 134217728 bytes (= boot), Android boot header v2, kernel 17777757 B, ramdisk 14344498 B, own dtb and recovery_dtbo, /e/OS 3.1.4 (LineageOS recovery, Android 15, userdebug, adb secured); copy in the read-off, sha256 equal to the partition. misc first 2048 bytes all zero. Its one use in our records: November 2026, started by hand by the author, its power-off ended a restart loop after a PMIC watchdog bite (item surya-pmic-wdt-proof): that way out needs a replacement before the partition is written; the start keys are in none of our records. Whether the bootloader starts it when boot fails, or the word recovery reaches it: not known, not tried (surya-starts-from-boot).

About
: surya-bare-root-default

Material
: research/surya-bare-root-default/2026-12-23/


<a id="surya-root-1-rehearsed"></a>
### surya-root-1-rehearsed

Date
: 2026-12-23

Brief
: Root 1 (set 2b73dc6f4951) is packed and rehearsed: the run works whole; in the VM it ends (n) only by what the machine lacks, and its check ran before the clock was set, saying so

Question
: Is root 1 (health check by its timer, clock, storage counters) packed, and does the run with it work before it goes to the phone?

Found
: PACKED 2026-12-23 by procedures/pack-root.rs, built twice equal: set 2b73dc6f4951 (~/.local/share/devlab/xiaomi-surya/root/), image-set.json 2b73dc6f495125a1462027ece31114216875485c3ee64a09c89e7508f792ed08, root.tar.gz 08f53e9ddf8bc94e73384aaf470d1af58646aa8c07e37a2da961d45e3b5e3235, boot.img the unchanged boot-surya-root.img d1b32c25e960de0612efffe6ae7ed54f79a1c5b54b8633a257e87fe0448e9bd9; kernel unchanged. REHEARSED once in the virtual machine (research surya-root-start-rehearsed's scripts): entered, clock moved by the lab machine's, the timer ran the check, its report kept, the counters asked, restarted, the old system (stand-in) back. Ends (n): health lines of hardware the machine lacks, no block device there (storage-untouched and written say so), and lpoco-health.service failed by those. There the hand-over came after 120 s of uptime, so the timer ran the check before the clock was set: that report is stamped by the floor and its line clock-measured says so. On the phone the root is read at about 40 s, before the timer (inferred from the first run's 24 s to systemd up).

About
: surya-bare-root-first-boot


<a id="surya-root-run-timer"></a>
### surya-root-run-timer

Date
: 2026-12-23

Brief
: Root 1 again (outcome a): its timer ran the health check at 121 s, 37 pass 0 fail; clock set from the lab; 81 block devices read-only, none written

Question
: Does surya's Debian root run its own health check from its timer, with the clock set and storage read-only and untouched?

Found
: Run of 2026-12-23 from main 2b6f28b, set 2b73dc6f4951, outcome (a), test run 20261223-210618. Timer started at uptime 22.3 s, started the check at 121.2 s, done 125.1 s. 37 pass, 3 known gaps, 18 not measured, 0 fail; against 20261223-195612 only two new pass lines (clock-measured, clock-rests-on.sh). Clock moved 21950793 s. written.txt empty; 81 block devices, all read-only, none written. No kernel line from the read-only rule; dpkg-db-backup and e2scrub_all ran (inferred: the clock jump).

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-23-root-timer/


<a id="surya-old-userdata"></a>
### surya-old-userdata

Date
: 2026-12-24

Brief
: userdata holds only the old system; only here: one SMS from another number, call log, a little browser data; copied to the lab machine, sums equal

Question
: What is on surya's userdata that exists nowhere else, above all of the person whose phone it was, before the wipe?

Found
: Read 2026-12-24 by reading only. sda16 is a GPT with the old system's two partitions, nothing else; no Android leftovers. No photos, videos, recordings, documents, downloads, contacts or keyrings. ONLY HERE: SMS 2 threads 4 messages (3 the lab's loopback, 1 from another number, 2026-11-17), call log 9 lines, Firefox profile (39 visits, 0 saved logins), shell history, logs, settings, device state. Copied as 9 tars to ~/.local/share/devlab/xiaomi-surya/old-userdata/2026-12-24/ (SHA256SUMS there and in the material), each equal to the phone's sum; browser cache not copied. lpoco lab phone root does not pass non-UTF-8 bytes unchanged.

About
: surya-bare-root-default

Material
: research/surya-bare-root-default/2026-12-24/


<a id="surya-proven-1-packed"></a>
### surya-proven-1-packed

Date
: 2026-12-24

Brief
: proven/1 is built and packed: kernel fd78d17954a8 alone, set f83094bc77fd, differing from root 1 in the kernel package only; its twin 2790cb36b5cd was rehearsed; not started on the phone

Question
: What is proven/1 made of, and does its root differ from root 1 in anything but the kernel?

Found
: Tag int/surya/proven/fd78d17954a8/1 (rhizoid 0.5.2, local, reproduces=equal): commit fd78d17954a86ea6ceb0c535e618ea129e09f8dd, tree 2834969df75bc757786ccc57c89169f5d03c67d6. kernel/surya.config sha256 3eafa3c2a496087ce223c8867cf7cc5cf654e2b9405fc2ae68430b2ce0e102a9; clang and LLD 23.1.7, make LOCALVERSION=, fixed build user, host and date; no warning; release 7.1.0-sm7150-proven-1. Against running's .config only CONFIG_LOCALVERSION and the two Q6VOICE lines differ. Image.gz a9f6bcb1c4cb68436c48cfc458c654013907318b4615389b49eed8ab003fcc61; package 7.1.0+fd78d17954a8.2 a92d1b09c9b3effd7ee7d4685a92532102cc460186032e492e0b2cf36f965b02; second image d6096c402ff2401c663aafd634d4f8f4eb63fb9503075e3cb576078d8d5b501c (lpoco-bringup 0.65.0, petter hard limit 4500 s); set f83094bc77fd: rootfs.img 000e0ee2f3f0b15c639764832faf766bf085f8c4aaf6807f5d3bbfc789eec2f3 (packed twice equal), root.tar.gz 3b796bef55a5899e3167c3b7e05bdd59b70b425a1e32fa379c0eadec4473414e. Against root 1's package list only linux-xiaomi-surya differs. Rehearsal: see the folder. Measured, not proven: the three starts and the hour are still to come.

About
: surya-kernel-proven

Material
: research/surya-kernel-proven/2026-12-24/


<a id="surya-proven-first-start"></a>
### surya-proven-first-start

Date
: 2026-12-23

Brief
: proven/1 (base-only kernel) started surya's root from memory: outcome a, 38 pass 0 fail, no new kernel error, nothing written

Question
: Does last night's root start and pass the same checks with the kernel changed to the proven base alone?

Found
: Yes, one start of 2026-12-24 from main 37a9d89, set f83094bc77fd, test run 20261223-234148: outcome (a), kernel 7.1.0-sm7150-proven-1, composed-base pass, 38 pass, 3 known gaps, 17 not measured, 0 fail; only composed-base changed against 20261223-210618. 81 block devices read-only, none written. Kernel log at error and above: no new line (82 against 83). Sound and calls have no check on Debian; step C (three starts and an hour) is open.

About
: surya-bare-root-default

Material
: research/surya-kernel-proven/2026-12-24-first-start/


<a id="surya-uboot-finds-none"></a>
### surya-uboot-finds-none

Date
: 2026-12-24

Brief
: surya's U-Boot stands at a menu with no USB when it finds no system, so userdata first would need a hand; boot is written first, with an image whose fall-back is fastboot

Question
: What does surya's U-Boot do when it finds no system, and what follows for the order of the first write?

Found
: It stands still: "press any key", then a boot menu that waits for ever, with no USB until a key chooses it. Read from the image that is on the phone (its gzip'd payload's built-in environment) and from its source, which agree: bootcmd=bootefi bootmgr; pause; run menucmd; menucmd=setenv bootcmd run menucmd; bootmenu -1; fastboot, mass storage and serial are menu entries. And Qualcomm's bootloader, when it cannot load `boot`, goes to fastboot (public LinuxLoader.c: LoadImageAndAuth failing is `goto fastboot`; BootLinux returning falls into the same place; surya's own build is closed, so inferred). What follows: `boot` is written before `userdata`; the table for every moment and both orders is procedures/first-write.md. Neither was seen on the phone.

About
: surya-write-read-back


<a id="surya-hour-passwords"></a>
### surya-hour-passwords

Date
: 2026-12-24

Brief
: Two starts (a), then the hour (n): the root's sshd offers password logins; 38 pass 0 fail at both ends, nothing written; lapse and compare not run

Question
: Do three starts of the proven root agree, does it hold for an hour, and does a lapsed lease bring the old system back?

Found
: Runs of 2026-12-24 from main 5ae49de, set f83094bc77fd. Starts 1 and 2: (a), 38 pass, 0 fail (20261223-235147, 20261223-235545). The hour: held by the lease to uptime 3753 s, health 38 pass 0 fail at both ends (20261223-235920, 20261224-005949), highest 37.8 C, nothing written; ended (n) because sshd offers root and a made-up user 'publickey,password'. Both logins were refused; the root holds no password. The lapse and compare-starts were not run. A changed root is a new sum: the starts count anew.

About
: surya-bare-root-default

Material
: research/surya-root-hour/2026-12-24/


<a id="surya-lease-lapsed"></a>
### surya-lease-lapsed

Date
: 2026-12-24

Brief
: A lapsed lease ends the Debian root by itself: petter falls back 117 s after the last write, the old system's kernel about 126 s after; nothing written

Question
: Does Debian end by itself when the lab machine goes silent, and after how long?

Found
: Yes, one run of 2026-12-24 (stage lapse, set f83094bc77fd, outcome a): last lease write at root uptime 148 s, the petter fell back at 264 s ('the lease lapsed at 263 s with no renewal'), Emergency Sync, the old system's kernel about 126 s after the last write. Health 38 pass 0 fail (20261224-011519), no sector written.

About
: surya-bare-root-default

Material
: research/surya-root-hour/2026-12-24-lapse/


<a id="surya-set-858939-rehearsed"></a>
### surya-set-858939-rehearsed

Date
: 2026-12-24

Brief
: Set 858939dabcc5 packed twice equal; in a virtual machine both new checks pass and password logins are refused with (publickey) alone

Question
: Is the packed set what was meant, before the phone gets it?

Found
: Packed 2026-12-24 by procedures/pack-root.rs, all 14 steps: set 858939dabcc5, root.tar.gz 71388a07d8a40d28, rootfs.img ac93001216c0895e, boot.img d6096c402ff2401c unchanged. Against f83094bc77fd only lpoco-health 0.65.6 and its files, five timer masks, sshd drop-in, locale.conf, the new check, health.env, composition. Rehearsed with the 2026-12-23 vm-rehearsal files, --stage hour with hold 60 s: letter (n) from hardware the machine lacks; the harness boots the running kernel, not proven/1, so composed-base fails there.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-24-set-858939dabcc5/


<a id="surya-default-boot-design"></a>
### surya-default-boot-design

Date
: 2026-12-24

Brief
: Default boot image D, design accepted: find userdata by name, read its label, serve the verdict, mount ro under tmpfs, hand over; else restart by the word bootloader. Shared part to lab-tools

Question
: What must surya's default boot image do with no lab machine beside it, what of it is the shared init's and petter's, and what is surya's own?

Found
: D, in order: the petter holds qcom_wdt (--root /mm); find the ONE partition with PARTNAME=userdata (sysfs, never a node letter); read its ext superblock and volume label; serve the verdict on usb0 for some seconds and take the word bootloader (the lab's catch of a panic circle); set the node read-only, mount ro,noload, tmpfs overlay; hand over. Any no restarts by the word bootloader. It writes nothing and keeps nothing.
SHARED, asked of lab-tools: [boot.root] (partition, label, mount, overlay, listen seconds and port, command) done by the generated init; a small static Rust root finder with a declared one-line answer; [boot] fall_back=bootloader for the init's own giving up, a [[boot.start]] on_exit and the petter's --fall-back (item lease-petter-falls-back-to-a-choice: needed now); petter --hard-limit none (a huge number works today); [boot.gadget] shell=false, a flashed image carries no open shell; a root part health/up: a timer writes the petter's lease every 30 s, reach 600 s, only while ssh.service is active, so that first write is up and a later hang lapses to the bootloader, window 300 s to come up.
SURYA'S OWN: the values; overlay.ko in the load list (CONFIG_OVERLAY_FS=m); the label (osfact's image says debian today); health/awake stays on, the petter's clock counts suspend. LIMIT: a panic or watchdog bite after the hand-over carries no word; only the listen window catches that circle.
Built first: the image that shows the way to fastboot (procedures/way-to-fastboot.md), which needs no lab-tools change: [[boot.start]] runs root-finder/, a crate of this repository that moves to lab-tools whole. Its init as generated: init-as-generated.txt. Not run on the phone.

About
: surya-bare-root-default

Material
: research/surya-starts-from-boot/2026-12-24-way-to-fastboot/


<a id="surya-radio-parts"></a>
### surya-radio-parts

Date
: 2026-12-24

Brief
: Radio parts landed, not composed: rmtfs -r behind three locks; the modem starts only by rmtfs -s; Bluetooth's files are in no Debian package

Question
: How do surya's Wi-Fi and modem come into the Debian root with nothing written to storage?

Found
: BUILT 2026-12-24, landed and not composed: parts/wifi.toml (surya-lab #622), parts/modem-manager.toml (#627). Nothing was run on the phone or in the virtual machine; no candidate was packed to its end.
TOUCHES: the modem's processor (and Wi-Fi's firmware on it); reads modemst1, modemst2, fsg, fsc; nothing is written. COULD GO WRONG: the processor does not start or crashes; rootfs.img (512 MiB) too small at packing; a lock refuses. THE READ-ONLY COPY: rmtfs -r reads each partition whole into memory, the modem's writes go to that copy and are gone at the restart.
THE MODEM DOES NOT START BY ITSELF: linux fd78d17954a8 qcom_q6v5_pas.c, sm7150-mpss has auto_boot = false (ADSP, CDSP: true). Only rmtfs -s starts it, so nothing asks for the partitions before rmtfs -r.
THREE LOCKS, held by the packer's check of the built root (procedures/steps/src/storage.rs): rmtfs -r in our unit in /etc; surya-storage-read-only.service (no condition of its own: a skipped unit still satisfies Requires=) sets and reads back every block device before rmtfs and tqftpserv; tqftpserv-populate-readwrite (it mounts persist without noload) and rmtfs-dir masked.
WI-FI: no NetworkManager, no supplicant: nothing joins; the check wifi-scans counts by a passive scan. BLUETOOTH is not in the part: the chip asks qca/crbtfw01.tlv and crnv01.bin (btqca.c, WCN3998, rom_ver 01; old kernel log), Debian trixie ships only 21 and 32. The old system's two, from firmware-google-sunfish 2-r0: crbtfw01.tlv 210348 B sha256 8935c62aa9d0e0e27bafa1544772ba056983e11fc279069566a9d630962fafc9, crnv01.bin 4722 B sha256 828b430b09a2f459480386225d82e727d91065f12b273cef73a7bc113ff3c6fd. Its address there was made up by postmarketOS bootmac (02:00 and a hash of the serial).
MODEM PART: ModemManager only, so nothing connects; a modem nothing enables, with a SIM, would fail sim-ready and lpoco-health's modem-registered (states 'disabled').
PACKING, from the added packages' scripts and units: no timer in any; rootfs.img near full (about 445 of 512 MiB) unless pack gets --size-mib; wireless-regdb's default database is Debian-signed, which our kernel does not trust.

About
: surya-part-wifi


<a id="surya-default-boot-proofs"></a>
### surya-default-boot-proofs

Date
: 2026-12-24

Brief
: D's proofs from memory: lapsed lease and killed petter reach fastboot; no hard limit holds only with the lease; the lab's word keeps D out of a present root (not yet built)

Question
: How is shown on the phone, before the write, that the default image's petter brings it to fastboot after the root was entered, and that a boot without a hard limit lasts only as long as its lease?

Found
: Two proofs of D on the phone, both from memory, nothing written; neither program is built yet. They need: lab-tools' petter with --fall-back bootloader and --hard-limit none (branch builder/lease-petter-falls-back-to-a-choice; released, or built from the branch and declared by sha256), the second image's petter line with both, and a huge number for [install.lease.surya-root] hard_limit (image-install's declaration takes a number).

(1) THE LEASE LAPSES AFTER OUR ROOT IS ENTERED, AND THE PHONE REACHES FASTBOOT BY THE WORD. One start: start-root-from-memory.rs --stage lapse, its expected end changed from "the old system" to "surya's serial in fastboot". Bound: reach 115 s, a beat, at most 30 s of device shutdown. Letters, with where the phone is: a fastboot by the word after the lapse, then `fastboot reboot` and the old system seen - on the old system, the program. b the old system came instead of fastboot: the word was lost (a hung shutdown ended by sysrq b or the watchdog) or not honoured - on the old system. e neither, and the root still answers: the petter did not fall back; the root is told to reboot - program; a finding, no other start. f nothing answers: nothing more is sent; the lane coordinator, the author one key press. EVERY LETTER OF THE ROOT START CHANGES WITH THIS PETTER: where the root or the image ends by itself (h, j, k, l, m) the phone is in FASTBOOT, not on its old system, and the program's way back must `fastboot reboot` it, under the lease and only when it says it is surya.

(2) NO HARD LIMIT: PAST THE OLD 4500 s ONLY WHILE THE LEASE IS KEPT. It rides on the hour of the last composition before the write (road-to-the-wipe: the composition that will be written gets three starts from memory and the hour), with that run's hold set to 4600 s and its end the lapse of (1). Letters: a past 4500 s of uptime the root answers and the petter says GUARDED, then the lease is let go and surya shows in fastboot - then old system by `fastboot reboot`. m ended sooner than the run let it (a lease not renewed, or an end at 4500 s: the flag not in the image) - in fastboot, the program reboots it. e still up after the lapse bound - the root told to reboot. f nothing answers - the author's key.

OUR ROOT ON STORAGE IS NEVER MOUNTED READ-WRITE: read-only under a tmpfs overlay, mounted ro,noload on a node set read-only (a plain ro mount would replay the journal). The finder says "unclean" (exit 3) for our label with the journal left or errors marked: somebody wrote to it, a finding; the init then does what it does without a root, never a repair.

(3) THE PETTER KILLED ON PURPOSE: before our root is entered, and once after. The phone must reach fastboot. It CANNOT pass with today's parts: what restarts after a dead petter is the init's shell wrapper, which knows no word, and after switch_root the emptied ramdisk holds no restart2 and no busybox, only the wrapper's held sysrq. It needs a resident parent that restarts by the word with the syscall (the petter's own binary, forked at its start; a piece of its own in lab-tools). With it: before the root, a test image whose [[boot.start]] kills the child after 20 s; after the root, `kill -9` of the child over ssh. Letters: a surya in fastboot, then `fastboot reboot` and the old system - program. b the old system came instead: restarted plainly (a bite, or the word lost) - on the old system. e the root or image still answers: nobody restarted it; the watchdog is not held by anyone - told to reboot, a finding. f nothing answers - nothing sent; the author one key press.
(4) The plain restarts that stay, why the phone is still reachable, and what fails before the wait: procedures/first-write.md.

(5) THE LAB'S WORD IS HEEDED WITH A ROOT OF OURS PRESENT. Without --restart the word on the port only ends the finder's wait and the program exits by its verdict (0 for a root), so the init would ENTER THE ROOT although the lab said bootloader - the moment the way out of a loop rests on. "The word came" gets its own exit code and the init then restarts by the word (lab-tools, a small piece of its own). Proof, the virtual machine first, then one start from memory with a root of ours present: the word sent, fastboot reached, the root not entered. Needed before D is written.

About
: surya-bare-root-default


<a id="surya-proven-held"></a>
### surya-proven-held

Date
: 2026-12-24

Brief
: proven/1's corrected root: three starts agree, an hour held, lapse brings the old system back, password refused; 41 pass 0 fail, nothing written

Question
: Do three starts of the proven root agree, does it hold for an hour, refuse a password, and end by itself when its lease lapses?

Found
: Yes (2026-12-24, set 858939dabcc5, four runs, all (a), no sector written): 41 pass, 3 known gaps, 16 not measured, 0 fail in every report (20261224-020640, -021500, -021928, -032008, -032431); compare-starts: the three starts agree; the hour ended as it began, highest 37.2 C; password logins refused with 'publickey' only; lapse: fallback 115 s after the last lease write, old kernel about 125 s after. Part stays-as-built, unproven when declared, is shown by 20261224-020640 and after. Sound and calls have no check on Debian.

About
: surya-bare-root-default

Material
: research/surya-root-hour/2026-12-24-proven/


<a id="surya-way-shown"></a>
### surya-way-shown

Date
: 2026-12-24

Brief
: Our image, from memory, finds no root of ours and reaches fastboot by itself, three starts in a row; nothing written

Question
: Does our image reach the bootloader by the word, by itself, when userdata holds no root of ours?

Found
: Yes, 2026-12-24, show-the-way-to-fastboot at 58d6dec, outcome (a): three starts from memory, each line {userdata, no-root, no-ext-filesystem, 0 sectors written and discarded}, each in fastboot by itself; the old system back after. Not shown: the petter's fall-back carrying the word, mounting a root and handing over.

About
: surya-bare-root-default

Material
: research/surya-starts-from-boot/2026-12-24-way/


<a id="surya-how-it-stands"></a>
### surya-how-it-stands

Date
: 2026-12-24

Brief
: proven/1 is proven from memory and our image reaches fastboot by itself; storage still the old system; the wipe waits on the author

Question
: Where does surya's move to Debian stand, what is next, and what must never be done?

Found
: WHERE IT STANDS, 2026-12-24, 04:35 CET. proven/1 (kernel base alone, root set 858939dabcc5, key logins only) is proven from memory: three starts agree, one for an hour, 41 pass 0 fail, and a lapsed lease brings the old system back about 125 s after the last write (surya-proven-held). Our image with no root of ours reaches fastboot by itself, three times (surya-way-shown). The storage holds the old system, which surya runs now; what only it held is copied off (surya-old-userdata). Screen off (bl_power 4), lease free. The way back lies on two devices (surya-way-back-two-places).
NEXT: console/readable as the first N+1; surya-starts-from-boot (the default image: the petter's fall-back carrying the word, mount and hand over); surya-osfact-parts, surya-root-clock, surya-health-checks-for-debian, and the parts whose checks cover sound and calls.
WAITS ON THE AUTHOR: the wipe (surya-bare-root-default), with a tool that writes a finished image to a named place.
NOT SHOWN: whether the fuse stays armed in the bootloader; the watchdog's bite; sound and calls on Debian.
SEEN: the old system's USB gadget goes and comes back once about 11 s after it first appears.
NEVER: a 180 degree sensor rule beside firmware 971dfbf; mobile.model= on the command line; surya-audio/image/ as a way back; the nopetter image on the phone; opening a watchdog whose driver is not qcom_wdt; the start program under nice or ionice.
SINCE 2026-12-24, 09:30 CET: the proven root is 89b0eba624e0 (proven/1 with console/readable; 42 pass, 3 known gaps, 0 fail; surya-console-proven), not 858939dabcc5. Next change: touch. The agents' programs are started as a scope in app.slice with taskset -c 0-11, under an outer timeout.
SINCE 2026-12-24, 14:45 CET: the proven root is a98105694984 (with touch; 47 pass, 3 known gaps, 0 fail; surya-touch-proven). Next change: sensors. The agents reading a running root: lpoco lab phone sh with a manifest whose [connection] is [install.root_connection], login key.

About
: surya-debian-packages-and-files


<a id="surya-adsp-pd-mapper-order"></a>
### surya-adsp-pd-mapper-order

Date
: 2026-12-24

Brief
: The ADSP's audio services are missing when it boots before the PD mapper serves: the kernel orders nothing; the AP must load the mapper first (upstream patch, or our softdep)

Question
: Why can a start come up with the ADSP lacking its audio services, and which side should wait for the other?

Found
: In surya's base kernel (fd78d17954a8, read 2026-12-24): rproc_start prepares the subdevices before ops->start, and qcom_common's pdm_notify_prepare only adds the auxiliary device qcom_common.pd-mapper (drivers/remoteproc/qcom_common.c); the service locator's server is that device's driver, qcom_pd_mapper, a module (CONFIG_QCOM_PD_MAPPER=m). Neither qcom_common nor qcom_q6v5_pas asks for it (no MODULE_SOFTDEP, no request_module; the built package's modules.softdep names it nowhere). So where udev loads qcom_q6v5_pas first, the mapper is loaded by the new device's own uevent, beside a DSP already booting. Upstream names the same race and puts the order into the kernel (the source; it saw modem watchdog crashes on Agatti, not audio). The DSP side does not wait: inferred from the old system, 8 of 42 starts without a card and 0 of 21 with the order held, and from the patch; its firmware is closed. The AP's users of the services do wait (protection domain restart notifications). So the AP must have the mapper serving before the ADSP starts. An order, not a retry: with the mapper loaded, device_add probes it before ops->start. Held by etc/modprobe.d/surya-pd-mapper.conf (parts/sensors.toml), which does what the patch does inside the module; CONFIG_QCOM_PD_MAPPER=y would hold it without a file. Not known: whether the race is gone on Debian (counted by health sound-card per start), and whether the patch is merged.
When the kernel holds this order itself (MODULE_SOFTDEP in qcom_common, the source) our softdep goes. Not sent from us: an answer there with our counts would be a post in the author's name.
One start proves the mechanism, not the count: health adsp-mapper-first reads it from the kernel log (the module loader's debug line and initcall_debug's probe line, switched on by part sensors). The old system's kept logs hold neither moment of the mapper.

Sources
: src-poulain-pd-mapper

About
: audio-speaker


<a id="surya-set-89b0eb-rehearsed"></a>
### surya-set-89b0eb-rehearsed

Date
: 2026-12-24

Brief
: The console candidate 89b0eba624e0 boots in a virtual machine: composed-base brings up console/readable, no password, no timer, 19 fails all of hardware the machine lacks

Question
: Does the root with the console part boot and keep what proven/1 has?

Found
: Packed 2026-12-24, two builds equal: root.tar.gz 9a96f2697df41335, rootfs.img 59969a242d27841f, boot.img d6096c40 unchanged. Rehearsed, --stage hour with a 60 s hold, letter (n) from the 19 checks of hardware the machine lacks. console-readable skips (no panel); composed-base passes; udevd says: vtcon0: Process /etc/console-setup/cached_setup_font.sh failed with exit code 1. In the VM copy only: image-install patched from 60 to 600 s a line, waits 600 s, HEALTH_S 900, QUESTION_S 110, emulator at normal priority. What it cannot show: the font being set (the machine has no framebuffer: console-scale says so and leaves the font); that is first shown on the phone.

About
: surya-bare-root-first-boot

Material
: research/surya-bare-root-first-boot/2026-12-24-set-89b0eba624e0/


<a id="surya-kernel-a11bd79b"></a>
### surya-kernel-a11bd79b

Date
: 2026-12-24

Brief
: The sound candidate's kernel (tree a11bd79b: proven/1 and three sound topics) is built, packaged, imaged and starts in a virtual machine; not landed until sound has passed

Question
: Is the sound candidate's kernel proven/1 and the three sound topics alone, and does it start?

Found
: Built 2026-12-24 on the lab machine from int/surya/proven/fd78d17954a8/2 (assembled by rhizoid 0.5.4: commit e9c8e188dea68873abd7f0f2c70847542c1cb19d, tree a11bd79ba42e6ca370fe912c2661cd7915667d2c; topics wcd9375 f80af642, lpass-lpi swr-data f229a360, tas2562 4f34c5fa) with clang 23.1.7. Against proven/1: the three topics' files alone (6: sm7150.dtsi, -xiaomi-common, -xiaomi-surya, configs/sm7150.config, pinctrl-sm7150-lpass-lpi.c, tas2562.c); config CONFIG_LOCALVERSION alone (-sm7150-proven-2, only because composed-base asks a proven name); the same 832 module names; device trees differ. Kept: kernel/candidate-a11bd79b/ (Image.gz f4f381ff, huaxing dtb b5e1e4df, modules.tgz 90321909, config c7202792); package linux-xiaomi-surya 7.1.0+a11bd79b (689d5524, two equal builds); images in small-image-candidate-a11bd79b/: boot-surya-root.img 108177db, boot-surya-word.img de5abf72, boot-surya-small.img 1bff0dfc (as declared). In a virtual machine: the second image's ramdisk on this kernel says 7.1.0-sm7150-proven-2, its 6 modules load, the petter GUARDED, the shell answers, no unknown symbol, oops or warning; 37 sound modules load with none failing. Not shown: anything of the phone's hardware. The declaration stands on branch builder/surya-kernel-a11bd79b, not landed: it names the candidate where main names the proven kernel. The tag is local and is never pushed before sound has passed; if sound fails, the tag, the package and the images go or are renamed by the tree before anything is called proven-2.

About
: surya-bare-root-default


<a id="surya-console-proven"></a>
### surya-console-proven

Date
: 2026-12-24

Brief
: console/readable proven on proven/1: three starts agree, an hour held, console-readable passes (3.0 mm rows), nothing written; 89b0eba624e0 is the proven root

Question
: Does the root with the console part keep everything proven/1 has and make the console readable, on the phone?

Found
: Yes (2026-12-24, set 89b0eba624e0, three starts from memory, plain, hour, plain, all (a), no sector written): 42 pass, 3 known gaps, 15 not measured, 0 fail in every report (20261224-072234, -072656, -082713, -083107); compare-starts: the three agree, no test worse than proven/1's, console-readable passes: a row of tty1 is 3.0 mm tall. New in each start: two udevd errors (vtcon0, vtcon1) from Debian's console-setup rule, on which no test fails. Not shown: a person reading the screen.

About
: surya-bare-root-default

Material
: research/surya-part-console/2026-12-24-proven/


<a id="surya-health-reports-on-the-lab-machine"></a>
### surya-health-reports-on-the-lab-machine

Date
: 2026-12-24

Brief
: surya's health reports lie on the lab machine, ~/.local/state/devlab/xiaomi-surya/reports, not in git; each run is one test_runs row

Question
: Where is the report a test_runs row was counted from?

Found
: In ~/.local/state/devlab/xiaomi-surya/reports on the lab machine, RUN.jsonl under the run's name (RUN-BOOT.jsonl for another start of that name), where lpoco lab gather keeps them from release 0.65.8. The 261 reports git held under tests/results until this change are there: 260 copied from git, equal by sha256; run 20261224-083326 as that gather brought it from the phone, the same lines and outcomes, with the phone's own values where git held stand-ins in three checks' details. The sha256 of git's sorted 'sum  name' list: dc9dde730335959b3161eec79c52efa429c50585d5598494cef72c5d88a9ae9e; git history holds them up to commit a7f1121, under tests/results/, so a path written there names the same file. Runs 20261223-145219 and 20261223-145653 have rows and never had a file under tests/results. Layout step S1 of docs' design one-flow-and-lab-layout.md section 8.


<a id="surya-image-install-0-2-0"></a>
### surya-image-install-0-2-0

Date
: 2026-12-24

Brief
: image-install 0.2.0 fits surya's start: it makes its plan at each start, so no kept set is refused; a plan now names device.toml and a run refuses one that reads differently

Question
: May surya's image-install pin move from 0.1.0 to 0.2.0, and does its refusal of a changed device.toml refuse the kept sets?

Found
: The one change is lab-tools #911: a plan names the declaration and the sha256 of what image-install reads of it ([device], [boot] back_wait, [install]); run, its dry run and check --plan refuse another. The start makes its plan itself (procedures/steps root_start_rig), so no kept set is refused; a kept plan from 0.1.0 names none and runs with a warning; 0.1.0 cannot read a 0.2.0 plan. Plans and run listings equal 0.1.0's but for [install.declaration] and the line 'declaration: FILE reads as when the plan was made'. The dry runs of pack-root and of the start's three stages pass. A start of 89b0eba624e0 in a virtual machine with 0.2.0 booted, pushed, entered and kept the lease; it ended (n) for lpoco-health.service failing with no phone hardware, as the 0.1.0 rehearsal did. No start on the phone with 0.2.0 yet.


<a id="surya-radio-storage-vm"></a>
### surya-radio-storage-vm

Date
: 2026-12-24

Brief
: In a VM with the part's locks every write to surya's partition names is refused and a dirty persist keeps its bytes; the same mounts write a device left writable

Question
: Can anything in surya's root mount or open persist, modemst1, modemst2, fsg or fsc for writing?

Found
: BY READING, 2026-12-24. rmtfs v1.3 (storage.c): the only block paths are /dev/disk/by-partlabel/{modemst1,modemst2,fsc,fsg,study,tunning,oem_*}; with -r opened O_RDONLY, read whole into memory; O_RDWR only without -r. tqftpserv v1.3 (tqftpserv.c, translate.c; Debian's one patch moves the populate script): opens no block device and mounts nothing, only /lib/firmware and /var/lib/tqftpserv. The one mounter is tqftpserv-populate-readwrite (mount -o ro,noatime of persist): masked. In the proven root with the part's files: no fstab line, no mount unit of a disk, gpt-auto masked, fstab-generator has nothing to read (no line, no root= on the command line), no udev rule mounts (rmtfs.rules only starts rmtfs.service), no droid-juicer; only the masked unit and its script name a radio partition. The packer now refuses any other file that names one by path, label or PARTNAME.
ORDER. rmtfs.service and tqftpserv.service Require and follow surya-storage-read-only, a udev-triggered start of rmtfs included; it waits up to 60 s for the four partitions, settles udev, sets every disk and partition read-only and reads each back, else neither server starts. UFS is built in, so the devices exist before udev: they are writable until the root's coldplug; nothing in the ramdisk or before udev opens them. A partition that comes later is set read-only by the udev rules before systemd is told of it; the lock is not run again.
IN THE VM (run.sh; proven/1 kernel, the proven root as initramfs, the part's files as osfact composes them, rmtfs, tqftpserv, libqrtr1; USB disks): 9 of 9 block devices read-only; populate masked; a write into the disk and into each of the five partitions is refused (Operation not permitted), a read-write mount is refused or comes up read-only; persist with an unreplayed journal refuses Debian's own mount line, 0 sectors written, bytes equal before and after. Opening for writing itself is not refused: udev then reads the disk's partition table again, the partitions vanish for a moment (a dd in that moment made a file in /dev, not a write) and come back read-only. Control disk with the same images set writable: the same mounts wrote it. Not shown: rmtfs running (no qcom_rmtfs_mem in the machine), UFS, the packed candidate.
AGAINST lab-tools' firmware-mount-ro-noload (867418c9, parts/qcom/modem-userland.toml): its udev rule sets persist alone read-only. Ours is stronger while the root is in memory (every device, a unit that fails closed). Taken from it: a rule by PARTNAME in the part that brings the readers, here for persist, modemst1, modemst2, fsg and fsc, which stays when no-storage leaves with a root on userdata (the lock script, which sets every device, changes with that move).
LIMITS. The read-only flag is a lock and no barrier against root or SCSI passthrough; the written counters are read at every run.

About
: surya-part-wifi

Material
: research/surya-part-wifi/2026-12-24-radio-storage-vm/


<a id="surya-way-back-rehearsed-read"></a>
### surya-way-back-rehearsed-read

Date
: 2026-12-24

Brief
: The way back is one program, its dry runs list its one or two writes, and the kept image starts in a virtual machine as far as systemd's first-boot prompt

Question
: As far as it goes without a write to the phone: does the way back hold?

Found
: procedures/way-back-to-the-kept-image.rs: --stage files checked both files on the lab machine against device.toml and SHA256SUMS (2026-12-24); the dry runs list one write (boot) or two (userdata, then boot) by serial; against a stand-in fastboot both forms end with the partitions equal to the files, a cable cut at every piece leaves boot untouched while userdata is half written and a second run ends it, and a wrong product, serial, unlock, size, sum, list, battery or lease is refused before the first write. The kept image, its loader entry given a serial console, booted on qemu virt with its own kernel: systemd-boot, initramfs, its root found by UUID, systemd up (Welcome to postmarketOS v26.06), then a first-boot prompt on the console; its resize of the root asked for e2fsck first. Not shown: the bootloader, U-Boot, the phone's own device tree and drivers, the USB network. Not yet read on the phone: the stage read (partition sizes by getvar, max-download-size). The archive on the Pixel 2 was not read here.

About
: surya-way-back-rehearsed

Material
: research/surya-way-back/2026-12-24/


<a id="surya-touch-proven"></a>
### surya-touch-proven

Date
: 2026-12-24

Brief
: touch's firmware proven: three starts agree, an hour held, the chip runs it, 904 error lines an hour gone to 4; a98105694984 is the proven root; image-install 0.2.0 ran once, (a)

Question
: Does the root with the panel's firmware keep everything the font's root has and make the touch chip run?

Found
: Yes (2026-12-24, set a98105694984, three starts from memory, plain, hour, plain, all (a), no sector written): 47 pass, 3 known gaps, 14 not measured, 0 fail in every report (20261224-123113, -123511, -133529, -133917); compare-starts: the three agree, no test worse than the font's, the three touch checks pass. 47, not the 45 expected: the two new checks' piece-file lines. Two firmware tries after "entered the root" looked in the ramdisk still: that is said before the switch. Separately, image-install 0.2.0's first start on the phone (2026-12-24-16, checkout 76c2e46): (a), the same outcomes. Not shown: a finger felt.

About
: surya-bare-root-default

Material
: research/surya-part-touch/2026-12-24-proven/


<a id="surya-hung-restart-vm"></a>
### surya-hung-restart-vm

Date
: 2026-12-24

Brief
: In a VM with surya's qcom_wdt: without the part systemd is refused 10 min and disarms the watchdog; with it, it holds 30 s. The VM cannot bite

Question
: Before the phone: does systemd 257.13 on surya's root disarm the watchdog at a restart, and does the drop-in keep it held?

Found
: Both stages of start-root-from-memory ran whole on QEMU with surya's qcom_wdt on a device-tree node (at most 32 s). Without the part: 'Failed to set watchdog hardware timeout to 10min: Invalid argument', EN register 0, the hook's 60 s ran out. With it: 'Watchdog running with a hardware timeout of 30s.', EN stays 1 at 30 s. No bite in the VM. The kept kernel-stream.txt of surya's runs carry no systemd line about the watchdog: the log's sender is killed before it is opened.

About
: surya-reboot-hang-ends

Material
: research/surya-reboot-hang-ends/2026-12-24-vm/
