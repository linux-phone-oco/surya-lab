<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="off-state-charging"></a>
### The phone cannot stay off: shutdown and a charger both boot pmOS

Status
: open

Note
: Seen 2026-11-09. poweroff in pmOS boots pmOS again. The same shutdown from the EOS recovery on the phone stays off, until a charger is plugged in; then pmOS boots instead of Android-style off-mode charging (battery on screen, system off). So the hardware can stay off; pmOS or the boot chain does not. Not diagnosed. After the audio work.

Waits
: the decision of a feature research session: the author has hard ones researched first (2026-11-17)

Opened
: 2026-11-09

Needs
: phone

Rank
: 20


<a id="no-sound-card-boots"></a>
### Boots that come up without the sound card

Status
: done

Note
: 







































































On 2026-11-11 one stock boot had no phone sound card: the audio processor ran with no crash, but its service channel (APR) never appeared, so no audio driver loaded. A reboot restored it. Next: a run of reboots to measure how often.

Done 2026-11-17: the ADSP sometimes booted before qcom_pd_mapper was loaded; device.toml now carries lab/devlab-pd-mapper.conf (softdep qcom_q6v5_pas pre: qcom_pd_mapper) to every flash - 21 of 21 boots with the sound card. Upstream form: docs upstream-pd-mapper-order.

Opened
: 2026-11-11

Needs
: phone

Proof
: sound-card


<a id="telegram-at-provisioning"></a>
### Telegram client at provisioning: uncomment telegram-desktop in provision/packages.txt

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). Alpine's package, for a shell. Before: Alpine v3.24 telegram-desktop 6.8.5-r0 needs libada.so.3, gone with ada 4.0; edge 7.4.4-r0 is rebuilt. Check with: echo apk add --simulate telegram-desktop | devlab phone root. When it passes, uncomment the line and apk add it on the phone.

Waits
: Alpine v3.24 rebuilding telegram-desktop against ada 4 (libada.so.4)

Opened
: 2026-11-17


<a id="gps-measurable"></a>
### GPS: a component and a failing test, so location can be measured

Status
: open

Note
: The author, 2026-11-17: lp-connected needs the feature gps, but components has no GPS row, so nothing can measure it. Add the component and a failing test first; on SM7150 location comes through the modem (QMI LOC / ModemManager location). Then research the way.

Waits
: the decision of a feature research session: the author has hard ones researched first (2026-11-17)

Opened
: 2026-11-17

Needs
: phone

Proof
: gps-fix

Rank
: 30


<a id="sim-removed-skips"></a>
### Checks that need the SIM skip, not fail, while it is out

Status
: done

Note
: Done 2026-11-17 (lab-tools #73 no_sim helper, surya-lab #123): with the SIM out, modem-registered, mobile-data, call-echo and sms-loopback say 'skip: no SIM card' (before the once-a-day stamp, so a skip costs nothing). After one reboot on devlab-health 0.1.6: 35 pass, 5 fail (the known gaps: fingerprint, sensors, cameras), 5 skip; calls, SMS and data stay 'works' at their last real measurement.

Opened
: 2026-11-17

Needs
: phone


<a id="mic-capture"></a>
### Sound recorded through the microphone

Status
: done

Note
: 



































































Two tries on 2026-11-11 in the test kernel. The Android route sets cleanly (TX DEC0 MUX=SWR_MIC, TX SMIC MUX0=ADC0, TX_AIF1_CAP Mixer DEC0, ADC1_MIXER, ADC1, MultiMedia2 Mixer TX_CODEC_DMA_TX_3) and the card's routing wires mic bias to AMIC1-3. Starting the capture stream fails: the TX SoundWire bus can no longer read from the codec (read underflow at DPN_PortCtrl of port 1; 'Program transport params failed'), so no recording is made. Not power management: the same with the bus, macros and codec kept awake. Next lead: the moment of failure is when the bus is reshaped for the stream - compare the TX controller's frame and port parameters with the phone's Android kernel. Compared with the Android kernel: the TX bus's port layout and timings match (ports 2-5 as on sm8250 mainline and the vendor), so not the port table. The first read of a port register (DP1 PortCtrl) at stream prepare fails while hundreds of codec register accesses worked at init. Next: trace the bus's transfers (dynamic debug on the SoundWire bus and the qcom controller, or a kernel with SoundWire debugfs - this one has none). Parked 2026-11-12: the lab-agent redesign after the 2026-11-11 incident comes first; resume from the next step above (order: open-commons-observatory decision 2026-11-12-the-redesign-first).

Done 2026-11-17 (bring-up): sound is recorded through both microphones on the kept kernel and through the UCM profile; proven by mic-hears-speaker and mic-top-hears-speaker. See docs backlog microphone and mic-ucm-capture.

About
: audio-mic

Opened
: 2026-11-11


<a id="mic-codec-init-timeout"></a>
### The microphone codec times out at initialisation

Status
: done

Note
: Solved 2026-11-11: the audio pin driver muxed gpio19 (TX SoundWire data) to function 1 and gpio23 (RX data) to 3, where the phone's own Android kernel has 3 and 2. With both corrected the TX bus no longer clashes, the codec initialises and the sound card is made with the codec on it. The clocks going to 0 were a consequence, not the cause.

About
: audio-mic

Opened
: 2026-11-11


<a id="modem-shutting-down"></a>
### The modem stays in shutting-down and will not go online

Status
: done

Note
: 





































































The modem stays in shutting-down from boot with the SIM in. tqftpserv 1.1.1 is installed; its read-write base is /tmp/tqftpserv and exists (an earlier note said a directory was missing - wrong: it checked the wrong paths). The loop: the modem writes /readwrite/lctoem.tmp, reads it back with rsize=0 seek=0, and itself ends the transfer at once - the option handling the Fairphone fix (pmaports !4747) changed. Next: compare tqftpserv 1.1.1 with upstream's rsize and seek handling, look at what the modem wrote, then one try with a fixed build. No calls, messages or data without the author's word.

Done 2026-11-17: tqftpserv 1.1.1 never wrote the modem's short state files; tqftpserv 1.3 from Alpine edge (tqftpserv@edge, provisioned) brought the modem online, Vodafone.de LTE. Research modem-online-tqftpserv.

About
: modem-data

Opened
: 2026-11-11

Needs
: phone


<a id="needs-a-sim"></a>
### A SIM card in the phone

Status
: done

Note
: Inserted by the author on 2026-11-11: the card is seen (1&1, present and ready).

Waits
: the author

About
: modem-data

Opened
: 2026-11-11


<a id="port-lpi-fix-to-branch"></a>
### Port the pin fix to the microphone kernel branch

Status
: done

Note
: 








































































The tested tree came from the phone's v7.1-rc3 source plus upstream's WIP; linux-phone-oco/linux's microphone branch has the audio pin driver laid out differently (no LPI_PINGROUP entries for pins 18-23 in that form). Port the fix deliberately, rebuild from the branch, boot it, and only then add it to pull request #1.

Done 2026-11-17: linux-phone-oco/linux PR 3 (fix/sm7150-lpass-lpi-swr-data-mux), in the kept kernel, queued as upstream-queue linux/sm7150-wcd/0001.

About
: audio-mic

Opened
: 2026-11-11

Needs
: phone


<a id="telephony-checks"></a>
### Telephony in the test suite

Status
: done

Note
: 











































































devlab checks: modem registered; mobile data (download a small file over the mobile connection); a call to the number in ~/.config/devlab/call-to, confirmed through the inbox (half-manual) or by a stand (automatic). First the modem must leave shutting-down.

Done 2026-11-17: surya-lab tests/health/telephony/ has sms-loopback and call-echo (once_a_day); mobile-data is the generic suite's telephony check.

About
: modem-calls

Opened
: 2026-11-11

Needs
: phone


<a id="sensors-and-the-mask"></a>
### Sensors probe: the registry kept current, sensorspd alone unmasked

Status
: done

Note
: Probe done 2026-11-17 (keeper-8, research 2026-11-17-sensorspd-probe-still-writes): with the configs at mtime 1230768000 the DSP still writes temp.json and sns_reg_version through hexagonrpcd (refused) and crashed 7 times in 25 s; the audio card needed a reboot. Not kept: sensorspd masked again, mtimes restored. The proof (proximity-reads) did NOT pass; per this item the way turns to sensors-registry-writes, which now carries the work.

About
: sensors

Opened
: 2026-11-11

Needs
: phone

Proof
: proximity-reads

Rank
: 10


<a id="sensors-registry-writes"></a>
### Fallback: hexagonrpcd serves a writable sensor registry

Status
: done

Note
: proven by a 150 s run with 0 ADSP crashes and monitor-sensor showing accelerometer, light, proximity and compass; research 2026-11-17-sns-reg-version-served. Lasting install not yet (transient run)

About
: sensors

Opened
: 2026-11-09

Needs
: phone

Proof
: motion-and-light

Rank
: 3


<a id="sleep-way-back"></a>
### A way back from a suspend that may not return: the watchdog kept armed through sleep

Status
: done

Note
: Done 2026-11-17 (surya-lab sleep/way-back.sh, build-wdt.sh, patches/qcom-wdt-keep-armed-in-suspend.patch; patched module in updates/ on the phone, acts as stock until 'enable'): idle fuse, probe through a suspend and the hanging cycle all reset the phone by the watchdog and it came back with no hands. Next: sleep-wake-uart with the cause of the hang: see 2026-11-17-way-back-measured.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone


<a id="sleep-cluster-params"></a>
### surya's own cluster sleep parameters in its device tree

Status
: in-progress

Note
: 2026-11-17 keeper-7: cycle 15 bt-on on the cp.dtb (0x41002244, 0x4100c244) 8 times: a real 15 s s2idle (RTC alarm wake), cluster S2 entered, cxsd/aosd/ddr 0 (research 2026-11-17-cluster-params-clean-yet-no-collapse). The parameters are not the blocker. Untried: the SH0 residual's owner, qcom_aoss prevent_* knobs, XO/VRM votes, USB gadget, display RSC.

Waits
: a deeper decision: WHAT holds CX, AOSS and DDR with an apps side that looks clean (cluster S2 used, CX/MX 0, sleep set zero but SH0 x=1,y=3) is unknown

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 2


<a id="floor-wlan-off"></a>
### Cycle with WLAN unloaded

Status
: done

Note
: Done 2026-11-17 (keeper-9): ath10k_snoc/core unloaded, cycle 15 bt-on: cxsd/aosd/ddr 0 -> 0. WLAN is not the holder. research/deep-sleep/2026-11-17-floor-wlan-off/README.md

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-udc-unbound"></a>
### Cycle with the USB controller unbound

Status
: done

Note
: Done 2026-11-17 (keeper-9): UDC a6f8800.usb unbound, cycle 15 bt-on: cxsd/aosd/ddr 0 -> 0. USB is not the holder. The rebind did not bring the lab link back (needed a hard reboot). research/deep-sleep/2026-11-17-floor-udc-unbound/README.md

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-aoss-knobs"></a>
### Write the qcom_aoss prevent_* knobs to off, then cycle

Status
: done

Note
: Done 2026-11-17 (keeper-9): knobs written 0 before cycle 15 bt-on: cx/ddr writes time out, 'ucore did not ack channel': the QMP link to the AOP is dead, so the knobs settle nothing; counters 0 -> 0. research/deep-sleep/2026-11-17-floor-aoss-knobs/README.md

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-suspend-late-dump"></a>
### A debug kernel that dumps held votes in late suspend

Status
: open

Note
: Only if the reads above leave the holder open: a debug patch (builder) with a pm notifier / syscore op that prints clk enable counts, regulator use counts and icc votes at dpm_suspend_late, out of tree; the keeper installs it as a kernel try and reads dmesg after the cycle.

Waits
: floor-read-holders and the subtractions above

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-research-sh0-aop"></a>
### Research: who holds the SH0 x=1,y=3 sleep vote, and why the AOP does not ack QMP

Status
: done

Note
: Answered 2026-11-17-sh0-and-aop-research; decision 2026-11-17-sh0-owner-by-tag; phone items floor-sh0-owner, floor-sh0-qup-tags, floor-aop-qmp-no-ack.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: research


<a id="floor-research-validity"></a>
### Research: is SH0 x=1,y=3 the blocker at all - counter validity, clocks/GDSC, late-suspend state

Status
: done

Note
: Answered by research 2026-11-17-floor-research-validity and decision 2026-11-17-floor-read-the-entry; phone items floor-entry-trace, floor-irq-quiet; build item suspend-irq-quiet-check.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: research


<a id="floor-entry-trace"></a>
### Read the suspend entry: RSC sleep flush, last-CPU idle state, IRQ delta (no kernel change)

Status
: done

Note
: Decision 2026-11-17-floor-read-the-entry. One cycle: way-back.sh cycle 15 bt-on, watchdog armed (BT-blocked cycles reset). Before and after: /proc/interrupts, every cpuN/cpuidle/stateN usage+time, pm_genpd idle_states of the cluster domain, wakeup_sources, suspend_stats, all qcom_stats nodes. During: tracefs events rpmh (rpmh_send_msg), power:cpu_idle, power:suspend_resume. Record a research row with: (1) is rpmh_send_msg state=sleep written after the last CPU_PM_ENTER, and its addr/data list; (2) the last CPU's idle state; (3) interrupts/s by source over the 15 s. Proven by: soc-sleeps stays the failing test; this item is done when the research row holds those three facts (not known yet until then).

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="floor-research-aop-view"></a>
### Research: what the AOP sees on the sleep flush; standby current as the arbiter

Status
: done

Note
: Answered by research 2026-11-17-floor-aop-view-and-standby and decision 2026-11-17-standby-current-is-the-arbiter; phone items floor-genpd-rows-and-regulators, floor-usb-runtime-pm, floor-standby-current-cycle

About
: deep-sleep

Opened
: 2026-11-17

Needs
: research


<a id="sensors-without-crash"></a>
### Sensors kept: hexagonrpcd with a served version marker made lasting, three boots without an ADSP crash

Status
: done

Note
: proven by three boots, 0 ADSP crashes, motion-and-light and proximity-reads pass (research 2026-11-17-sensors-lasting-install-three-boots); suspend with the helper left to sensors-across-suspend (1 crash after a 10 s freeze, n=1)

About
: sensors

Opened
: 2026-11-11

Needs
: phone

Proof
: motion-and-light


<a id="standby-r2-reboot-why"></a>
### Why surya rebooted by itself during standby run r2

Status
: done

Note
: proven by research 2026-11-17-r2-reboot-was-the-fuse (pstore console, journal, r2 logs read); r3 waits on decision 2026-11-17-r3-waits-on-the-bluetooth-choice, which the surya coordinator takes

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="sleep-irq157-quiet"></a>
### Quiet the Bluetooth UART wake irq 157 so Bluetooth-on standby is representative

Status
: done

Note
: proven by 4 bt-on 15 s cycles: no 'nobody cared', hci0 up, soc-sleeps read (cxsd/aosd 0). Cost: ADSP sensor_process crash after every suspend (4 of 4) - needs sensors stopped before suspend; reboot restored health

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 3


<a id="sensors-proximity-cover-witnessed"></a>
### Witnessed: cover the proximity sensor at the ear, see the reading go near

Status
: open

Note
: Expect: monitor-sensor --proximity prints near: 1 when a hand covers the top bezel and near: 0 when removed; ask the author for go before running it

Waits
: the author: hand over the top of the phone

About
: sensors-proximity-in-calls

Opened
: 2026-11-17

Needs
: phone


<a id="sleep-wakes-for-calls"></a>
### Waking from deep sleep for calls and messages

Status
: open

Note
: On the floor reached above: the modem's IPCRTR glink wakeup enabled (/sys/bus/rpmsg/devices/4080000.remoteproc:glink-edge.IPCRTR.-1.-1/power/wakeup), ModemManager's quick suspend/resume quieting the modem before suspend, and Sxmo's post-wake hook putting the phone back to sleep when the wake was not a call or a message (as postmarketOS does on the OnePlus 6; still reported unreliable there, pmaports 4989). Needs a SIM card - the author's hands. Proven by: a witnessed test wakes-for-call, to be entered in tests (a call to the sleeping phone rings within 5 s; an SMS sent to it arrives), and soc-sleeps passing in the same boot.

Waits
: the SIM back in surya (the author took it out 2026-11-17) and a witness for the call

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: wakes-for-call

Rank
: 6


<a id="suspend-irq-quiet-check"></a>
### Suite check suspend-irq-quiet: interrupts across one suspended cycle stay under a threshold (lab-tools)

Status
: done

Note
: A generic check in lab-tools health/suite/checks/ with its row in docs tests (ikb test): reads /proc/interrupts before and after one 15 s s2idle cycle and fails above the threshold, printing the top three sources. Fails today if floor-entry-trace shows a storm; threshold set from that reading, not guessed (not known yet).

2026-11-18: MOVED to lab-tools (docs backlog lab-tools/suspend-irq-quiet-check, rank 5, the lab-tools builder runs it). Not taken here; the keeper puts the built check on the phone when it lands.

About
: deep-sleep

Opened
: 2026-11-17

Proof
: suspend-irq-quiet


<a id="standby-test-in-lpoco-health"></a>
### The standby drain test lives in the health suite (lpoco-health) as a switchable test

Status
: open

Note
: The author (2026-11-17): the standby test belongs in the health suite under the lpoco roof, switchable (lpoco-health on/off), not a one-off script. Move sleep/standby-run.sh's measurement into a lpoco-health test: witness step 'unplug USB', start check that USB power is absent (refuse to score), >=60 min after a 10 min settle, logs per decision 2026-11-17-standby-drain-test. For the lpoco-health owner (lab-tools). Does not block r2.

Waits
: moved to lab-tools in docs (orchestration records it in the lab-tools build queue); not taken here

About
: deep-sleep

Opened
: 2026-11-17

Needs
: build


<a id="bt-suspend-proof"></a>
### Research: make the Bluetooth UART (QCA, serial@88c000, hci0) suspend-proof

Status
: done

Note
: Researched 2026-11-18: decision 2026-11-18-bt-suspend-way; steps queued as bt-trace-cycles, bt-sleep-cts-pulldown, bt-unbind-hook, bt-suspend-gate.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: research


<a id="surya-unreachable-after-suspend"></a>
### surya unreachable after a real systemctl suspend: the author's power cycle, then the cause

Status
: done

Note
: Phone work is PARKED until it answers. When it does: read pstore/ramoops and journalctl -b -1 first (why it did not return: the 30 s fuse was defused for the try; sxmo autosleep still running?). Rules for any further real-suspend try: the watchdog ARMED through the suspend (way-back.sh fuse), sxmo autosleep stopped first, sensorspd restore via a delayed start (sleep hook start is refused while suspend.target is queued - research 2026-11-18-systemctl-suspend-leaves-sensors-stopped). Meanwhile research and build items go on without the phone.

2026-11-18: the author power-cycled it; surya answers again on 7.1.0-sm7150-calls+ (up 07:21Z). The next keeper reads pstore/ramoops and journalctl -b -1 first for the cause.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 0


<a id="bt-trace-cycles"></a>
### Bluetooth s2idle: 20x15 s and 3x120 s way-back cycles bt-on, wakeup ON, with hci_qca dyndbg and geni irq trace; read storm vs crash order

Status
: done

Note
: 20x15 s done: no crash, storm in 1 of 20 (research 2026-11-18-bt-trace-20x15-no-crash); proof bt-no-irq-storm not passed; 3x120 s impossible under the 30 s fuse - needs a longer-fuse way-back

2026-11-18 coordinator: ACCEPTED as done on research 2026-11-18-bt-trace-20x15-no-crash (20 x 15 s: no controller crash, irq 157 storm in 1 of 20 cycles). The 3 x 120 s cycles are dropped: the 30 s fuse cannot hold a 120 s sleep and a longer fuse is not worth building - long sleeps are covered by loops of 15 s cycles (as the standby run does). The stopgap sleep/bt-trace.sh goes when lpoco-health-suspend-trace-hook lands.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-no-irq-storm

Rank
: 1


<a id="bt-sleep-cts-pulldown"></a>
### One-shot dtb: CTS pull-down in qup-uart3-sleep like sc7180-trogdor; same cycles as bt-trace-cycles

Status
: open

Note
: 2026-11-18 tried once: dtb booted healthy, then the phone hung in the first 15 s bt-on cycle and did not return (research 2026-11-18-cts-pulldown-dtb-hangs); needs a power hold; then decide: read pstore/journal, or repeat once to tell a one-off from the dtb

2026-11-18 coordinator: NOT repeated now. One try hung the phone beyond the fuse; a repeat costs another power hold and tells little. bt-suspend-gate (no dtb change) is next; come back here only if the gate leaves the storm.

Waits
: a deeper decision: the pull-down dtb left the phone off USB past the 30 s fuse (one try, research 2026-11-18-cts-pulldown-dtb-hangs); not repeated - bt-suspend-gate first

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-no-controller-crash

Rank
: 2


<a id="bt-suspend-gate"></a>
### sxmo autosleep gate: no rtcwake while hci0 is not UP or an rfkill is in D state

Status
: done

Note
: proven by the gate function on the phone: safe with hci0 UP, unsafe with hci0 down, safe again; devlab-usb-awake carries it (lab/devlab-usb-awake, provisioned by the flash overlay), test autosleep-bt-gate

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-rfkill-not-stuck

Rank
: 2


<a id="sxmo-autosleep-off-lasting"></a>
### A lab phone must not idle-suspend: sxmo autosleep off through provisioning, with a health check

Status
: done

Note
: proven by autosleep-off.sh on the phone 2026-11-18 11:21Z: wake lock devlab-usb held, devlab-usb-awake active, suspends steady at 24 over 20 s. Follow-up: audio (sound-card, mic, call-audio-path) fails and adsp crashed 4x after the suspend loop - check on next boot.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="devlab-usb-awake-hold-through-resume"></a>
### Provision the phone with the always-held devlab-usb-awake (PR 195): it still runs the 2026-11-10 script

Status
: done

Note
: proven by autosleep-wakelock-held; script on phone = repo main, service restarted, no reboot

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: autosleep-wakelock-held

Rank
: 1


<a id="screen-turns-off-by-itself"></a>
### The screen turns off by itself and back on - is it ours? (the author's question)

Status
: done

Note
: proven by autosleep-wakelock-held + autosleep-service-active pass (suite 2026-11-18); no suspend entry since 11:17:41 (20+ min, wake lock devlab-usb held); cause per research 2026-11-18-screen-blanks-by-itself: sxmo autosleep loop on USB, stopped by the wake lock

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="who-runs-rtcwake-99999999"></a>
### Who runs rtcwake -m mem -s 99999999 on the phone? (it replaced try 4's 15 s alarm)

Status
: done

Note
: proven by research 2026-11-18-who-runs-rtcwake-99999999: sxmo_autosuspend.sh -> sxmo_suspend.sh; devlab-usb lock holds it; tries keep the lock or take sxmo_not_suspendable

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="surya-unreachable-after-try4"></a>
### surya did not return from real suspend try 4: the author's power cycle, then read /var/tmp/sus-try, pstore, journalctl -b -1

Status
: done

Note
: Read-back done (research 2026-11-18-try4-read-back): fuse never bit; stray rtcwake -m mem -s 99999999 after the fuse marker; cause not decided by logs. Remaining: trace who ran that rtcwake; the fuse-bite-through-suspend proof (cycle probe) needs an attended window - no real systemctl suspend until then.

2026-11-18: READ (surya-lab PRs 216-217): no boot between 11:45 and the author's hold at 12:16, so the fuse never bit; the last journal lines show rtcwake -m mem -s 99999999 replacing the 15 s alarm; pstore empty. Next: who-runs-rtcwake-99999999, then the attended cycle probe.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 0


<a id="read-probe-drop-1358"></a>
### Read how the 13:58 probe drop ended (read only): reset that failed to boot, or a hang?

Status
: done

Note
: proven by research 2026-11-18-probe-drop-1358-read: a hang after clean resume, pretimeout without reset; read only

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="surya-lab-owner-and-watch"></a>
### surya-lab: an **Owner** line in AGENTS.md and [host] watch = true in device.toml

Status
: done

Note
: Owner line in AGENTS.md, [host] watch = true in device.toml; tad check green

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 5


<a id="resume-stall-wcd9370-adsp"></a>
### Research: why a resume from s2idle stalls CPU1 (wcd9370 / ADSP resume errors, RCU stalls for minutes, no reset)

Status
: done

Note
: Answered by research 2026-11-18-resume-stall-how-it-stands and decision 2026-11-18-resume-stall-way; steps resume-stall-way-back, resume-stall-repro-attended, resume-stall-stop-clients.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: research

Rank
: 1


<a id="resume-stall-way-back"></a>
### Stalled-resume way back: sysctl panic_on_rcu_stall=1, kernel.panic=5 on the phone

Status
: done

Note
: proven by way-back-panic-on-rcu-stall and way-back-panic-reboots-soon passing on the phone (kernel.panic_on_rcu_stall=1, kernel.panic=5) via /etc/sysctl.d/90-lpoco-way-back.conf, also in device.toml overlay. way-back-ramoops-present still fails: ramoops is not reserved in the dtb (0 iomem lines), so a panic is not kept across the reboot - a dt item

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: way-back-panic-on-rcu-stall

Rank
: 1


<a id="health-cycle-probe-attended"></a>
### Attended: way-back.sh cycle probe with the author present (proves the fuse bites on the real path, nothing suspended for long)

Status
: done

Note
: RUN 2026-11-18 13:57 with the author's go; read after his power hold: previous journal ends 'watchdog0: pretimeout event' 12:58:15, pstore empty - the fuse bit (reset), the phone did not reboot itself (research 2026-11-18-probe-previous-journal-pretimeout-then-silence). Open: why no self-boot after the bite - needs an attended window (fastboot/reset reason). No more unattended tries.

2026-11-18: DONE - it ran (13:57Z) and was read (research 2026-11-18-probe-drop-1358-read, resume-stall-wcd9370-adsp). Superseded by resume-stall-way-back and resume-stall-repro-attended.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="resume-stall-repro-attended"></a>
### Attended repro: way-back.sh cycle 15 probe (no stop-sensors) with the sysctls set; read the panic's stack from pstore

Status
: open

Note
: Attended (the author present, fuse 30 s). Expected: ADSP crash after resume, stall, panic, reboot within ~40 s, pstore dmesg with CPU1's state. Record what CPU1 is stuck on as research; if no reboot comes, the stall hang is a total one: go to surya-kernel-pmic-wdt.

Waits
: resume-stall-way-back (sysctl way back first), then the author present

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: way-back-ramoops-present

Rank
: 2

Witness
: person


<a id="resume-stall-stop-clients"></a>
### Sleep hook: stop sensorspd/FastRPC helpers before, start after, also after a real systemctl suspend; 20 attended cycles, no ADSP crash

Status
: open

Note
: Merges with sleep-fastrpc-helpers (same hook); proof also: no 'fatal error received' and no 'IRQ sync failed to resume' in dmesg across the cycles. Decision 2026-11-18-resume-stall-way layer 2.

Waits
: resume-stall-repro-attended

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-no-controller-crash

Rank
: 3


<a id="sleep-standby-current"></a>
### Standby current measured beside Android's

Status
: open

Note
: r4 SCORED: aborted/partial, unscorable (4 samples, median 120 mA, 63% asleep); aborted by irq 157 + BT SSR at 22:40:48; hang after = sxmo suspend loop on stuck BT SSR, rfkill D-state. Next r5: BT off in cycle, sxmo autosleep stopped, needs unplug. See research 2026-11-18-r4-aborted-partial-and-the-hang.

2026-11-18: r4 aborted/partial (unscorable: 4 clean samples). Bluetooth keeps ending the runs: irq 157 'nobody cached' + QCA controller crash (SSR) in a bt-on cycle; after the stop sxmo's autosleep kept rtcwake -m mem looping, rfkill procs stuck on the misc_open mutex, USB gone. r5 needs: BT off in cycles OR a suspend-proof Bluetooth, sxmo autosleep stopped, sensorspd stopped, the author's unplug.

Waits
: the author present to unplug, and a real way back (resume-stall-way-back, pmic wdt): r5 is not attempted before

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 1

Witness
: person

Go until
: 2026-11-19T19:23:59+01:00


<a id="ramoops-reserved-dt"></a>
### Reserve ramoops in the device tree so a way-back panic is kept (way-back-ramoops-present)

Status
: done

Note
: Proven by the phone, no dtb try needed: the ramoops node (4 MiB at 0x9d800000) is already in the live device tree and bound (pstore 'Registered ramoops', platform device 9d800000.ramoops). The test wrongly grepped /proc/iomem for 'ramoops'; iomem shows the region as 'reserved'. Test fixed to read the bound platform device; way-back-ramoops-present passes on 7.1.0-sm7150-calls+. NOT exercised: a panic actually kept across a reboot (pstore empty now) - that waits for resume-stall-repro-attended.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: way-back-ramoops-present

Rank
: 0


<a id="surya-follows-template"></a>
### surya-lab follows the device template's device layer from docs (devicebase.toml pin 0.17.0, tables markers, [why] lines)

Status
: done

Note
: proven by tad check green (13 tables) and follow.sh --source docs v0.17.0 moving the pin 0.16.0 -> 0.17.0; device:begin/end markers added, devicebase.toml now source/version/own/[why]; device layer text identical to docs'

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 4


<a id="surya-silent-after-sxmo-apk"></a>
### surya went silent after the sxmo-utils@lab install: asleep again? (read once it answers)

Status
: done

Note
: proven by journal: no suspend, uptime 4:40 unbroken, usb0 carrier lost 15:36 and back 17:47 (cable unplugged, as the author said); ModemManager and sxmo-utils installed; NM manages usb0 only as USB Networking; suite healthy 44 pass 0 fail

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 0


<a id="drop-stale-generic-file"></a>
### Drop the stale root file 'generic' (device-template's old 'What a device base takes' header)

Status
: done

Note
: git rm generic; tad check green

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 4


<a id="sxmo-config-migration"></a>
### sxmo says 'configs need migration' after the sxmo-utils@lab install: decide per file, record why, clear it

Status
: done

Note
: proven by sxmo_migrate.sh state: all configuration files up to date; see log 2026-11-18-2100-sxmo-config-migration

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 5


<a id="pmic-loop-recovery"></a>
### After the PMIC bite: is S2 still enabled and is the reboot loop gone? Stop it, record the way back

Status
: done

Note
: proven by the phone 2026-11-18 19:13Z: after the author's full power-off from eOS recovery (30 s, USB out) surya booted calls+ and stayed up >2 min (loop gone); PMIC regmap 0-00: S2_CTL 0x856=0x01, S2_CTL2 0x857=0x00 (S2 disabled). Way back from a PMIC loop: power off from eOS recovery (pmOS reboots instead), wait 30 s USB out, boot; a power cycle clears S2. Open for upstreams: the series must stop S2 on stop/unbind, or a proof ends with S2 cleared. Next: way-back-pick-watchdog-by-identity.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="pmic-bite-then-pmicwdt-boot-check"></a>
### Bite, then boot the pmicwdt kernel: no loop, dyndbg shows S2 running at probe

Status
: open

Note
: Not urgent (upstreams coordinator): proves the lane rule. Steps: bite (PMIC wdt short timeout, unpetted) with the one-shot pmicwdt+ kernel at 8b2283da3 and dyndbg; then the next boot is the pmicwdt kernel again (NOT calls+): expect NO reboot loop; dmesg shows S2 running at probe (HW_RUNNING set, the core pets it); then an orderly reboot clears S2 (patch 6/6: stop_on_reboot). Result and the dmesg lines go to the upstreams coordinator (cover letter).

Waits
: an attended window (the author present with the eOS-recovery power-off as the way back), way-back-pick-watchdog-by-identity done, kernel rebuilt at 8b2283da3 (patch 6/6)

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 9

Witness
: person


<a id="way-back-pick-watchdog-by-identity"></a>
### way-back.sh picks the APSS watchdog by identity, not /dev/watchdog0

Status
: done

Note
: repo + dry run: way-back.sh picks qcom_wdt by parent 17c10000.watchdog (never an identity of PM8916), standby-run.sh defuses through it, health check way-back-apss-watchdog-by-identity; on kernel calls+ fuse 10 armed watchdog0 and defuse stopped it, seen; not yet run on pmicwdt+ (where the numbers swap)

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="kept-kernel-with-pmic-wdt"></a>
### The kept kernel carries the PMIC watchdog driver (patch 6/6): then the after-a-bite rule is unnecessary

Status
: open

Note
: The author (2026-11-18): the lane rule 'after any PMIC bite the next boot must carry pm8916_wdt' is a workaround kept in heads and briefs; make it unnecessary. Rebuild the kept kernel (7.1.0-sm7150-calls+ branch) WITH the PMIC watchdog series incl. patch 6/6 (grenudi/linux topic/pmic-wdt-wake-in-suspend 8b2283da3: stop_on_reboot/stop_on_unregister) and &pm6150_wdt enabled in the kept dtb, so every boot - the kept one included - finds S2 running after a bite and feeds or stops it. Steps: build (same recipe as pmicwdt+, one release name, e.g. 7.1.0-sm7150-calls+ rebuilt or 7.1.0-sm7150-calls2+), install, ONE one-shot try (boot-counted, no bite), health; only then promote it as the kept kernel (devlab/lpoco lab kernel keep? read its --help; the old kept one stays as the fallback entry). Proof: no PMIC wdt left unattended without a driver: the test 'kept kernel has pm8916_wdt' passes; then remove the WORKAROUND(kept-kernel-with-pmic-wdt) markers (the items surya-kernel-pmic-wdt, way-back-pick-watchdog-by-identity, way-back.sh). Attended window for the PROMOTION only (a bad kept kernel is the risk): the plain-words ask goes through the coordinator.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 6

Witness
: person

Go until
: 2026-11-19T20:03:42+01:00


<a id="surya-steps-claimed"></a>
### Claim surya's bring-up steps in its own base (ikb step), proven ones first

Status
: done

Note
: proven by 113 step claims in data/steps.json from suite run 20261118-191339: done 11, partial 2, failing 12, open 6, unknown 82

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 0


<a id="surya-steps-map-history"></a>
### Map surya's history to bring-up steps: raise the 82 unknown (claim from older runs, research, log)

Status
: done

Note
: mapping done 2026-11-18; the claims it led to are made under surya-step-checks (2026-11-19)

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 0


<a id="surya-adsp-audio-boot-race"></a>
### A boot can come up with the ADSP lacking its audio services (no sound card): find why, make it self-heal

Status
: open

Note
: 2026-11-18 20:45 keeper: devlab-audio-heal unit written, on the phone, card-present path run (ok); restart path unproven by the script; cause not read. Left open.

About
: audio-speaker

Opened
: 2026-11-18

Needs
: phone

Proof
: sound-card

Rank
: 3

Witness
: person


<a id="surya-awake-from-package"></a>
### The wake lock comes from the lpoco-awake package, not a hand-put script

Status
: done

Note
: proven by soc-sleeps precondition + suite 20261118-203654 on kept calls+: lpoco-awake.service enabled and active (awake-wakelock-held, awake-service-active pass), wake lock never dropped through the swap (both locks held, then lpoco-awake alone), devlab-usb-awake disabled and its script/unit removed (lab-pieces pass 'missing'); /etc/devlab-allow-autosleep never existed so nothing to move. Retired the stale autosleep-off check (repo and phone). No suspend, watchdog untouched.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 1


<a id="sxmo-migration-diff"></a>
### Settle which way the 4 migrated sxmo configs differ: package newer or ours newer?

Status
: done

Note
: proven by read-only diff on the phone: plain backups == package defaults == live; .needs-migration are the old ones; research 2026-11-18-sxmo-migration-diff-read. Nothing changed on the phone.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 3


<a id="pmic-kernel-8b2283da3-build"></a>
### Build the kept-kernel candidate with the PMIC watchdog series incl. patch 6/6 (8b2283da3): one-shot try, no bite

Status
: done

Note
: proven by one one-shot try of 7.1.0-sm7150-calls2+ (grenudi/linux 8b2283da3 on calls, pm6150_wdt on, huaxing dtb): booted in 72 s; dmesg pm8916-wdt probe ok, 'POFF reason 0x2 0x0', 'S2 reset control was 0x1'; watchdog never opened, no suspend, no bite; try health 2 fail (boot-warnings clk.c:1047 at 0.88 s in deferred_probe; bt-no-controller-crash 1 line), back on kept calls+ healthy 76 pass 0 fail (run 20261118-231104)

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="calls2-vs-calls-fails"></a>
### Compare calls2+'s two suite fails against calls+ (boot-warnings clk.c:1047, one bt controller-crash line)

Status
: done

Note
: proven by stored runs: clk.c:1047 NEW (calls2+, pmicwdt; not calls+, not pmicwdt+); bt line not in any stored run. Next: calls2+ try saves dmesg before promotion

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="host-check-stale-pieces"></a>
### lpoco host check reads 4 phone pieces STALE: reinstall or fix what device.toml declares

Status
: done

Note
: proven by suite run 20261119-050557 healthy; host check to read clean after next boot report (not yet re-read)

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 1


<a id="clk-1047-stack-on-calls2"></a>
### Read the clk.c:1047 warning's stack on calls2+ (new with the PMIC watchdog series?)

Status
: done

Note
: proven by the stack read from the try's own dmesg: research clk-1047-is-the-dsi-pll-lock-failure

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="surya-base-image-named"></a>
### Name surya's base image: sha256, source URL and Nura version, and KEEP the file

Status
: done

Note
: proven by research surya-base-image-named: sha256s recorded, files kept, source not found

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: -1


<a id="surya-audio-cleanup"></a>
### Careful, read-first cleanup of ~/Projects/surya-audio (56 GB; /home is at 94%)

Status
: open

Note
: From orchestration (patrol): /home 94%, about 65 GB free; ~/Projects/surya-audio is 56 GB, the largest tree. ORDER: (1) MEASURE: du by top-level dir and by worktree/obj dir (du -sh, sorted), list git worktrees (git -C ~/Projects/surya-audio/linux worktree list) with status (clean?), branch, merged/pushed?, last use; list the kernel entries installed on the phone/ESP and which obj dir/release each came from (kept calls+, pmicwdt+, calls2+ ...). (2) PLAN in a research row BEFORE deleting: every path, its size, the proof it is unused (what references it: none/entry/keeper), and what regenerates it. (3) REMOVE ONLY what is provably unused: (a) build output dirs (obj-*) of kernel builds no installed entry, try, or kept kernel references, AND not needed to promote calls2+ (keep calls+'s and calls2+'s trees and objs until kept-kernel-with-pmic-wdt is done); (b) worktrees that are CLEAN (git status empty), whose branch is landed or pushed - use 'git worktree remove' (it refuses a dirty one; never rm -rf a worktree, never --force), then 'git worktree prune'; (c) regenerable caches (ccache/pip-less caches) if they exist and the next build only gets slower. NEVER: the kept kernel's and calls2+'s source+obj, the current try, any tree a running keeper uses (wt-surya-keeper-*, a lease held), the .git dirs, the dtb/vmlinuz/modules the entries were installed from (keep the artefacts needed to reinstall the kept kernel), anything with uncommitted work or an unpushed branch. Doubt = keep and list it. (4) Report what was freed (GB per category) and the free space of /home before and after to the surya coordinator; land the research row (the deletion list).

CAUTION (top coordinator, after orchestration's cleanup removed a worktree of a builder that was still running: clean, nothing lost, but its next command failed): an idle mtime is NOT proof a worktree is unused. BEFORE removing ANY worktree or build dir: (1) the worktree name's run id (wt-surya-keeper-<run>, wt-... ) against the RUNNING sessions (mcp list_sessions running / ListAgents; a Launcher: ... session whose turn is in progress); (2) any lease held (lpoco lab keeper status); (3) lsof/fuser +D on the path (no process has it open or as cwd); (4) a build in progress (ps for make/ninja/clang/rustc/cargo under the path). Only when ALL are clear remove it - and not in the same hour a keeper is running. Doubt = keep and list it.

NEVER DELETE (orchestration, urgent): both copies of the Nura base image 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img (~/Projects/surya-audio/image/ and image-fresh-stock/) and any other stock/base image or flashing artefact; the cleanup waits for surya-base-image-named (sha256 recorded).

Waits
: surya-base-image-named done (sha256 recorded first)

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 2


<a id="calls2-rebuild-with-clang"></a>
### Rebuild the calls2+ tree (c88ed67e0) with calls+'s clang + LTO/CFI config, then compare the clk warning

Status
: done

Note
: proven by one try of calls3+ (research clk-1047-calls3-clang-still-warns): warning stays under clang

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="surya-base-image-source-recorded"></a>
### Record the base image's source pattern and that it has rotated off: image-fresh-stock/ is the ONLY copy

Status
: done

Note
: proven by research surya-base-image-source-recorded; image-fresh-stock untouched

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 1


<a id="shell-past-glue-into-rust"></a>
### Move surya-lab's shell past glue into Rust, as each file is touched (about 844 lines)

Status
: done

Note
: closed by the author's word, docs session-log 2026-11-19-author-shell-stays: 'i dont think its necessary, too much work.. if we dont rely on it much i say we leave them as is for now'. Existing shell stays as it is: no migration, no move-when-touched rule. One rule stays: a new script with logic starts in Rust (rust-script for a single file).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Rank
: 40


<a id="surya-licences"></a>
### Licences for surya-lab: LICENSE files, SPDX/REUSE coverage, README line, a CI check that every tracked file is covered

Status
: done

Note
: 2026-11-19 keeper: LICENSE (CC-BY-SA-4.0), LICENSE-MIT/APACHE, LICENSES/ (GPL-2.0-only, GPL-3.0-or-later, BSD-3-Clause, CC-BY-SA symlink), REUSE.toml per path, README line, bin/licence-check byte-copied from device-template (make verify + CI). Check FAILS on main (461 uncovered, rc 1), PASSES after. Third-party: kernel patches GPL-2.0-only; hexagonrpcd patch GPL-3.0-or-later (its headers); UCM BSD-3-Clause (alsa-ucm-conf) - UNKNOWN, TO BE CHECKED: whether UCM lines were carried from another author's upstream file.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 3


<a id="surya-test-layer-default"></a>
### The test layer becomes surya's default boot (attended)

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). The bare system is the only one: surya-bare-root-default. Before: From orchestration, second of three: once surya-test-layer-entry is proven, make the multi-user.target entry the DEFAULT boot for the lab phone (the sxmo session then only on request), recorded in device.toml. It changes what the phone shows at power-on: attended window with the eOS-recovery power-off as the way back; plain-words ask through the coordinator first (witness=person).

Waits
: surya-test-layer-entry proven; the author's go (it changes what the phone boots by default)

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 13

Witness
: person


<a id="clk-1047-bisect-pmic-wdt-series"></a>
### Find which of the 7 PMIC wdt commits (or PM8916_WATCHDOG=y) brings clk.c:1047 on boot

Status
: done

Note
: proven by: calls+/calls3+/calls4+ all show the warning; dtb discriminator unbootable with no log; stopped per coordinator decision; see research clk-1047-display-side-series-cleared. Real fix: dsi-pll-lock-failed-sm7150.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: soc-sleeps

Rank
: 0


<a id="surya-step-checks"></a>
### Write health-suite checks for surya's daily-usable-phone steps that have no proof test

Status
: open

Note
: 2026-11-19 keeper: pon-reason.sh added (skip: mainline qcom-pon exposes no reason; needs driver or SDAM read). standby-current needs a suspend: attended window only (fuse). reset-types: nothing readable in sysfs, not written.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 1

Witness
: person

Go until
: 2026-11-19T20:03:43+01:00


<a id="surya-suspend-stop-config"></a>
### device.toml [health] suspend_stop = ["sensorspd"]; the sensors-after-suspend wording drops 'under Sxmo'

Status
: done

Note
: keeper 2026-11-19: device.toml [health] suspend_stop = [hexagonrpcd-adsp-sensorspd.service] (unit name from way-back.sh; field exists in lab-tools manifest lib.rs). Repo-only; tad check green; lpoco-manifest not installed here so schema check not run. NOT done: the 'under Sxmo' wording of sensors-after-suspend lives in the docs repo (docs/data/tests.json, orchestration's), sent to the coordinator. Proof on phone = first suspend cycle after test-layer-entry (attended).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 5


<a id="surya-sxmo-from-nura"></a>
### Back to Nura's own sxmo-utils (leave the lab apk sxmo-utils@lab)

Status
: done

Note
: proven by apk list -I: all 8 sxmo-utils pieces 1.18.1-r4 (alpine community, no @lab package); @lab repo lines removed from /etc/apk/repositories; sxmo (superd, sway, sxmobar) still up, wake lock held; suite 82 pass 0 fail (healthy). Note: apk triggers ran boot-deploy/mkinitfs. The .needs-migration files are only the old copies in /home/user/migration-backup-20261118, none live. Package set from alpine v3.24 community (Nura's mirror carries no sxmo-utils).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 0


<a id="surya-sxmo-suspend-series"></a>
### surya runs sxmo-utils from our fork (sxmo-utils@lab): suspend retries back off, the sensors daemon is stopped and started around each suspend

Status
: done

Note
: WITHDRAWN 2026-11-19 (upstreams coordinator; docs #586, #599): the author's yes to the hardware-test layer (docs decision 2026-11-19-hardware-test-layer) withdrew the sxmo suspend series; grenudi/sxmo-utils is archived (still public), the lab apk is retired, surya goes back to Nura's own sxmo-utils (surya-sxmo-from-nura). suspend-retry-backs-off has no customer; sensors-after-suspend moves to lpoco-health's suspend cycle (surya-suspend-stop-config). No proof will run.

2026-11-18 package part DONE (no suspend): sxmo-utils 1.18.1_p20261118-r0 @lab installed on surya (all 8 sxmo-utils* subpackages; modemmanager, mmsd-tng, vvmd pinned in world first - the new -common no longer pulls them and apk would have purged them; world backup /root/world.before-sxmo-lab). Wake lock devlab-usb held throughout; suite healthy 44 pass 0 fail. Left: the two suspend tests (suspend-retry-backs-off, sensors-after-suspend), attended window only, fuse armed, after ramoops-reserved-dt. Packaging note for lab-tools: sxmo-utils-common should depend on modemmanager (or keep the deps of -r4).

About
: sensors

Opened
: 2026-11-18

Needs
: phone

Proof
: suspend-retry-backs-off,sensors-after-suspend

Rank
: 3


<a id="surya-layer-declared"></a>
### Declare surya's device layer in device.toml under [layer]

Status
: done

Note
: device.toml [layer] declared (kernel, boot, firmware, 6 files); parsed by lpoco lab 0.24 without error; no packer/validator run: lpoco-manifest only emits the schema; kernel tag is a branch (test/surya-calls) and no config fragment exists in this base; packer script not run

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 6


<a id="lpoco-health-suspend-trace-hook"></a>
### lpoco-health suspend cycle: pre/post hooks or a --trace option (dyndbg, irq trace) so probes need no wrapper

Status
: done

Note
: lab-tools PR 257 (landed): lpoco-health suspend cycle --before CMD / --after CMD (sh -c; before refuses the cycle on failure, after always runs, both in the report's hooks; hook stdout to stderr). Tests health/tests/suspend_cycle.rs. Next: sleep/bt-trace.sh uses them, then is removed; standing manifest hooks not built.

Waits
: lab-tools lpoco-health-suspend-trace-hook (docs, project lab-tools, rank 8), built by the lab-tools builder

About
: deep-sleep

Opened
: 2026-11-18

Needs
: build


<a id="surya-layer-kernel-pinned"></a>
### Pin surya's kernel in [layer.kernel] by an exact commit and add a config fragment

Status
: done

Note
: proven by read-back: device.toml [layer.kernel] tag=29d92793b (exact), config=kernel/surya.config (running config via /proc/config.gz, savedefconfig round-trips); host check parses; tad check ok. Unproven: a rebuild from the fragment (the packer's first run).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 7


<a id="surya-user-config-declared"></a>
### Declare the sxmo user configs the lab cares about as [[user_config]] in device.toml

Status
: done

Note
: proven by the phone 2026-11-19 ~08:15: suite run 20261119-071125 healthy (86 pass, 0 fail); conky.conf, bonsai_tree.json, profile, sway each byte-identical to its package default (cmp on the phone); device.toml declares all four

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 2


<a id="devlab-kernel-try-cmdline"></a>
### devlab kernel try NAME --cmdline: a one-shot kernel command line

Status
: done

Note
: 2026-11-19: landed in lab-tools #272 (v0.32.1, installed on the host): kernel try --cmdline. Surya's use of it is surya-test-layer-entry. (Not yet seen booting with the cmdline once on surya: that is that item's run.)

Waits
: lab-tools: an entry-only install or 'kernel try --cmdline' for the RUNNING release (asked of orchestration 2026-11-19); surya-lab#373 has the refusal text

About
: deep-sleep

Opened
: 2026-11-17

Needs
: build

Proof
: devlab kernel try NAME --cmdline noirqdebug boots with it in /proc/cmdline once, then stock/kept


<a id="surya-key-chatter-resin"></a>
### Phantom key edges on pm8941_resin/pwrkey: screen goes off during use

Status
: done

Note
: CLOSED 2026-11-19 (coordinator): no hardware edges - a 22 min read-only capture saw 0 key events on pwrkey/resin/gpio-keys and both PMIC key IRQ counts at 0 since boot (6.7 h) (research key-chatter-idle-capture-no-edges, PR 377). The screen going off by itself was software: sxmo's autosleep/autosuspend loop on USB, answered by screen-turns-off-by-itself (surya-lab#207) and the always-held wake lock (PR 296). If the author sees it again with the wake lock held: reopen with the time (then the attended capture + sxmo idle/screenoff hook read).

Keeper 2026-11-19 08:30: idle capture 22 min + IRQ counts 0 since boot: NO hardware key edges (research key-chatter-idle-capture-no-edges). Open: capture while author uses the phone (attended), sxmo idle/screenoff hook read, DT nodes read.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 3


<a id="surya-layer-cmdline-source"></a>
### On surya, find which kernel cmdline source Nura's boot-deploy reads: /etc/deviceinfo deviceinfo_kernel_cmdline or /usr/lib/kernel-cmdline.d/*.conf, and that both together do not double it

Status
: done

Note
: proven by reading boot-deploy get_cmdline and /proc/cmdline; research 2026-11-19-surya-cmdline-source

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 6


<a id="bt-unbind-hook"></a>
### Sleep hook: unbind 88c000.serial:0 from hci_uart_qca before suspend, bind after (never rfkill); same cycles plus BT audio reconnect

Status
: open

Note
: Step 3, only if steps 1-2 leave controller crashes. Hazard: BT-off s2idle hung twice; run with watchdog and ramoops armed.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-hci0-up

Rank
: 3


<a id="sleep-fastrpc-helpers"></a>
### FastRPC helpers stopped across suspend; the sensors back

Status
: open

Note
: 2026-11-18 keeper try 4 (unattended per coordinator GO, fuse armed): phone did not return, no watchdog reset; needs the author's power cycle (attended window), then read /var/tmp/sus-try, pstore, journal. Not retried.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: motion-and-light

Rank
: 4


<a id="health-suspend-cycle-proof"></a>
### Proof of the health suite's suspend cycle on surya (lpoco-health suspend cycle --seconds 15)

Status
: open

Note
: Cites docs backlog health-suspend-cycle (lab-tools lpoco-v0.4.1, PR 125, done): the way-back cycle as a verb of the health suite. On surya: device.toml [health] suspend_guard = the kept-armed watchdog (way-back.sh fuse), suspend_quiet = the serial wakeup file (88c000.serial power/wakeup); then 'lpoco lab suite put now' and 'lpoco-health suspend cycle --seconds 15' (watchdog armed, sxmo autosleep stopped first, sensorspd stopped around it, USB attached, no unplug). Proof: soc-sleeps in that boot's report turns from skip to pass or fail (an honest number, not a skip). Window: the first keeper idle window after lab-machine #47 (lpoco host prepare now, family 0.4.1) is done - orchestration restarts devlab-watch@surya-lab and says so.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: soc-sleeps

Rank
: 4


<a id="sensors-proximity-in-calls"></a>
### Proximity blanks the screen at the ear in a call

Status
: open

Note
: 2026-11-19 keeper (unattended): read-only look. sxmo-utils scripts/core/sxmo_proximitylock.sh already reads iio-sensor-proxy (monitor-sensor --proximity), no sysfs file; on the phone monitor-sensor shows 'Has proximity sensor (near: 0)'; proximity-reads passes (run 20261119-071125). No code change needed. What is left is the witnessed step (sensors-proximity-cover-witnessed): hand over the top in a call, screen blanks, lifting brings it back; plus panel calibration check.

Opened
: 2026-11-17

Needs
: phone

Proof
: proximity-reads

Rank
: 12


<a id="floor-sh0-owner"></a>
### Find who holds the SH0 x=1,y=3 sleep vote and drop it

Status
: open

Note
: Paused 2026-11-17 by decision 2026-11-17-floor-read-the-entry: read the entry first (floor-entry-trace), then decide whether the SH0 owner hunt resumes.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps

Rank
: 15


<a id="bt-pairing"></a>
### Bluetooth pairs and carries audio: from partial to works

Status
: open

Note
: The author, 2026-11-17: bluetooth is partial (controller and powered pass). A works test: pair with a device the lab keeps, carry audio or a file; witnessed where a person must confirm.

Opened
: 2026-11-17

Needs
: phone

Proof
: bt-pairs

Rank
: 40


<a id="volte-and-emergency"></a>
### VoLTE and emergency calls, to finish calls and messages

Status
: open

Note
: The author, 2026-11-17: confirm first whether today's working calls go over VoLTE (Germany has switched 3G off; read the modem's call and IMS state during the daily echo call). Emergency calls are proven without dialling an emergency number: the modem's emergency number list and its readiness, never a real 112 call.

Opened
: 2026-11-17

Needs
: phone

Proof
: volte-call

Rank
: 50


<a id="verify-headphone-mic-earpiece"></a>
### Verify headphone, mic and earpiece status directly on hardware instead of relying on the secondhand pmaports note

Status
: open

Note
: The source only confirms mic/earpiece are broken as a group; headphone output specifically was never separately confirmed one way or the other.

About
: audio-mic

Opened
: 2026-11-04

Needs
: phone

Rank
: 60


<a id="camera-identify-slots"></a>
### Ask each camera slot what it is

Status
: open

Note
: The first step of the cameras: a test device tree that only powers a slot (supplies, clock, reset), booted once as the second entry; then the chip's identity register read over its control bus. Turns reported sensor models into facts.

About
: camera-rear

Opened
: 2026-11-11

Needs
: phone

Proof
: image-sensor

Rank
: 70


<a id="image-sensors"></a>
### Image sensors: described, then identified, then seen

Status
: open

Note
: Known (research/cameras.md): the pipeline and all three control buses are bound; no sensor is described, which alone is why the cameras are dark. The vendor's kernel gives the wiring of seven sensor slots - bus, lanes, supplies, pins, clock - and names no model. Next: power one slot at a time in a test device tree and ask the chip for its identity; describe fully what this kernel already has a driver for; a frame.

About
: camera-rear

Opened
: 2026-11-11

Needs
: phone

Proof
: image-sensor

Rank
: 71


<a id="floor-aop-qmp-no-ack"></a>
### Why the AOP does not ack QMP sends (qcom_aoss_qmp c300000)

Status
: open

Note
: Lower rank (research 2026-11-17-sh0-and-aop-research: node equals sm8150/sc7180, serves only the aoss knobs, hypothesis 5). Read only: dump msgram descriptor and mailbox words (magic, version, mcore/ucore states, offset/size) before and after a send; count the AOP irq 389; trace aoss_send/aoss_send_done; whether the AOP changes the length word. Then one change at most. Not known yet: downstream irq-reg-base.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-genpd-rows-and-regulators"></a>
### Read all power-domain idle_states rows and regulator_summary users across one way-back cycle 15 bt-on (read-only)

Status
: open

Note
: Settles why the cluster S2idle column is 0 (wrong row/domain or a path that did not count) and lists the rails that stay on in suspend. Write the output into the cycle log. Watchdog armed.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-irq-quiet"></a>
### Silence what wakes the CPUs in suspend, one source per cycle

Status
: open

Note
: Only if floor-entry-trace shows interrupts through the cycle (Odin 2 was held by an SD-controller IRQ storm of ~30/s, armada#274). Take the top source from the delta, quiet it by a runtime step (driver unbind with the watchdog armed, or irq mask), one per cycle, judged by way-back.sh cycle 15 bt-on: the interrupt count falls and soc-sleeps is read again. Proven by: suspend-irq-quiet (below 50 interrupts in the suspended 15 s) passing, then soc-sleeps read.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: suspend-irq-quiet


<a id="floor-sh0-qup-tags"></a>
### If SH0 stays: the other TAG_ALWAYS QUP and crypto consumers, one per cycle

Status
: open

Note
: One-shot dtb per change: the serial toward SLAVE_LLCC (sm7150.dtsi ~1259), then the crypto engine (~460), then the rest of the QUP ALWAYS paths; each judged by the sleep-set flush and soc-sleeps. Skip when floor-sh0-owner removes SH0.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="floor-standby-current-cycle"></a>
### Standby current: battery-only suspended cycle of 10 minutes, charge_counter delta over time

Status
: open

Note
: Needs the cable out for the window (the witness's hands) or the fuel gauge's discharge read while charging is held off; the RTC wakes the phone and the cycle log is read after. Pass: under 15 mA average; the number is recorded beside Droidian miatoll 9 mA. Same measure as sleep-standby-current.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: standby-current


<a id="floor-usb-runtime-pm"></a>
### Allow USB runtime PM (power/control auto on the HS PHY and the dwc3 controller) for one cycle and read counters and current

Status
: open

Note
: pmaports#4846: lowers draw slightly and keeps USB from holding CX. Needs the lab link to survive: keep the watchdog armed, one change per cycle.

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: soc-sleeps


<a id="bt-suspend-test-land"></a>
### tests/health/base/bt-suspend.sh in the suite, pushed to the phone with the runner

Status
: done

Note
: Landed with the research; the keeper puts it on the phone with lpoco lab suite put now.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: bt-hci0-up


<a id="surya-adsp-audio-after-suspend-loop"></a>
### adsp crashed 4x and sound-card, mic, call-audio-path fail after the suspend loop

Status
: open

Note
: 2026-11-18 20:29: the same no-sound-card state cured by an ADSP restart through remoteproc0, no reboot (log 2026-11-18-2035-adsp-audio-restart)

About
: audio-speaker

Opened
: 2026-11-18

Needs
: phone

Proof
: sound-card


<a id="first-real-boot"></a>
### Boot the current sm7150-mainline kernel on the phone via lab-agent and record dmesg + audio card list

Status
: open

Note
: The first real job: proves the whole lab-agent loop end to end on real hardware, and gives a verified baseline instead of secondhand notes.

Opened
: 2026-11-04

Needs
: phone


<a id="phosh-usb"></a>
### Under Phosh the PC loses the phone over USB

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). No shell is planned. Before: After switching to Phosh (2026-11-09) the PC showed no USB device for the phone, so no SSH over USB; the user saw the same before, in an earlier Phosh try. Unclear yet: Phosh changing the USB gadget, or the cable (EarPods were being plugged in that evening). To check: lsusb on the PC and the gadget state on the phone (via wifi or the console) while in Phosh.

Opened
: 2026-11-09

Needs
: phone


<a id="try-shells"></a>
### Try every mobile shell with working sound

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). No shell is planned. Before: Switched in place with surya-lab ui/switch.sh (postmarketOS UI packages, tinydm for all; no reflash, the sound fixes stay). Phosh: runs, stereo verified by ear 2026-11-09. Next: Plasma Mobile, GNOME Mobile; Sxmo was the starting shell. Settled 2026-11-11: parked until the shells are cut and sound is complete.

Opened
: 2026-11-09

Needs
: phone


<a id="shell-free-base"></a>
### A shell-free base for hardware tests

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). What it asked for is now the whole system: surya-bare-root-first-boot. Before: Proposed by the author after a day of faults that a shell's policy turned into loops: test the base - sound, modem, suspend, storage - on a console-only system, with no desktop or shell deciding when things happen, as the reference; then test each shell as a layer on top, so a failure points at one or the other. The lab's checks already run without a display; the image and the conveyor are to follow. 

2026-11-17: the phone's health suite is layered - base checks first (hardware and system, no shell in the way), then the shell's - and each report line says its layer; on surya the base passes whole (29 of 29 outside the known gaps) under Sxmo. The console-only image is still to come.

Opened
: 2026-11-10

Needs
: phone


<a id="surya-hand-check"></a>
### Checked by hand

Status
: open

Note
: Buttons verified by a person; vibration still to check (the first half-manual test). Settled 2026-11-11: checked by hand once; next: checked by the conveyor as scenes (agent access).

Opened
: 2026-11-10

Needs
: phone


<a id="adsp-handover-loop"></a>
### The audio processor signalling handover every second

Status
: open

Note
: Measured in the test kernel: 'Handover signaled, but it already happened' once a second from 11 s after boot (54 by 65 s), with or without audio. Also seen in a stock boot's crash memory. Likely an interrupt wired to the wrong signal of the audio processor; compare its interrupt mapping with the Android kernel.

Opened
: 2026-11-11

Needs
: phone


<a id="surya-fastboot-serial"></a>
### surya's fastboot serial in its manifest, read from fastboot

Status
: done

Note
: Done 2026-12-23: fcbd04b4, in device.toml (research surya-fastboot-serial-read). writes stays off: no decision allows writing over fastboot yet.

Opened
: 2026-11-17

Needs
: phone


<a id="surya-pmic-wdt-proof"></a>
### Prove the PMIC watchdog way back on surya: it bites unpetted, and its bark wakes a suspend with nothing else to wake it

Status
: open

Note
: Script https://github.com/linux-phone-oco/docs/blob/main/research/upstream-forks/2026-11-18/tests/pmic-wdt-way-back.sh (devlab phone put): check; first read PON_HLOS 0x854-0x858 and 0x810 through regmap debugfs (writable by HLOS? the bark bit?); bite 20 (dry run, nothing suspended), after the boot check says CARDRESET; then wake, with way-back.sh's APSS fuse armed as the second way back. Settles: HLOS writes the PMIC watchdog, the gen2 bark interrupt index (6 assumed), POFF_REASON1 bit 2, the bark waking through PDC. Proves docs upstream item pmic-wdt-wake-in-suspend; until it passes, keep_armed_in_suspend stays the lab's s2idle-only guard (it does not cover a real suspend: try 4).

2026-11-18: script: docs research/upstream-forks/2026-11-18/tests/pmic-wdt-way-back.sh. Attended if it can drop the only link (the try-4 class: name the dry run that proved the way back on that path first). Result (pass/fail with the run id) goes to the upstreams coordinator via the surya coordinator.

2026-11-18 CAUTION (from the upstreams lane, via the coordinator): on walleye the same PMIC watchdog series BIT, but the bite ended in a POWER-OFF, not a restart, and needed the author's hands (walleye decision 2026-11-18-walleye-pmic-bite-read-then-warm). Suspected: the S2_CTL hard-reset write does not take because the S2 enable is not cleared first. On surya: building, installing and booting the kernel as a one-shot try, and probing the driver read-only (registers? timeout? reset type) is FINE. Do NOT arm the PMIC watchdog to bite until the reset type is proven to RESTART; and then only with the author present and told what to expect (a power-off needing a power press is possible). Read the walleye decision first.

2026-11-18 from the upstreams coordinator (walleye decision 2026-11-18-walleye-no-pmic-bite-until-reset-type; walleye could not read the PON registers and parked): FIRST, read-only, as soon as the kernel with the series is booted once: READ PON S2_CTL (pm6150 PON base + 0x56) and S2_CTL2 (+0x57) - the driver writes 0x07 (hard reset) at probe. 0x07 = surya's bite should restart; 0x04 (shutdown) or anything else = it powers off. How: through the PMIC's regmap (debugfs regmap for the spmi pmic, or the pm6150 PON node's registers: find the base from the device tree / dmesg; no bite, no write). Send the raw values and how you read them to the surya coordinator at once (they go to the upstreams coordinator even if the bite is deferred): that fact decides 'a write that does not take' vs 'a different encoding'. The BITE itself: only with the author present to press power if needed.

LANE RULE (upstreams coordinator, 2026-11-18, after the bite loop): AFTER ANY PMIC BITE the next boot MUST be a kernel carrying pm8916_wdt (it finds S2 running, sets HW_RUNNING, and the core pets it) - never calls+ or another kernel; no driver can clear S2 after a bite itself (PMIC behaviour); otherwise a full power-off (eOS recovery, 30 s USB out) is the only way out. Every bite step boots back into the pmicwdt kernel. Series patch 6/6 (grenudi/linux topic/pmic-wdt-wake-in-suspend 8b2283da3) adds watchdog_stop_on_reboot/stop_on_unregister: an orderly reboot/shutdown/unbind clears S2. The next proof the series needs: pmic-wdt-wakes-in-suspend, ATTENDED, with the APSS fuse picked by identity (way-back-pick-watchdog-by-identity first).

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: pmic-wdt-bites,pmic-wdt-wakes-in-suspend

Rank
: 2

Witness
: person

Go until
: 2026-11-19T20:03:41+01:00


<a id="surya-attended-one-command"></a>
### Write the surya attended session as one program run with one command (steps: pmicwdt boot and probe, bite, wake-in-suspend, step checks, standby current), tested before the author attends

Status
: done

Note
: 2026-11-19: built and landed by the surya builder (surya-lab #394): lab/attended on lpoco-attended-v0.29.0, main.rs a 14-step checklist, fmt/clippy/test green, --dry-run walks all steps. Not yet proven on the phone: see surya-attended-real-dry-pieces. The move to procedures/ is surya-procedures-one-shape.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 1


<a id="surya-attended-entry-name"></a>
### attended program: name the pmicwdt kernel entry calls4 (no '+'), keep the release string separate

Status
: done

Note
: PMICWDT_KERNEL = calls4 (entry name, no '+'); probe_holds now requires the release to contain calls4; fmt, clippy, 5+1 tests pass (name test seen failing first). Next: keeper installs the entry (surya-attended-install-calls4).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-attended-install-calls4"></a>
### Install the calls4 kernel entry (pm8916_wdt, patch 6/6) as a boot entry named calls4, not tried

Status
: done

Note
: 2026-11-19 keeper (PR 404): installed as pmos-calls4+1-0.conf, 7.1.0-sm7150-calls4+, 838 modules, pm8916_wdt; not tried, not kept; running/kept stays calls+.

Blocked by
: surya-attended-entry-name

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-attended-split-unattended"></a>
### attended program: run everything that is not risky unattended (--until FIRST_PROMPT and a calls+ part), only the bite, wake-in-suspend and the unplug wait for the author

Status
: done

Note
: lab-tools PR 259 (released as lpoco-attended-v0.29.5): --until FIRST_PROMPT and --part NAME. surya-attended: --until FIRST_PROMPT runs the boot of calls4, read_probe and way_back_in_place for real and stops before the first prompt; --part calls-plus runs put_way_back, pon reason now, step_checks, standby script reachable as root, finish_healthy. Only the bite, wait_for_restart, wake_in_suspend and the unplug stay behind the author. Proof: lab/attended/tests/dry_run.rs, a dry run per mode. Not run on the phone: the keeper's first real --until and --part calls-plus runs are the next step. finish_healthy still needs a calls4/pm8916 kernel (read_probe).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-attended-calls4-boot-unattended"></a>
### Is booting calls4 risky by itself? Check what arms the PMIC watchdog; if nothing, run the boot, read-probe and return to calls+ unattended

Status
: done

Note
: proven by unattended try 2026-11-19: calls4 booted in 64 s, read-probe ok (watchdog1 = pm8916_wdt, S2 clear), returned to calls+, suite 20261119-135028 healthy

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-attended-fix-faults"></a>
### attended program: two faults found by the real run - sysfs driver name pm8916-wdt (hyphen), and pon-reason.sh missing on the phone

Status
: done

Note
: Landed in surya-lab PR 414: probe reads drivers/pm8916-wdt (one constant); put_way_back also puts tests/health/base/pon-reason.sh at /var/tmp/pon-reason.sh and both pon checks run it from there; --part calls-plus ends with finish_on_kept_kernel (no pm8916 probe). fmt, clippy, 11 tests, both dry-runs pass; programmer review clean. Not run on the phone: the keeper reruns surya-attended-real-dry-pieces.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-attended-fix-faults-2"></a>
### attended program: three more faults from the second real run - timeout read from sysfs (absent), steps need tests/automatic/checks.sh (cwd), cwd for relative paths

Status
: done

Note
: surya-builder 2026-11-19: (1) probe no longer asks for the watchdog timeout (no sysfs for it on calls4); (2) step_checks and finish use lpoco lab suite run (the phone's own tests/health), not lab health which wants tests/automatic/checks.sh; (3) lpoco runs in the base root (program runs from anywhere) and a new step installs calls4 with its one try, checking sha256 5d924cc6/2dfa0606/245512bf first. Proof: lab/attended tests (13 pass), fmt, clippy -D warnings. Not run on the phone: the keeper's next --until FIRST_PROMPT is the real test.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 0


<a id="surya-initramfs-stuck-read-only"></a>
### Read-only look at surya stuck in the initramfs after the calls4 try: gadget interfaces, any port answering, host dmesg - change nothing

Status
: done

Note
: proven by read-only look 2026-11-19: not stuck, calls4+ up, ping/22 answer (research 2026-11-19-initramfs-stuck-read-only-look)

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 0


<a id="surya-read-failed-calls4-boot"></a>
### Read the calls4 boot that looked stuck: journal, pstore, boot counter, way-back check, health suite - then decide the retry

Status
: done

Note
: proven by research 2026-11-19-calls4-failed-boot-read: nothing left to read; calls4 clean, back on calls+ healthy

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 0


<a id="surya-attended-real-dry-pieces"></a>
### Run surya-attended's unattended modes for real on surya (no author): --until FIRST_PROMPT, then --part calls-plus; report timings and what passed

Status
: open

Note
: 2026-11-19 run 3 (unattended, after PR 417): --until FIRST_PROMPT stopped at step 4: kernel try calls4 got no boot in 10 min, phone unreachable, needs power cycle. Run 2 booted calls4 fine, so read pstore/journal after the cycle before retrying.

Waits
: the author's session: the first calls4 boot hung once with no trace (surya-unreachable-after-calls4-try); no unattended boot or reboot of surya until it is understood or he is at hand

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: surya-attended-dry-run

Rank
: 1


<a id="surya-calls4-hang-trace"></a>
### A trace that survives a hang for the next calls4 try: the first warm boot reached the initramfs gadget (18d1:d001 'post...') and stayed, with a black screen, leaving no journal, pstore or ESP log

Status
: done

Note
: Answered by research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus and decision 2026-11-19-hang-trace-host-first: the hang was the reboot out of calls+, calls4 never ran. Split into surya-host-usb-timeline, surya-pon-reason-every-boot, surya-reboot-watchdog-bound, surya-try-heartbeat-to-esp.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: research

Rank
: 1


<a id="surya-pon-reason-every-boot"></a>
### Every boot's health report carries the PMIC's last reset reason (power-on and power-off reason), so a power cycle, a bite and a PS_HOLD reset tell apart

Status
: done

Note
: proven by the phone: run 20261119-152121 pon-reason-read pass, PON_REASON1=0x03 (HARD_RESET SMPL), POFF 0x00; healthy 89 pass, 0 fail

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: pon-reason-recorded

Rank
: 2


<a id="surya-reboot-watchdog-bound"></a>
### Bound the reboot: RebootWatchdogSec=20s on the kept kernel, then 20 reboots, each back within 90 s or a recorded watchdog reset

Status
: open

Note
: Keeper. Default RebootWatchdogSec is 10 min and the freeze outlasted 15 min, so either the APSS watchdog was not armed in systemd-shutdown or a bite cannot reset this freeze (research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus). Step 1 (read only): which /dev/watchdog* systemd-shutdown would take (qcom_wdt 17c10000.watchdog vs pm8916_wdt) and its max timeout. Step 2: a system.conf.d drop-in with RebootWatchdogSec=20s as a flash overlay in device.toml, then 20 reboots with the host timeline (surya-host-usb-timeline). If a freeze still ends only by power cycle, the answer is the PMIC watchdog (surya-kernel-pmic-wdt, pmicwdt kernel), not this. Test to write: reboot-returns-by-itself (suite check: boot id changed within 90 s of a reboot request). Unattended.

Waits
: an attended window: the reboot out of calls+ froze once (author power cycle needed); 20 unattended reboots can freeze it again; no unattended reboot until the author is at hand with the power hold (PR 427)

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: reboot-returns-by-itself

Rank
: 3

Witness
: person


<a id="surya-unreachable-after-calls4-try"></a>
### surya's first calls4 one-shot try (run 3) hung with a black screen and no trace; a cold start after the author's restart booted the same image fine

Status
: open

Note
: Cause narrowed 2026-11-19: not calls4 - the freeze came after calls+'s clean stop at 14:32:00 with USB still up (research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus). Follow surya-reboot-watchdog-bound.

2026-11-19 keeper (surya-pon-reason-every-boot, PR 439): the PON reason read on the current boot is PON_REASON1=0x03 (HARD_RESET + SMPL), POFF 0x00 - matching the author's power cycle that ended the frozen reboot out of calls+ (a hard reset, not a watchdog bite). pon-reason-read passes.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 1

Witness
: person


<a id="surya-procedures-one-shape"></a>
### Move lab/attended (#394) to procedures/attended-session.rs plus procedures/steps, per docs decision 2026-11-19-procedures-one-shape

Status
: done

Note
: 2026-11-19 builder (surya-lab #444): the attended session reads way_back/standby/pon_reason and the three sha256-pinned calls4 files from [procedures.surya-attended-session] in device.toml; pin lpoco-attended v0.32.0; dry run passes (19 steps, calls-plus 6), tests and clippy green; not run on the phone. Left: [[host.gadget]] usb_id (no step names a gadget yet).

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: surya-attended-dry-run

Rank
: 3


<a id="surya-try-heartbeat-to-esp"></a>
### A test kernel's own hook writes breadcrumbs to the ESP from the first second: initramfs start, then a heartbeat of uptime and the last kernel lines every 10 s

Status
: open

Note
: lab-tools devlab/src/kernel.rs TIMEOUT_HOOK. Today it sleeps 300 s first, so a hang before that leaves nothing. For a hang INSIDE a try kernel or its initramfs (not the calls4 case, which was never reached): mount the ESP by pmos_boot_uuid as soon as the block device shows, append 'initramfs start, uptime' to test-boot.stage, then every 10 s append uptime and dmesg | tail -3, sync, until PID 1 is systemd. FAT survives a power cycle with no reset needed, ramoops does not always. Only the try's second initramfs carries it, so stock and kept kernels never run it. Never pmos.debug-shell unattended; serial/earlycon wait on a cable (no hardware owned). Failing test: the hook text writes the stage line before any sleep; one keeper try of a kernel whose initramfs is held leaves the heartbeat on the ESP, read by lpoco lab kernel log.

Waits
: lab-tools builder (orchestration queues it in docs, project lab-tools): the hook is in lab-tools kernel.rs, where only the lab-tools builder lands

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: test-boot-heartbeat

Rank
: 4


<a id="waits-on-landed-kernel-try-cmdline"></a>
### Two items still wait on lab-tools' kernel try --cmdline, which has landed

Status
: open

Note
: sign seen by patrol 2026-11-19 17:10 UTC: devlab-kernel-try-cmdline and surya-test-layer-entry name 'lab-tools: an entry-only install or kernel try --cmdline' in waits. It landed (lab-tools #272, in release v0.32.1; the host's lpoco is 0.32.1 per lpoco host check; docs #665 records kernel-try-cmdline done). Owner: the surya coordinator - re-read both items against the installed lpoco (does kernel try --cmdline still refuse the running release? surya-lab#373 has the old refusal text), then clear or update the waits.

About
: deep-sleep

Opened
: 2026-11-19


<a id="surya-kernel-pmic-wdt"></a>
### surya's kernel with the PMIC watchdog series (linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend) and &pm6150_wdt enabled, wakeup-source

Status
: in-progress

Note
: 2026-11-19 18:42 attended run (author at surya, paused the lane before the bite look): calls4 booted by itself on the one-shot try (no freeze, run attended-3); the fuse was armed and the phone reset itself and came back on the KEPT kernel calls+ (not calls4), PON_REASON1=0x03 HARD_RESET+SMPL, POFF 0x00, pstore empty: the phone's own read does NOT yet say a pmic-wdt bite (proof pmic-wdt-bites not met; the look-for was not given). Phone left on calls+, healthy (lpoco-health 20261119-174249: 0 fail), way-back.sh check passes. Earlier try (attended-1): calls4 froze after the first boot, power hold recovered it, PON 0x03. Gaps for a builder: procedure has no --from point and no skip when the test kernel already runs; --until then a run from the top doubles the reboots (install refuses on the running calls4, a reboot to stock is needed first). Lane paused by the author; resume = rerun attended-session.

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: pmic-wdt-bites

Rank
: 0

Witness
: person

Go until
: 2026-11-19T20:03:40+01:00


<a id="surya-bite-pon-and-calls4-choice"></a>
### Would a pm8916-wdt bite on this PMIC read as PON 0x03 or something else, and why did calls4 not boot after the reset (one-try counter consumed?)

Status
: done

Note
: answered in research bite-pon-and-calls4-choice; builder item attended-keep-calls4-for-bite; phone item bite-pon-baseline-compare

About
: deep-sleep

Opened
: 2026-11-19

Needs
: research

Rank
: 0


<a id="surya-attended-pin-0-34-1"></a>
### Pin attended-session to lpoco-attended 0.34.1 (answer files, --from, skip-when-in-state) so the next attended run does not repeat today's reboots

Status
: done

Note
: Pinned lpoco-attended v0.34.1; skip-when-in-state in put_way_back and install (by kernel name, release matched as 7.1.0-sm7150-calls4+); --from and answer files via the pin. Bite skip left out on review (bite_seen too loose): comes with attended-keep-calls4-for-bite. Dry runs green; no phone run.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Rank
: 1


<a id="attended-keep-calls4-for-bite"></a>
### Attended session: keep calls4 (kernel keep) for the bite, and arm the PMIC watchdog, not only the APSS fuse

Status
: done

Note
: Dry-run: keep calls4 after the prompt, unkeep before the final health step; bite arms way-back.sh fuse-pmic 15 (new verb, PM8916 node by identity, exempt from the APSS refusal) then fuse 20; bite_seen reads only the named POFF_REASON1 PMIC_WD. fmt/clippy/12 tests green. Not run on the phone: fuse-pmic untried; the first attended run proves it.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: attended-session dry-run shows a kept calls4 before the bite and a PMIC-armed step; pon-reason check reads a named bite


<a id="bite-pon-baseline-compare"></a>
### Read PON/POFF after an APSS fuse bite vs plain reboot vs sysrq crash, on calls+

Status
: open

Note
: Settles what an APSS bite leaves on PM6150 (unknown by reading). Only when the author resumes the surya lane; the phone is paused.

Blocked by
: attended-keep-calls4-for-bite

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: tests/health/base/pon-reason.sh output for each of the three resets recorded

Witness
: person


<a id="surya-test-layer-entry"></a>
### A second boot entry of the same Nura v26.06 image at multi-user.target (the hardware-test layer), through lpoco's test-kernel route with its fallback

Status
: dropped

Note
: Dropped 2026-12-22 on the author's word (docs turn 2026-12-22-234219: a clean replacement, 'ditch the rest like sxmo, pmos and so on'; decision 2026-12-22-surya-debian-first-a-clean-replacement). There is no second entry of the Nura image any more. Before: 2026-11-19 keeper: lpoco lab kernel install refuses a second entry of the running kernel's release (modules would replace); needs lab-tools change (entry-only install with --cmdline) or a differently-versioned build; coordinator decides

2026-11-19: the wait is gone - 'kernel try --cmdline' landed in lab-tools #272 (lpoco family 0.32.1, on the host). The lane is paused by the author; next in the phone queue after the attended run.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Rank
: 4


<a id="surya-device-toml-ci"></a>
### CI job that checks device.toml with the newest lpoco-lab release, copied from device-template #36

Status
: done

Note
: device-toml job copied from device-template #36 (bin/check-device-toml.sh, tests/ci/check-device-toml.sh, check.yml job); proof: its 6-case test passes, the real check passes on main's device.toml with lpoco-lab 0.37.0 and fails on a [kernelz] device.toml; the CI job is the landing check

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build

Proof
: device-toml job passes in CI, and fails on a device.toml the release cannot read

Rank
: 1


<a id="surya-land-regen"></a>
### Makefile target land-regen so land rebases by itself when main moved (lab-machine PR 79)

Status
: done

Note
: Makefile target land-regen added (canon render); make land-regen ran clean on main 2026-11-20. Live at the next host prepare.

About
: deep-sleep

Opened
: 2026-11-20

Needs
: build

Proof
: make land-regen runs canon and render clean

Rank
: 1


<a id="waits-on-landed-usb-timeline"></a>
### surya-host-usb-timeline still waits on lab-tools, whose kernel try USB timeline has landed

Status
: done

Note
: 2026-11-20: cleared the wait on surya-host-usb-timeline (lab-tools #291 landed it); its proof is the next kernel try.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: build


<a id="surya-host-usb-timeline"></a>
### lpoco lab kernel try (and any reboot it waits on) prints the host's USB timeline for the phone's port: frozen vs re-enumerating vs absent

Status
: open

Note
: lab-tools. The lab machine's own journalctl -k --utc already says what the phone did on USB (measured 2026-11-19: device 38 stayed connected 14:25:54-14:47:45, so the phone froze after calls+ stopped clean; a normal boot shows d001 twice 12 s apart). When no new boot answers in the wait, print the events since the reboot for the phone's port (found by the device.toml address/serial, not a bus number): 'frozen: device N connected since T, no re-enumeration', 'absent', or the sequence of IDs. Read-only, no phone change. The failing test feeds the 14:25-14:48 excerpt (research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus) and expects 'frozen'. Pass the time range as arguments, never spliced into a shell string.

2026-11-19 surya coordinator: this is lab-tools work; the surya builder skips it. Orchestration: please put it on the lab-tools build queue (the host USB timeline per boot: enumeration/disconnect times from the host log, so a hang shows as 'gadget stayed connected after a clean stop').

2026-11-20 coordinator: LANDED in lab-tools #291 (v0.35.1), pinned at v0.37.3 on the host; the wait is cleared. What is left is the proof: the next 'lpoco lab kernel try' (the attended run's calls4 boot) must print the host USB timeline for the phone's port; record it then.

About
: deep-sleep

Opened
: 2026-11-19

Needs
: phone

Proof
: kernel-try-reports-usb-timeline

Rank
: 1


<a id="surya-kernel-split-into-topics"></a>
### The running kernel 29d92793b split into topic branches on its own base, proven by rhizoid assemble --reproduces 29d92793b

Status
: done

Note
: Done 2026-12-23: four topics give 29d92793b's tree (research surya-kernel-topics-equal) and build (surya-kernel-topics-built). device.toml keeps the commit as its pin: the tag is published only with an image that names it, which is surya-bare-root-packed's. Not booted.

About
: deep-sleep

Opened
: 2026-11-23

Needs
: build

Rank
: 6


<a id="kernel-clone-moved-note-for-coordinator"></a>
### The shared kernel clone moved to ~/Projects/linux-phone-oco/linux: a note for surya's coordinator on resume

Status
: done

Note
: 2026-11-23, by the walleye-builder, on the author's word that the lanes go onto the new structure and the Top Coordinator's ok (surya was paused): the kernel clone ~/Projects/surya-audio/linux is now ~/Projects/linux-phone-oco/linux (same repository, mv, git worktree repair; origin linux-phone-oco/linux and pulpoff kept). Nothing of surya's was lost: every local branch is on a pushed ref of origin (read back with ls-remote): dt/sm7150-lpass-soundwire-nodes, dt/surya-wcd-capture-swr-dai, dt/surya-wcd-rx-channel-map, dt/surya-wcd9375-reset-no-sleep, feat/surya-wcd937x-mic-headphone, fix/sm7150-lpass-lpi-swr-data-mux, fix/tas2562-i2s-slot-length, fix/tas2562-volume (checked out in the clone), keeper5/lpass-macro-idle-votes, test/surya-calls, test/surya-mic. Surya's two worktrees stay in place and work: ~/Projects/surya-audio/wt-dt-rxmap (dt/surya-wcd-rx-channel-map, 1 uncommitted file) and ~/Projects/surya-audio/wt-keeper5-lpass (keeper5/lpass-macro-idle-votes, 3 uncommitted files). Changed here: README.md names the new clone path (dt/build-dtbs.sh line). What you do on resume: use ~/Projects/linux-phone-oco/linux wherever a path said surya-audio/linux; the obj-*, scratch-* and image trees stay in surya-audio.

About
: surya-audio-cleanup

Opened
: 2026-11-23


<a id="surya-stock-image-second-copy"></a>
### A second, checked copy of the way back (the kept image and both U-Boot images), and the reflash written down

Status
: in-progress

Note
: Copied and checked on the lab machine (research surya-way-back-copied), the reflash written (procedures/way-back-to-the-kept-image.md). Left: the same files on another disk, compared by the SHA256SUMS beside them. The lab machine has one disk, so this copy does not outlive it. It holds back the first boot and the wipe, not the read-off (surya-read-off-before-the-wipe writes nothing on the phone); after the read-off, its folder goes on the same disk too: the phone's calibration partitions have no other copy. That folder is private: the disk stays with the author.

Waits
: a disk or USB stick of the author's, 8 GB free, plugged into the lab machine

Opened
: 2026-12-22

Needs
: build


<a id="surya-device-toml-as-walleye"></a>
### device.toml cleaned: the old system's files, overlay and masks out; the kept images named with their hashes

Status
: done

Note
: Done 2026-12-23. Out of device.toml: the four sxmo user_config files, the Sxmo profile, the tas2562 module overlay, the Alpine edge list, both masks, firefox. In: arch, [images] with the kept image and both U-Boot images by sha256 (build/images links to ~/.local/share/devlab/xiaomi-surya/way-back). Read by lpoco-lab 0.61.6. Left on purpose: the overlays and enables of our own files, until surya-debian-packages-and-files gives each its package; [boot], [install], [[composition]] are surya-osfact-parts'. The way back to the old system uses the image as downloaded, so it needs nothing that left.

Opened
: 2026-12-22

Needs
: build


<a id="surya-osfact-parts"></a>
### Surya declared in osfact's new shape: its parts for Debian, its boot image, its first composition

Status
: open

Note
: The declaring half of step 7 of docs' research surya-on-debian. First core, lab/usb-access, lab/health: enough for the first boot; then firmware, sound, modem, calls, sensors, one part each, as rootfs/README.md and debian/README.md say. START FROM docs research/osfact-debian-root-starts-in-a-virtual-machine/2026-12-23/parts: trial parts that carry our files as they were and compose; a root of them started. AGREED WITH OSFACT'S BUILDER: [[network]] usb0 172.16.44.1/24; dnsmasq in the part, range 172.16.44.2,172.16.44.2,255.255.255.0, and dhcp-leasefile=/run/dnsmasq.leases (the shared lab/usb-access carries walleye's range: it takes the device's value, or surya's says its own). services_off = ["qbootctl", "NetworkManager-wait-online"]; NOT the package qrtr-tools (research surya-modem-units-read). The boot-image hook is our empty file, 0644. Four packages from forky by name: tqftpserv, rmtfs, iio-sensor-proxy, libssc2; wireless-regdb joins. WHEN osfact-networkmanager-leaves-the-set-interface is released, rootfs/modem's 50-surya-usb0.conf goes.

2026-12-23, DECLARED AND A TRIAL ROOT PACKED (procedures/pack-root.rs, osfact 0.54.0): parts core, way-back, lab/usb-access in the composition; parts/lab/health.toml written and held equal, out of the composition. The trial is NOT for the phone: it has no health check. LEFT, when docs lpoco-health-release-carries-arm64-debs and osfact-takes-a-package-the-lab-keeps-to-itself are there: take that osfact release on purpose (device.toml [procedures.surya-pack-root]), name the .deb by [package_files] with may_be_passed_on = true, add the runner to lab/health (needs health/suite, lab-tools' parts/ as --commons), health into the composition, pack twice, start in the virtual machine again, and only then a root for the phone. After that the parts sound, modem, calls, sensors.

The trial root started in a virtual machine 2026-12-23 (research surya-first-root-starts). parts/core.toml names udev because osfact's distributions/debian 0.54.0 has none: take it out when osfact's Debian carries it.

Waits
: osfact's landings: 6 (services_off), the USB piece ([[network]]), the host keys, and osfact-takes-a-package-the-lab-keeps-to-itself for the parts with our own packages

Blocked by
: surya-device-toml-as-walleye,surya-debian-packages-and-files

Opened
: 2026-12-22

Needs
: build


<a id="surya-bare-root-packed"></a>
### Boot image and bare Debian root packed twice, equal, the root started in a virtual machine

Status
: open

Note
: Step 7 of docs' research surya-on-debian (2026-12-22). core, usb access and health only, no shell. What the root must show when it first starts in the virtual machine is debian/first-start.md: read it before the start and mark each line. Needs lab-tools' osfact-debian-root-starts-in-a-virtual-machine (docs' backlog); no new boot format is needed. The kernel to pack: surya-kernel-topics-built; the image that names it publishes its tag. Look whether the small image's ramdisk needs the USB gadget modules (CONFIG_USB_CONFIGFS). The virtual machine does not show the phone's kernel or firmware. Making the images uses nothing of the writing side.

2026-12-23, HALF DONE: the root side, as a TRIAL not for the phone (core, way-back, lab/usb-access; no health check): `rust-script --force procedures/pack-root.rs` packs it twice equal and keeps it in ~/.local/share/devlab/xiaomi-surya/root/VERSION/; started in a virtual machine, research surya-first-root-starts. Left: the root for the phone (health in it: item surya-osfact-parts), the boot image (after surya's small image has started on the phone), and entering the root as something to start.

Waits
: osfact's new shape (docs' item our-tools-refactor-to-the-canon)

Blocked by
: surya-osfact-parts,surya-kernel-split-into-topics

Opened
: 2026-12-22

Needs
: build

Proof
: osfact verify on the packed image


<a id="surya-bare-root-first-boot"></a>
### First attended boot of surya's bare Debian root, from memory: first the small image alone, then the root

Status
: open

Note
: Step 9 of docs' research surya-on-debian. The plan is procedures/first-start-from-memory.md: read it before building the small image. The small image alone first: it shows whether surya starts from memory, and comes back by itself as walleye's do. Then the Debian root is pushed and entered, and the suite reports. If the bootloader refuses, only boot is written, on the author's go, never the wipe first. To build: walleye-petter under a shared name (its owner is walleye's lane; not asked yet), qcom-wdt and the USB gadget modules in the ramdisk. The person stays for the first start; the key is the last resort.

Waits
: osfact's new shape (docs' item our-tools-refactor-to-the-canon), and the author at hand with surya on USB

Blocked by
: surya-bare-root-packed,surya-stock-image-second-copy,surya-read-off-before-the-wipe

Opened
: 2026-12-22

Needs
: phone

Proof
: linux-runs

Witness
: person


<a id="surya-bare-root-to-baseline"></a>
### Parts added to the bare root one at a time until it passes what run 20261119-174310 passed

Status
: open

Note
: Step 10 of docs' research surya-on-debian (2026-12-22). Still from memory, so a bad try costs a restart, not a reflash. One unproven part per image (docs decision 2026-12-01-bringup-on-the-composed-base): firmware with Wi-Fi and Bluetooth, sound, sensors, modem without a SIM. Each proven part goes into [[composition]] with its run. The kernel is the one run 20261119-174310 had, so what fails is the new system: say which service was missing. The speaker, earpiece, microphone and echo checks need lab-tools' health-sound-checks-without-a-graphical-session, or they are skipped.

Waits
: osfact's new shape (docs' item our-tools-refactor-to-the-canon), and the author at hand with surya on USB

Blocked by
: surya-bare-root-first-boot

Opened
: 2026-12-22

Needs
: phone


<a id="surya-sim-back-measured"></a>
### SIM back in: calls, SMS and data measured on the bare root

Status
: open

Note
: Step 13 of docs' research surya-on-debian (2026-12-22), on the installed system. Last passes 2026-11-17 (runs 20261117-094741 and 20261117-124832). The SIM has been out since. SMS and calls cost money: once a day at most.

Waits
: surya's lane is resumed by the author (paused, 2026-12-22)

Blocked by
: surya-bare-root-default

Opened
: 2026-12-22

Needs
: phone

Proof
: call-echo, sms-loopback, mobile-data

Witness
: person


<a id="surya-bare-root-default"></a>
### The wipe: Debian written to surya as its only system, the old one gone

Status
: open

Note
: Step 12 of docs' research surya-on-debian (2026-12-22). The author turned down a system beside the old one (docs turn 2026-12-22-234219). userdata holds the Debian root, boot the Android boot image. Before it: every line of surya-read-off-before-the-wipe done and the copy of the way back checked. His go, with the image's sha256. After it: ui/, provision/ and the old system's lines in README and AGENTS leave this repository; off-state-charging is measured again on the new boot chain.

Waits
: a tool that writes a finished image to a named place on a device (docs' osfact-writes-a-phone-without-slots; its home is the redesign's to say), and the author's go

Blocked by
: surya-bare-root-to-baseline,surya-read-off-before-the-wipe

Opened
: 2026-12-22

Needs
: phone

Witness
: person


<a id="surya-kernel-supported-line"></a>
### Surya's kernel on a supported line

Status
: open

Note
: Step 14 of docs' research surya-on-debian (2026-12-22). 7.1 has ended, and so has 7.2; neither 7.3 nor 7.4 has an sm7150 branch. The first boot and the baseline keep the same sources, because the comparison is with run 20261119-174310. Then: sm7150-mainline's newest branch if it is on a supported release, else 6.18, the long-term line (6.18.70 on 2026-12-20; sm7150-mainline has v6.18 and Mobian builds 6.18.51 for this chip), with our topics and the call driver brought back to it. The PMIC watchdog series (surya-kernel-pmic-wdt) is proven with it. Bringing the topics over to the new line needs neither osfact nor the phone and may go once the split is proven; the proof on the phone comes after surya-bare-root-default.

Waits
: its proof only: surya on Debian

Blocked by
: surya-kernel-split-into-topics

Opened
: 2026-12-22

Needs
: build


<a id="surya-gps-first-fix"></a>
### GPS: one attended try under open sky

Status
: open

Note
: Others report a fix with no kernel work: qmicli -d qrtr://0 -p --loc-set-engine-lock=none once a boot, then ModemManager (pulpoff/linux-surya; woodyst/surya-pmos keeps it in the modem's memory). Not measured here. Prefer the once-a-boot way: it changes nothing lasting. Whether it needs a SIM is not known yet. Can run on the present system, before the bare root.

Waits
: surya's lane is resumed by the author (paused, 2026-12-22)

Blocked by
: gps-measurable

Opened
: 2026-12-22

Needs
: phone

Witness
: person


<a id="surya-cameras-from-public-work"></a>
### The public camera work on surya read file by file: authors, licences, what to carry first

Status
: open

Note
: pulpoff/linux-surya reports all five sensors streaming (IMX682, S5K3T2, Hi-1337, Hi-259, OV02B1B), woodyst/surya-pmos the main and front ones; the CSIPHY clock is sm7150-mainline PR 71. Neither repository states a licence GitHub recognises: read each file's header and history before anything is carried. Ends in a list of topics, main and front camera first, and a health check that takes a frame. Replaces most of the guessing in camera-identify-slots: the models are named.

Waits
: surya's lane is resumed by the author (paused, 2026-12-22)

Opened
: 2026-12-22

Needs
: research


<a id="surya-shutdown-hang-pr66"></a>
### Does sm7150-mainline PR 66 end surya's frozen reboot?

Status
: open

Note
: PR 66 (aggre2_noc) fixes a hang at shutdown on this chip. That ours is the same hang is a guess. Try with surya-reboot-watchdog-bound's twenty reboots, with and without the patch.

Waits
: surya's lane is resumed by the author (paused, 2026-12-22)

Opened
: 2026-12-22

Needs
: phone


<a id="surya-read-off-before-the-wipe"></a>
### Everything only the phone holds is read off it; and one start from memory of the U-Boot image it already uses

Status
: done

Note
: Done 2026-12-23 with the author: 22 files, nothing unread, every partition equal by sha256 on the phone and here (checked again on the lab machine), boot begins with the kept U-Boot image, panel Huaxing. In ~/.local/share/devlab/xiaomi-surya/read-off/2026-12-23, private. The start of the kept image from memory did not happen and is dropped (decision 2026-12-23-surya-first-start-comes-back); a builder takes it out of the program. Its code, for whoever writes the small image's start: commit 227f2b8, procedures/steps/src/from_memory.rs. The folder still needs a copy on another disk: surya-stock-image-second-copy.

Waits
: the author at hand and surya on USB, running its old system, no other phone plugged in

Opened
: 2026-12-22

Needs
: phone

Witness
: person


<a id="surya-debian-packages-and-files"></a>
### What surya's parts will carry, as Debian packages and plain files

Status
: done

Note
: Done 2026-12-23 (research surya-debian-pieces-fit): debian/ builds the two packages, rootfs/ holds our files by part, debian/check.sh proves both in an arm64 trixie root. Not run on the phone. For surya-osfact-parts: rootfs/README.md says each part's units and packages, what must stay off (qbootctl, zz-qcom-bootimg), and wireless-regdb joins the packages.

Opened
: 2026-12-22

Needs
: build


<a id="surya-tables-from-idealkb"></a>
### idealkb lays its part of tables.toml again: tables.toml leaves own in idealkb.toml

Status
: done

Note
: Done 2026-12-23: research surya-tables-laid-by-idealkb says each step for walleye's lane. Left with idealkb's owner: hardware.about inside the marked part refuses a device's parts, and the schema lacks machine.

Opened
: 2026-12-23

Needs
: build

Rank
: 20


<a id="surya-small-image-packed"></a>
### Surya's small image: ramdisk, init and boot image, packed twice equal and started in an emulated machine

Status
: open

Note
: What it holds: procedures/small-image.md; how it comes back: procedures/first-start-from-memory.md. DONE without the phone: ramdisk and boot image packed twice equal (procedures/pack-small-image.rs) with the released petter and restart2 in them, named -petter-not-started; the petter's contract held in emulated machines (research surya-petter-emulated); the start program tested with stand-ins (procedures/start-from-memory.rs). LEFT, IN THIS ORDER (orchestration, 2026-12-23), since today's readers refuse the key: (1) lab-tools' release with [[boot.start]] on the lab host; (2) rhizoid's bump of lpoco-attended's manifest pin and its release; (3) here: the lpoco-attended tag in procedures/steps/Cargo.toml, and surya's held osfact pin moved on purpose from 0.54.0 to that release - device.toml with the key would be refused by 0.54.0 - but NOT past the one after osfact's landing 4, which moves commands; (4) the table: after = "qcom-wdt", run = ["/bin/lpoco-lease-petter", the values of device.toml], on_exit = "restart"; (5) pack: the name loses its mark, image_sha256 is set; (6) the emulated start: the petter started by init, the window, on_exit when it is killed; (7) the dry run. Then the author, with the phone in fastboot. Not proven by lab-tools: the sysrq fall-back of on_exit.

Waits
: lab-tools' release with [[boot.start]] (docs init-starts-a-program; osfact about 0.55, lpoco about 0.63), then rhizoid's bump of lpoco-attended

Blocked by
: surya-kernel-split-into-topics,surya-start-reads-the-petters-word

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build


<a id="surya-debian-root-check-is-shell-logic"></a>
### debian/in-the-root.sh is a kept check that parses apt and systemctl text in shell and types the parts, packages and snapshot again

Status
: open

Note
: sign seen by patrol (drift round 2026-12-23, practice 21: a kept check is no one-off, logic is Rust; look-around-first 'Ask the model'): debian/in-the-root.sh:42-43 derives which packages came from forky out of apt-cache policy text by awk and compares a typed list; :68 reads systemctl list-unit-files by awk; :46 'for part in sound calls modem sensors way-back' and the package list :32-34 are typed again from rootfs/README.md's table; the snapshot 20261218T000000Z stands at debian/in-the-root.sh:11 and debian/in-the-container.sh:7, the amd64 digest at debian/build-packages.sh:8 and debian/check.sh:9 (#507, #513, #519). Also procedures/steps/src/visit.rs:249-277: a test reads device.toml as text (text.find, starts_with) where the same file reads it through dev()/proc() (#515, #518). surya-osfact-parts waits on osfact's new shape; no gap was raised for the check itself. Next step: the lane says what of the check moves to osfact's Debian model or a Rust test, and names each fact once.

Opened
: 2026-12-23

Needs
: build


<a id="surya-agents-owner-line-names-the-old-title"></a>
### AGENTS.md's Owner line names surya-coordinator while the lane coordinator lands as lane-coordinator--surya--owner; line 43 still offers landit

Status
: open

Note
: sign seen by patrol (drift round 2026-12-23): AGENTS.md:3 '**Owner**: `surya-coordinator`' - none of the day's 25 landings carries that name (16 lane-coordinator--surya--owner, 5 steward, 1 orchestrator, 3 unknown on pin bumps), so who-lands counts every landing as another role's; AGENTS.md:43 'land with `land` (or `landit`)' names a retired route (route-check: landit - instead: a commit and land; the line dates from 2026-11-17). Walleye closed the same sign on 2026-12-22 (walleye-agents-owner-line-names-the-old-title). Next step: the owner line names the title the coordinator signs with; drop landit.

Opened
: 2026-12-23

Needs
: build


<a id="surya-start-reads-the-petters-word"></a>
### The start program reads whether a watchdog guards the start from the petter's own log line, not from who has the device open

Status
: done

Note
: Done 2026-12-23: the start program reads the petter's last GUARDED or UNGUARDED line from the image's dmesg (procedures/steps/src/petter.rs), and from the old system's pstore after a restart; the handle counting is gone. Tested: unit tests of the two lines (word for word from lab-tools a9110915) and of other lines holding the word; rehearsals guarded, unguarded, unguarded then guarded, neither line, log not read, another driver, a start that never answered, an older oops record, a guarded image lost before its window; the pstore script run by sh on folders made for it; the lines written to /dev/kmsg and read back through the shell on the ramdisk under QEMU (ignored test). NOT tested: the released petter's own lines (not released), any phone, the old system's own pstore layout.

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build
