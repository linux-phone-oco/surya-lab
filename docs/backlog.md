<!-- Generated from data/ by tad. Do not edit by hand. -->

# Backlog

<a id="off-state-charging"></a>
### The phone stays off when it is told to, and charges while off

Status
: open

Note
: Seen 2026-11-09. poweroff in pmOS boots pmOS again. The same shutdown from the EOS recovery on the phone stays off, until a charger is plugged in; then pmOS boots instead of Android-style off-mode charging (battery on screen, system off). So the hardware can stay off; pmOS or the boot chain does not. Not diagnosed. After the audio work.

Blocked by
: surya-bare-root-default

Opened
: 2026-11-09

Needs
: phone

Rank
: 62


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

Opened
: 2026-11-17

Needs
: build

Proof
: gps-fix

Rank
: 29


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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: Expect: monitor-sensor --proximity prints near: 1 when a hand covers the top bezel and near: 0 when removed. Only the hand is his: the program watches the reading and says when it saw both

Waits
: one moment of the author's hands, for three things together: the SIM in, a cable in the headphone jack, a hand over the top of the phone

Waits kind
: hands

Blocked by
: surya-bare-root-to-baseline

About
: sensors

Opened
: 2026-11-17

Needs
: phone

Rank
: 31

Witness
: person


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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): moved to lab-tools in November, where docs' base has it; nothing was left here.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a check for that series on the old system; it is part of surya-pmic-wdt-proof.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): there is no kept kernel on Debian: the series comes with the kernel's next line (surya-kernel-pmic-wdt, surya-kernel-supported-line).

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
### The build area ~/Projects/surya-audio read and cleaned: what the way back needs stays until the wipe

Status
: open

Note
: From orchestration (patrol): /home 94%, about 65 GB free; ~/Projects/surya-audio is 56 GB, the largest tree. ORDER: (1) MEASURE: du by top-level dir and by worktree/obj dir (du -sh, sorted), list git worktrees (git -C ~/Projects/surya-audio/linux worktree list) with status (clean?), branch, merged/pushed?, last use; list the kernel entries installed on the phone/ESP and which obj dir/release each came from (kept calls+, pmicwdt+, calls2+ ...). (2) PLAN in a research row BEFORE deleting: every path, its size, the proof it is unused (what references it: none/entry/keeper), and what regenerates it. (3) REMOVE ONLY what is provably unused: (a) build output dirs (obj-*) of kernel builds no installed entry, try, or kept kernel references, AND not needed to promote calls2+ (keep calls+'s and calls2+'s trees and objs until kept-kernel-with-pmic-wdt is done); (b) worktrees that are CLEAN (git status empty), whose branch is landed or pushed - use 'git worktree remove' (it refuses a dirty one; never rm -rf a worktree, never --force), then 'git worktree prune'; (c) regenerable caches (ccache/pip-less caches) if they exist and the next build only gets slower. NEVER: the kept kernel's and calls2+'s source+obj, the current try, any tree a running keeper uses (wt-surya-keeper-*, a lease held), the .git dirs, the dtb/vmlinuz/modules the entries were installed from (keep the artefacts needed to reinstall the kept kernel), anything with uncommitted work or an unpushed branch. Doubt = keep and list it. (4) Report what was freed (GB per category) and the free space of /home before and after to the surya coordinator; land the research row (the deletion list).

CAUTION (top coordinator, after orchestration's cleanup removed a worktree of a builder that was still running: clean, nothing lost, but its next command failed): an idle mtime is NOT proof a worktree is unused. BEFORE removing ANY worktree or build dir: (1) the worktree name's run id (wt-surya-keeper-<run>, wt-... ) against the RUNNING sessions (mcp list_sessions running / ListAgents; a Launcher: ... session whose turn is in progress); (2) any lease held (lpoco lab keeper status); (3) lsof/fuser +D on the path (no process has it open or as cwd); (4) a build in progress (ps for make/ninja/clang/rustc/cargo under the path). Only when ALL are clear remove it - and not in the same hour a keeper is running. Doubt = keep and list it.

NEVER DELETE (orchestration, urgent): both copies of the Nura base image 20261030-1151-nura-v26.06-sxmo-de-sway-qcom-sm7150.img (~/Projects/surya-audio/image/ and image-fresh-stock/) and any other stock/base image or flashing artefact; the cleanup waits for surya-base-image-named (sha256 recorded).

Blocked by
: surya-bare-root-default

About
: surya-bare-root-default

Opened
: 2026-11-19

Needs
: phone

Rank
: 70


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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): the checks still wanted are surya-health-checks-for-debian's.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): blanking the screen in a call is a shell's work, and surya has none. The sensor itself: sensors-proximity-cover-witnessed.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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


<a id="volte-and-emergency"></a>
### VoLTE and emergency calls, to finish calls and messages

Status
: open

Note
: The author, 2026-11-17: confirm first whether today's working calls go over VoLTE (Germany has switched 3G off; read the modem's call and IMS state during the daily echo call). Emergency calls are proven without dialling an emergency number: the modem's emergency number list and its readiness, never a real 112 call.

Blocked by
: surya-sim-back-measured

Opened
: 2026-11-17

Needs
: phone

Proof
: volte-call

Rank
: 50


<a id="verify-headphone-mic-earpiece"></a>
### Sound from the headphone jack heard

Status
: open

Note
: Microphones and earpiece are measured since; the jack's detector is there, its sound was never heard. A cable from the phone's jack to the lab machine's analogue line input, plugged once, lets the program play a tone and find it in the recording: no microphone and no listener. The lab machine has such an input (ALC887, `arecord -l`, 2026-12-23); its line socket read empty that day (amixer: Line Jack off), as did both microphone sockets. No microphone is plugged into the lab machine, so there is no other way there.

Waits
: one moment of the author's hands, for three things together: the SIM in, a cable in the headphone jack, a hand over the top of the phone

Waits kind
: hands

Blocked by
: surya-bare-root-to-baseline

About
: audio-mic

Opened
: 2026-11-04

Needs
: phone

Rank
: 32

Witness
: person


<a id="camera-identify-slots"></a>
### Ask each camera slot what it is

Status
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): others have run cameras on this phone since; their work is read first (surya-cameras-from-public-work), and what it leaves open comes back as an item.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): as camera-identify-slots: superseded by reading the public work first.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): one step of the hunt for the sleep floor on the old system; the question and this step's idea are in surya-sleep-on-debian.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a step on the old system; its finding is held on Debian by surya-sleep-is-safe-on-debian.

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
: done

Note
: Done long ago: the kernel boots and runs the suite (run 20261119-174310); was never closed.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): buttons were checked by hand; vibration, the rest of it, is the part haptics and belongs to surya-bare-root-to-baseline.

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

Blocked by
: surya-bare-root-to-baseline

Opened
: 2026-11-11

Needs
: phone

Rank
: 42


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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): the attended session's pieces boot calls4 through systemd-boot on the old system; the runner's shape lives on in read-off-before-the-wipe and start-from-memory.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): twenty restarts of the old system with a bound; the frozen restart is asked on Debian by surya-shutdown-hang-pr66, which took the bound over.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): answered: the freeze was the restart OUT of the old system, not calls4 (research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus). What causes it is surya-shutdown-hang-pr66.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): for a test kernel started from the ESP by the old initramfs. Our own start keeps its words in ramoops, numbered, and the petter ends it; Debian has no ESP.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): moot: one of the two items it names is done, the other dropped.

About
: deep-sleep

Opened
: 2026-11-19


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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): what a bite leaves in the PMIC is read once, in surya-pmic-wdt-proof.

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
: dropped

Note
: Dropped 2026-12-23 (decision 2026-12-23-surya-old-system-gets-no-more-work, on the author's question of that day): a wish for lpoco lab kernel try, which starts kernels through systemd-boot; surya starts them from memory now, and that program names what it waited for.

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
: done

Note
: Copied and checked on the lab machine (research surya-way-back-copied), the reflash written (procedures/way-back-to-the-kept-image.md).
Left: the same files on a second device, read back by the SHA256SUMS beside them. The lab machine has one disk, so this copy does not outlive it. The second device is one we have: the Pixel 2's own storage, asked of walleye's coordinator on 2026-12-23 (room, whether its userdata is about to be wiped). These files hold no private data; they are only not for publishing. It holds back the wipe alone, not a start from memory. The read-off folder is private and is not part of this copy: the wipe writes userdata and boot only, so the calibration partitions stay on the phone as their own original, and the folder is their second copy.
Walleye's coordinator, 2026-12-23: not a yes yet; they read the free space and set a rule first (does userdata outlive their own work). They note that both devices lie on one desk, so it guards against a failed disk only; a second disk costs money and would be the author's word, asked only after that reading.

Done 2026-12-23: the archive is on the Pixel 2 and its sum was read there before and after a restart (research surya-way-back-two-places).

Waits kind
: none

Opened
: 2026-12-22

Needs
: build

Rank
: 3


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
: DECLARED, AND THE ROOT WITH ITS HEALTH CHECK PACKED (2026-12-23, osfact 0.60.0): parts core, way-back, lab/usb-access, kernel, no-storage, lab/words-to-the-kernel-log, lab/health (lpoco-health 0.64.2 by [package_files], surya's checks and health.env) and lab-tools' health/awake; packed twice equal as root/0efddbdceda9, osfact verify passes every line. The check runs over ssh, not by itself (item surya-health-scheduled). LEFT: the parts sound, modem, calls, sensors, one at a time, as rootfs/README.md and debian/README.md say (item surya-bare-root-to-baseline).

Waits
: the first start on the phone (surya-bare-root-first-boot)

Waits kind
: none

Blocked by
: surya-osfact-pin-moves

Opened
: 2026-12-22

Needs
: build

Rank
: 7


<a id="surya-bare-root-packed"></a>
### Boot image and bare Debian root packed twice, equal, the root started in a virtual machine

Status
: done

Note
: Step 7 of docs' research surya-on-debian. DONE 2026-12-23: boot image and root packed twice, equal (osfact 0.60.0, root/0efddbdceda9): the second small image whose init hands over, the root with its health check and health/awake, started in a virtual machine by the real program (research surya-root-start-rehearsed). LEFT: what the start on the phone shows (item surya-bare-root-first-boot).

Blocked by
: surya-osfact-parts,surya-kernel-in-the-root

Opened
: 2026-12-22

Needs
: build

Proof
: osfact verify on the packed image

Rank
: 8


<a id="surya-bare-root-to-baseline"></a>
### Parts added to the bare root one at a time until it passes what run 20261119-174310 passed

Status
: open

Note
: Step 10 of docs' research surya-on-debian (2026-12-22). Still from memory, so a bad try costs a restart, not a reflash. One unproven part per image (docs decision 2026-12-01-bringup-on-the-composed-base): firmware with Wi-Fi and Bluetooth, sound, sensors, modem without a SIM. Each proven part goes into [[composition]] with its run. The kernel is the one run 20261119-174310 had, so what fails is the new system: say which service was missing. The speaker, earpiece, microphone and echo checks need lab-tools' health-sound-checks-without-a-graphical-session, or they are skipped.

Waits
: the sound checks without a session (docs health-sound-checks-without-a-graphical-session)

Waits kind
: none

Blocked by
: surya-bare-root-first-boot,surya-part-touch,surya-part-sensors,surya-part-sound,surya-part-wifi,surya-part-modem,surya-part-console

Opened
: 2026-12-22

Needs
: phone

Rank
: 21


<a id="surya-sim-back-measured"></a>
### SIM back in: calls, SMS and data measured on the bare root

Status
: open

Note
: Step 13 of docs' research surya-on-debian (2026-12-22), on the installed system. Last passes 2026-11-17 (runs 20261117-094741 and 20261117-124832). The SIM has been out since. SMS and calls cost money: once a day at most.

One card for both lanes, agreed with walleye's coordinator on 2026-12-23: it goes into the Pixel 2 first (walleye can use it at once: google-walleye-lab walleye-modem-first-card-run, -sim-registers, -call-signalling), stays there until those are done, and moves to surya in the same visit as the cable in the headphone jack and the hand over the proximity sensor. Walleye's coordinator says when it is free. Nobody asks the author for the SIM on surya's behalf before both hold: the card is free, and surya's Debian is written.

Waits
: one moment of the author's hands, for three things together, after walleye is done with the one SIM: the card moved from the Pixel 2 into surya, a cable in the headphone jack, a hand over the top of the phone

Waits kind
: hands

Blocked by
: surya-bare-root-default

Opened
: 2026-12-22

Needs
: phone

Proof
: call-echo, sms-loopback, mobile-data

Rank
: 23

Witness
: person


<a id="surya-bare-root-default"></a>
### The wipe: Debian written to surya as its only system, the old one gone

Status
: open

Note
: Step 12 of docs' research surya-on-debian (2026-12-22). The author turned down a system beside the old one (docs turn 2026-12-22-234219). userdata holds the Debian root, boot the Android boot image. Before it: every line of surya-read-off-before-the-wipe done and the copy of the way back checked. The gate of quality (docs decision 2026-12-23-the-gate-to-the-first-write-is-quality, six points) is met, with the two files' sha256; the author gave the word for exactly this, erasing surya's old system once the six points are met, on 2026-12-24 (turn 2026-12-24-002000). After it, what was kept of the old system leaves this repository (surya-old-half-cleaned, 2026-12-23): device.toml [images] and [procedures.surya-read-off], the old system's [connection] (the new system's takes its place), procedures/way-back-to-the-kept-image.md, read-off-before-the-wipe.rs with its steps, and the pstore paths of the start from memory; off-state-charging is measured again on the new boot chain.

Waits
: a tool that writes a finished image to a named partition and reads it back (docs osfact-writes-a-phone-without-slots); then the gate's six points (procedures/road-to-the-wipe.md), no word of the author's

Waits kind
: none

Blocked by
: surya-bare-root-to-baseline,surya-read-off-before-the-wipe,surya-stock-image-second-copy,surya-health-scheduled,surya-root-clock,surya-pieces-on-debian,surya-root-hour,surya-storage-check-wider,surya-old-as-reference,surya-write-read-back,surya-starts-from-boot,surya-way-back-rehearsed,surya-kernel-proven,surya-recovery-second,surya-old-userdata-kept,surya-reboot-hang-ends

Opened
: 2026-12-22

Needs
: phone

Rank
: 22


<a id="surya-kernel-supported-line"></a>
### Surya's kernel on a supported line

Status
: open

Note
: Step 14 of docs' research surya-on-debian (2026-12-22). 7.1 has ended, and so has 7.2; neither 7.3 nor 7.4 has an sm7150 branch. The first boot and the baseline keep the same sources, because the comparison is with run 20261119-174310. Then: sm7150-mainline's newest branch if it is on a supported release, else 6.18, the long-term line (6.18.70 on 2026-12-20; sm7150-mainline has v6.18 and Mobian builds 6.18.51 for this chip), with our topics and the call driver brought back to it. The PMIC watchdog series (surya-kernel-pmic-wdt) is proven with it. Bringing the topics over to the new line needs neither osfact nor the phone and may go once the split is proven; the proof on the phone comes after surya-bare-root-default.

Waits
: its proof only: surya on Debian

Waits kind
: none

Blocked by
: surya-kernel-split-into-topics

Opened
: 2026-12-22

Needs
: build

Rank
: 50


<a id="surya-cameras-from-public-work"></a>
### The public camera work on surya read file by file: authors, licences, what to carry first

Status
: open

Note
: pulpoff/linux-surya reports all five sensors streaming (IMX682, S5K3T2, Hi-1337, Hi-259, OV02B1B), woodyst/surya-pmos the main and front ones; the CSIPHY clock is sm7150-mainline PR 71. Neither repository states a licence GitHub recognises: read each file's header and history before anything is carried. Ends in a list of topics, main and front camera first, and a health check that takes a frame. Replaces most of the guessing in camera-identify-slots: the models are named.

Opened
: 2026-12-22

Needs
: research

Rank
: 9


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
: done

Note
: Done 2026-12-23: boot-surya-small.img (sha256 1bff0dfc...ed7ca, twice equal) in ~/.local/share/devlab/xiaomi-surya/small-image; its generated init starts lpoco-lease-petter v0.1.0 by [[boot.start]] after qcom-wdt, with restart2 beside it. Emulated, with our kernel: the petter started by the init 1.4 to 3.1 s after the kernel began, unguarded there; the restart by itself at 180 s; the petter killed: 'ended (137)' and the restart 1 s later. Opened and read once more by the lane coordinator: nothing in it touches the storage. Not on a phone: that is surya-small-image-started. The image was packed with lpoco 0.63.0; the start program checks its sum, so it is not packed again before the visit.

Waits
: lpoco-attended released on lpoco-manifest 0.69.x (its owner's)

Blocked by
: surya-kernel-split-into-topics,surya-start-reads-the-petters-word

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build

Rank
: 2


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

Rank
: 13


<a id="surya-agents-owner-line-names-the-old-title"></a>
### AGENTS.md's Owner line names surya-coordinator while the lane coordinator lands as lane-coordinator--surya--owner; line 43 still offers landit

Status
: done

Note
: Done with surya-old-half-cleaned: AGENTS.md's Owner line names lane-coordinator--surya--owner and offers land only.

Blocked by
: surya-old-half-cleaned

Opened
: 2026-12-23

Needs
: build

Rank
: 11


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


<a id="surya-kernel-in-the-root"></a>
### Surya's kernel package in the Debian root: a part that names linux-xiaomi-surya, its modules at the release the boot image starts

Status
: done

Note
: Done 2026-12-23: parts/kernel.toml names linux-xiaomi-surya ([package_files] in device.toml, by sha256; the link build/packages) and places our empty zz-qcom-bootimg, moved from rootfs/calls so that it is in every root with a kernel package. procedures/pack-root.rs step 7 checks on the built root: its one module release is the boot image's kernel's (read from the Image), the package ran no maintainer script, the one kernel hook is ours, and [boot] cmdline has no mobile.model=. Packed twice equal, osfact verify passes (root b04c535651c4, a TRIAL: no health). Not shown: a start of this kernel from this package, on any machine; surya's storage was not touched.

Blocked by
: surya-osfact-pin-moves

About
: surya-osfact-parts

Opened
: 2026-12-23

Needs
: build

Rank
: 6


<a id="surya-osfact-pin-moves"></a>
### Surya's osfact pin moves from 0.54.0 on purpose, with everything that must change beside it in one change

Status
: done

Note
: Done 2026-12-23: osfact 0.54.0 -> 0.57.0 by rhizoid's bump, with our edits on its branch: both sums from the release, udev out of parts/core.toml, the notes, the fixture renewed. The composition differs by udev and kmod alone; the trial root packed twice equal (bf2c0587b745, 17 of 17 by osfact verify), its list by the line 'package kmod 34.2-2'. Not started in a virtual machine again: osfact's builder started the same parts with udev and kmod (its page). What came after it, each its own: surya-small-image-packed, surya-kernel-in-the-root, health in surya-osfact-parts. The next move of the pin is surya-osfact-landing-4.

Waits
: the lab-tools release that has [[boot.start]], [package_files] and udev with kmod in the Debian distribution file (its owner says the version)

About
: surya-osfact-parts

Opened
: 2026-12-23

Needs
: build

Rank
: 1


<a id="surya-health-checks-for-debian"></a>
### surya's own health checks are Debian's: each carried, rewritten, handed to the shared suite or dropped

Status
: open

Note
: docs research surya-on-debian, 'The 14 health checks of its own', gave each a verdict; none is carried out. boot-basics: rewrite (it expects the old root, a loop image). pon-reason, power-radios-basics, buttons-rtc-sim: to the shared suite (lab-tools' queue has them named in health-sound-checks-without-a-graphical-session). speaker-stereo, earpiece, microphone-hears, call-echo: carried, but they play through a graphical session's sound server; they wait for that same item, and are left out of the root until then. sms-loopback: carried without its Sxmo path. amplifiers, microphone, call-audio, bt-suspend, sleep-way-back: carried; look whether each asks something true on a root without its part. known_failed_units for qbootctl goes: the unit is off. Also from surya-step-checks: standby current and reset types had no check and no way to read; not taken up here. 2026-12-23: tests/host/pon-reason-test.sh, the lab machine's test of pon-reason, goes wherever that check goes.

About
: surya-osfact-parts

Opened
: 2026-12-23

Needs
: build

Rank
: 12


<a id="surya-sleep-on-debian"></a>
### Deep sleep on surya's Debian: what keeps CX, AOSS and DDR up in s2idle, and the standby current beside Android's

Status
: open

Note
: The question of November's floor-* hunt, asked once on Debian. Where it stood: s2idle reaches cluster sleep, 31 to 120 mA, 63 % asleep, CX/AOSS/DDR counters stay 0; the ADSP and the cluster parameters are not the floor. Untried: the SH0 x=1,y=3 owner (then the QUP and crypto TAG_ALWAYS consumers), all genpd idle rows and regulator users across one cycle, USB runtime PM (pmaports 4846), the interrupts that wake the CPUs, the AOP that does not ack QMP, a debug dump at dpm_suspend_late, a 10 minute current read on battery with the cable out (goal under 15 mA; Droidian miatoll 9). Read first: tad q about --subject deep-sleep; the public work on 7.2/7.3 may have moved it since. The tool of a cycle is lpoco-health suspend cycle, not sleep/way-back.sh.

Blocked by
: surya-sleep-is-safe-on-debian

About
: deep-sleep

Opened
: 2026-12-23

Needs
: phone

Rank
: 80


<a id="surya-old-half-cleaned"></a>
### What only the old system had goes from surya-lab, as one piece, each removal with what replaces it or why nothing does

Status
: done

Note
: Done 2026-12-23. Gone: adsp/, sleep/, ui/, dt/, patches/, provision/, attended-session.rs with its steps, and device.toml's [provision], [kernels], [flash], [layer] needs/boot/firmware/file and [procedures.surya-attended-session]. Stays until the wipe (surya-bare-root-default): [connection], [images], [procedures.surya-read-off], the read-off, way-back-to-the-kept-image.md, the start's pstore paths. AGENTS.md and README rewritten; README says where surya differs from walleye. Proof: CI, every dry run, pack-root --stage parts, pack-small-image and the kernel package to unchanged bytes. tests/health is surya-health-checks-for-debian's.

Blocked by
: surya-small-image-packed

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: build

Rank
: 10


<a id="surya-osfact-landing-4"></a>
### Surya takes the release that moves osfact's commands: the installer is a tool of its own

Status
: open

Note
: The binary pin crossed it: osfact 0.60.0 (from 0.59.0 osfact makes images only, image-install puts them on the device; surya's root pack reads [install] with image-install 0.1.0). Left: the library of procedures/steps/Cargo.toml, still osfact-v0.48.0, whose started image shell and lease keeper moved into the crate image-install; taken on purpose, by rhizoid through orchestration, then the rehearsals and the emulated start of start-from-memory again: it is what speaks to the phone.

About
: surya-osfact-parts

Opened
: 2026-12-23

Needs
: build

Rank
: 24


<a id="surya-start-asks-nobody"></a>
### The start program and read-off ask nobody: each asking step measures, or ends with what it saw as an outcome

Status
: done

Note
: Done 2026-12-23: start-from-memory.rs asks nobody and ends on a letter (procedures/steps/src/ending.rs; how each is decided: first-start-from-memory.md, The keeper's run). Tested: 79 rehearsals, the dry runs, the two starts of image 1bff0dfc under QEMU (ended c, unguarded as emulated). Not tried: a real bootloader's battery-voltage, refusal and lost transfer; a guarded run through the whole program.

Blocked by
: surya-old-half-cleaned

About
: surya-small-image-started

Opened
: 2026-12-23

Needs
: build

Rank
: 2


<a id="surya-small-image-started"></a>
### Surya's small image started from memory by a keeper: first by command, then with the lease let go

Status
: done

Note
: RUN 2 2026-12-23 (test run 20261223-145653, research surya-lease-lapse, surya-restart2-reaches): outcome (a), the proof is met with the first start's pass. The go was opened by the lane coordinator, 2026-12-23 14:57 UTC, for this one run (the program started 14:56:53 UTC by the lab machine's clock); it is USED. Lease released, read back free; surya on its old system. NEXT: surya-bare-root-first-boot, the Debian root from memory.

Earlier: RUN 2026-12-23 (test run 20261223-145219, research surya-first-from-ram): outcome (b). The first start's result stands; that go is USED. The program now brings the phone to fastboot itself by restart2 and makes the one start left, the lease-lapse one (procedures/first-start-from-memory.md; the way itself is NOT YET TRIED on surya, research surya-to-fastboot-emulated and surya-word-misses-abl). No words are kept over a restart (research surya-restart-loses-words).

THE NEXT RUN'S GO, written by the builder; NOT OPEN until surya's lane coordinator writes here: opened by the lane coordinator.
A keeper's run, no person (decision 2026-12-23-surya-runs-its-own-phone-steps). OPEN ONLY when also: the dry run from main passed that day and walleye's coordinator has agreed the time.
WHAT, from main, once: `lpoco lab keeper take surya-keeper && rust-script --force procedures/start-from-memory.rs; lpoco lab keeper release surya-keeper`, the image boot-surya-small.img sha256 1bff0dfc5597e2d62d39883601a109bbfc80c396dce6f992dcf74b17b7aed7ca and no other, the tool restart2 sha256 7ef0d1055fe31da1f32ddc80cf4f9d6b79c455719107aec570d9a03db7951fdd. The phone may be on its old system or at its fastboot screen. From memory only: no flash, erase, format, slot or oem command; every fastboot call with serial fcbd04b4; the other phone on the bus is not touched. On the old system: restart2 put into /run, checked, its dry run asked, sync, the root remounted read-only (sysrq s, u), PMIC 0x88f read, then apart from the connection a fuse on the SoC watchdog (the one whose device link ends in 17c10000.watchdog, BusyBox `watchdog -T 30` killed hard, never another watchdog) and `restart2 --command bootloader`, not run when the fuse was not lit; a root that is read-only or was asked to be, and did not leave, is restarted plainly.
CONDITIONS, measured first by the program, by reading only: the lease is surya-keeper's; on the old system, surya by its device tree and the lowest battery voltage_now at least 3700 mV; in fastboot, product surya, battery-voltage at least 3700 mV ([health] battery_floor_mv, walleye's value, not measured) and battery-soc-ok not no. A voltage not said stops nothing and is reported.
OUTCOMES, the letter in the last lines and in outcome.txt (the command's exit status says nothing); of several that fit one run the first of f h d g e i c b a: (a) the lease held past the window and let go, the image restarted itself, the old system back -> with the first start's earlier pass the proof is met: the way is open for the Debian root from memory. (b) restart2 did not bring the phone to fastboot, no start made -> read to-fastboot*.txt (boot ids, 0x88f, restart2's words, the seconds from the send to the old system's next kernel): under 33 s fits the word not heeded, and next is the kernel that also writes the IMEM word; 33 s or more fits the fuse having ended it (a frozen shutdown, or restart2 come back; a slow restart is not ruled out) and shows nothing of the word; no second try. (c) started, but the petter says UNGUARDED: the lease was not tried -> the watchdog's name or module. (d) refused, with the bootloader's words -> a plain `fastboot reboot`; only boot is written next, on the author's go. (e) it left fastboot and the image was not seen -> read the run's folder; no words are kept over a restart; no second try. (f) nothing answers within all bounds -> nothing more is sent; tell the lane coordinator: the author is asked for one key press. (g) a condition not met, the check of the tool, of the fuse (no such watchdog, no BusyBox watchdog, or not lit) or of the read-only root among them, or whether restart2 was started is not known -> put it right. (h) the image outlives its window or its lapsed lease -> the petter's fault; no other start. (i) a start that did not go as planned -> read the run's folder; no other start.
Where the report's `The phone:` line says it was told to restart and came back to fastboot, the reboot word may stick (0x88f): the keeper tells the lane coordinator.
AFTER, in every case but (f) and (h): surya runs its old system and charges, not left in fastboot (the report says where it is left); the lease released and read back as free; the run's folder kept; the outcome by its letter. Where the run is recorded: item surya-start-runs-place.

Blocked by
: surya-small-image-packed,surya-start-asks-nobody,surya-old-half-cleaned

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: phone

Rank
: 4


<a id="surya-bare-root-first-boot"></a>
### Surya's Debian root started from memory by a keeper, after the small image has shown that it can

Status
: done

Note
: DONE 2026-12-23, RUN 1 (test run 20261223-195612, research surya-root-from-memory): outcome (a), all 9 steps passed: the Debian root started from memory, running with no failed unit, health 0 fail, restarted by command, old system back; nothing written. Proof linux-runs: passed in the root (that line alone would pass on any Linux; the run shows it was this root: / on tmpfs, nothing from /dev, systemd deb13u1, another boot id). The go was opened by the lane coordinator, 2026-12-23 (given as 21:00 CET; lease taken 20:56:11 CET), for this one run; it is USED. Lease released, read back free; surya on its old system. NEXT: surya-osfact-parts; surya-pieces-on-debian, surya-root-clock. The wipe (surya-bare-root-default) still waits on the author.

The course: procedures/first-root-from-memory.md; the program: procedures/start-root-from-memory.rs. Files run: boot-surya-root.img d1b32c25, root.tar.gz 7f90ec9c, pack 0efddbdceda9.

Waits kind
: none

Blocked by
: surya-small-image-started,surya-bare-root-packed

Opened
: 2026-12-22

Needs
: phone

Proof
: linux-runs

Rank
: 20


<a id="surya-sleep-is-safe-on-debian"></a>
### Sleep is safe on surya's Debian: twenty suspend cycles, no ADSP crash, no stalled processor, Bluetooth back

Status
: open

Note
: Before any hunt for current. The findings of November to be held on Debian: the ADSP crashes 3 s after a resume when the sensor daemon is attached, and a processor then stalls; our sensors part stops the daemon for sleep and starts it after (rootfs/sensors), and kernel.panic_on_rcu_stall turns a stall into a restart (rootfs/way-back). Bluetooth (88c000.serial, irq 157) ended the runs: its controller crashed or stormed in sleep; the CTS pull-down in the device tree hung the phone once; the untried way is a sleep hook that unbinds it from hci_uart_qca and binds it after, never rfkill. Proof: lpoco-health suspend cycle, 20 times, on the cable, with sound and Bluetooth asked after each; 'fatal error received' and 'IRQ sync failed to resume' in no log. First attended.

Blocked by
: surya-bare-root-to-baseline

About
: deep-sleep

Opened
: 2026-12-23

Needs
: phone

Rank
: 60


<a id="surya-shutdown-hang-pr66"></a>
### The frozen restart on Debian: twenty restarts with a bound, with and without sm7150-mainline PR 66

Status
: open

Note
: In November one restart in about ten froze after a clean stop, USB still up, ended only by the power key (research 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus). PR 66 (aggre2_noc) fixes a hang at shutdown on this chip; that ours is the same is a guess. On Debian: RebootWatchdogSec=20s, twenty restarts, each back within 90 s or a recorded watchdog reset, with and without the patch. The petter's restart (sysrq, no driver shutdown) goes past that path: its restarts count as a control.

Blocked by
: surya-bare-root-to-baseline

Opened
: 2026-12-22

Needs
: phone

Rank
: 40


<a id="surya-adsp-audio-boot-race"></a>
### A boot can come up with the ADSP lacking its audio services (no sound card): find why, make it self-heal

Status
: open

Note
: 8 of 42 starts of the old system had no sound card, 0 of 21 with the PD mapper loaded first (now parts/sensors.toml, since the ADSP first starts with that part). surya-audio-heal, which restarted the ADSP, never ran its restart path and is left out of the Debian part sound (git history of rootfs/sound): on Debian count the starts without a card first (health sound-card per start); if none, this item closes; if some, read why. The WORKAROUND marker went with the script.

Blocked by
: surya-bare-root-to-baseline

About
: audio-speaker

Opened
: 2026-11-18

Needs
: phone

Proof
: sound-card

Rank
: 41


<a id="bt-pairing"></a>
### Bluetooth pairs and carries audio: from partial to works

Status
: open

Note
: The author, 2026-11-17: Bluetooth is partial (controller and powered pass). A works test: pair with a second device and carry audio or a file. No person is needed: the lab machine has no Bluetooth adapter (looked, 2026-12-23), so the second device is the lab's Pixel 2, both sides driven over USB. Walleye's coordinator agreed in principle on 2026-12-23; the Pixel's Bluetooth is not up on mainline yet; they choose the moment when this item is filed as a run.

Blocked by
: surya-bare-root-to-baseline

Opened
: 2026-11-17

Needs
: phone

Proof
: bt-pairs

Rank
: 40


<a id="sleep-wakes-for-calls"></a>
### Waking from deep sleep for calls and messages

Status
: open

Note
: The modem's IPCRTR glink wakeup enabled, ModemManager's quick suspend and resume so that the modem is quiet before sleep; something that puts the phone back to sleep when it woke for nothing (no shell does it here: a unit of ours, if at all). Proof: a call to the sleeping phone rings within 5 s; an SMS arrives.
 Nobody has to listen: the lab's echo call and a message to itself come to the sleeping phone, and its own log gives the seconds. Only the SIM waits on hands (surya-sim-back-measured).

Blocked by
: surya-sim-back-measured,surya-sleep-is-safe-on-debian

About
: deep-sleep

Opened
: 2026-11-17

Needs
: phone

Proof
: wakes-for-call

Rank
: 61


<a id="surya-gps-first-fix"></a>
### GPS: the receiver runs, the satellites it sees counted, a fix if the place allows

Status
: open

Note
: Others report a fix with no kernel work: qmicli -d qrtr://0 -p --loc-set-engine-lock=none once a boot, then ModemManager (pulpoff/linux-surya; woodyst/surya-pmos keeps it in the modem's memory). Not measured here. Prefer the once-a-boot way: it changes nothing lasting. Whether it needs a SIM is not known yet. A keeper measures where the phone lies: that the receiver runs, how many satellites it sees and how strongly, and whether a fix comes within 30 minutes. Satellites seen but no fix is a result too: it says the receiver works and the place is poor. Only then would an open sky be worth asking for, as an item of its own.

Blocked by
: gps-measurable,surya-bare-root-to-baseline

Opened
: 2026-12-22

Needs
: phone

Rank
: 30


<a id="surya-kernel-pmic-wdt"></a>
### surya's kernel with the PMIC watchdog series (linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend) and &pm6150_wdt enabled, wakeup-source

Status
: open

Note
: 2026-11-19 18:42 attended run (author at surya, paused the lane before the bite look): calls4 booted by itself on the one-shot try (no freeze, run attended-3); the fuse was armed and the phone reset itself and came back on the KEPT kernel calls+ (not calls4), PON_REASON1=0x03 HARD_RESET+SMPL, POFF 0x00, pstore empty: the phone's own read does NOT yet say a pmic-wdt bite (proof pmic-wdt-bites not met; the look-for was not given). Phone left on calls+, healthy (lpoco-health 20261119-174249: 0 fail), way-back.sh check passes. Earlier try (attended-1): calls4 froze after the first boot, power hold recovered it, PON 0x03. Gaps for a builder: procedure has no --from point and no skip when the test kernel already runs; --until then a run from the top doubles the reboots (install refuses on the running calls4, a reboot to stock is needed first). Lane paused by the author; resume = rerun attended-session.


2026-12-23: a keeper's, no person. The attended session is gone (#553). Done when a kernel with the series starts from memory and the driver's probe is read, with PON S2_CTL and S2_CTL2 read and nothing written. The bite is surya-pmic-wdt-proof's.

Blocked by
: surya-kernel-supported-line

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Rank
: 51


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

2026-12-23 (surya-old-half-cleaned): sleep/way-back.sh, its build-wdt.sh and patches/qcom-wdt-keep-armed-in-suspend.patch are gone from main; git show 666374e:PATH gives each. A second way back for the wake test is to be decided again on Debian: the module parameter was refused as upstream policy (docs upstream item qcom-wdt-armed-in-suspend) and was built for the old system's kernel. The rule above on the boot after a bite holds on Debian too: it is the PMIC's behaviour.


2026-12-23: measured conditions instead of a person at the phone. A keeper runs the bite only when both hold: S2_CTL read back as 0x07 (a restart), and the kernel written in boot carries pm8916_wdt, because the start after a bite is always the one in boot, never the one from memory. That is why it waits for the installed Debian. S2_CTL reading anything else: no bite; the item is dropped with that reading as its result.

Blocked by
: surya-kernel-pmic-wdt,surya-bare-root-default

About
: deep-sleep

Opened
: 2026-11-18

Needs
: phone

Proof
: pmic-wdt-bites,pmic-wdt-wakes-in-suspend

Rank
: 52


<a id="surya-start-runs-place"></a>
### A start from memory is recorded in a place of its own, not as a health suite's run

Status
: open

Note
: The keeper's runs of 2026-12-23 (ids 20261223-145219 and 20261223-145653) are in test_runs, because there is no other place, and so the later one is surya's newest run there: `lpoco lab suite latest` readers and the board could take it for a health suite's result. Look first at where walleye records its starts from memory; use the same place, and move these rows there.

About
: surya-small-image-started

Opened
: 2026-12-23

Needs
: build

Rank
: 24


<a id="surya-kept-words-when"></a>
### Which ends of a kernel keep its last words on surya, and which lose them

Status
: open

Note
: Research surya-restart-loses-words. An image that hangs before its network leaves nothing to read, so outcome (e) has no evidence. First from the records alone: which end came before each of November's six archived consoles (panic, qcom_wdt bite, sysrq, order), by the journals and docs of 2026-11-18 and 2026-11-19. If a watchdog bite keeps them, a hung image does leave its words, and only the ordered restart loses them: then that is written into the endings. Only then ask whether a warm restart is worth a try, with the download flag's reading on our own kernel first.

About
: surya-small-image-started

Opened
: 2026-12-23

Needs
: research

Rank
: 21


<a id="surya-generated-pages"></a>
### The rendered pages are marked as generated, so a rebase settles them by itself

Status
: open

Note
: Asked through orchestration, 2026-12-23, no hurry: after the first Debian start, between two landings. land 0.3.128 settles files marked `linguist-generated` (or `merge=binary`) in a rebase by main's side and then runs `make land-regen`; today surya's rendered pages conflicted in several rebases. In .gitattributes mark exactly the pages this base's render writes, never a blanket docs/**, and hold the marks equal to what the render writes by a check in `make verify`: docs' Makefile has it as RENDERED, to copy. Conflicts in data/ must stay visible.

Blocked by
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build

Rank
: 25


<a id="surya-pack-leftover"></a>
### A killed pack leaves root/.packing that the next pack cannot delete

Status
: open

Note
: Seen 2026-12-23 while surya's root was packed (procedures/pack-root.rs): a pack that is killed leaves <out>/.packing, and the next pack fails on deleting it. Not fixed then, by surya's coordinator's word. Next: the pack removes its own leftover, or names the command that does.

Opened
: 2026-12-23

Needs
: build

Rank
: 26


<a id="surya-root-run-edges"></a>
### The root's start program: the smaller faults its review found

Status
: open

Note
: Review of 2026-12-23, none of them writes to the phone or hangs unbounded: a root that outlives its lease but answers only ssh ends (f) and is never told to restart; one failed ssh question ends (m) with no retry; a fastboot boot cut at 60 s ends (g) and a fault before image-install runs ends (i); ask() retypes image-install's ssh arguments instead of osfact's root_shell; check_plan passes a fastboot call without -s; plan, dry run, tar, gzip and journalctl have no time limit; the reader of image-install's output stops at a byte that is not UTF-8; install.log may hold earlier runs; root_facts and dev_net turn a missing key into 0 or empty. The rehearsal's build.sh carries logic that belongs in Rust, and needs a stand-in watchdog the init of lab-tools does not offer.

Opened
: 2026-12-23

Needs
: build

Rank
: 27


<a id="surya-health-scheduled"></a>
### surya's root runs its health check by itself after each boot: health/suite taken again and its timer enabled

Status
: done

Note
: DONE 2026-12-23, test run 20261223-210618 (surya-root-run-timer): the timer fired in the root on the phone, started the check at uptime 121 s by itself; 37 pass, 0 fail.

Waits
: an osfact release that can enable a timer on systemd (lab-tools: parts/health/suite)

Waits kind
: none

About
: surya-osfact-parts

Opened
: 2026-12-23

Needs
: build

Rank
: 10


<a id="surya-storage-check-wider"></a>
### storage-untouched says only what is mounted or swapped now

Status
: done

Note
: DONE 2026-12-23, shown on the phone (surya-root-run-timer, test run 20261223-210618): 81 block devices, all read-only, none written; written.txt empty. The nice refusal's missing test is surya-nice-refusal-untested.

Opened
: 2026-12-23

Needs
: build

Rank
: 12


<a id="surya-pieces-on-debian"></a>
### The health suite's lab-pieces check reads a Debian root's packages too, and says not known rather than missing

Status
: done

Note
: DONE 2026-12-24 (surya-proven-held, test run 20261224-020640): the phone says piece-package-lpoco-health pass, lpoco-health 0.65.6.

Waits
: lab-tools: health/suite/checks/base/94-lab-pieces.sh

Waits kind
: none

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build

Rank
: 11


<a id="surya-root-clock"></a>
### surya's Debian root knows the time, so its health reports carry the right date

Status
: in-progress

Note
: Shown on the phone 2026-12-23 (surya-root-run-timer): the start program set the lab machine's time (moved 21950793 s), clock-measured pass, the report dated right. Open until lab-tools has both: the snapshot's date as /usr/lib/clock-epoch's mtime in osfact, and the clock's source in lpoco-health's report facts. The floor stays Debian systemd's 2026-04-13. Network time: with Wi-Fi (timesyncd). No offset file, nothing kept (docs decision 2026-12-23-a-composition-depends-on-no-outer-state).

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: research

Rank
: 11


<a id="surya-root-hour"></a>
### Debian holds for an hour and over three starts, falls back when its lease lapses, refuses a password

Status
: done

Note
: DONE 2026-12-24 (surya-proven-held): (1) an hour, health at start and end alike; (2) the lapse, the old system about 125 s after the last lease write; (3) password refused for root and a made-up user, the key works; (4) three starts agree by compare-starts, one of them the hour.

Blocked by
: surya-kernel-proven,surya-root-keys-only

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 14


<a id="surya-part-touch"></a>
### Touch in the Debian root: the panel's firmware from the marked package

Status
: open

Note
: Touch needs no kernel change: the built-in driver asks for its firmware every 4 s for ever (linux drivers/input/touchscreen/nt36xxx_core.c), and the root it runs in after switch_root is where it then looks, so a try a few seconds after the hand-over finds the file (read in the source and in the first start log; not yet run on the phone). The part brings firmware-xiaomi-surya-touch alone: the whole firmware package in a root would start ADSP and CDSP by itself, so it is split in four (-touch, -adsp, -radio, -other; debian/in-the-container.sh), and the pack holds a root to the firmware files device.toml names (root_firmware). Proof: health touch-device (the suite passes it with no firmware at all) AND touch-firmware-loaded (tests/health/base/touch-firmware.sh: the driver says the chip runs it); a touch seen by a hand belongs to the one moment of hands. The candidate (part touch, absent without touchscreen) is on branch builder/surya-part-touch, not landed until its run.

GO TEXT: surya's root from memory with the one change `touch`. must_pass: touch-device touch-firmware-loaded. The boot image is unchanged.
a with both passing: the built-in driver takes the panel's firmware from the root, no kernel change, no processor started for it. Not proven: that a finger is read (the moment of hands).
n with touch-firmware-loaded failing: the driver's later tries do not find the file: then the driver as a module, a kernel change. n with another line: the part broke that. j, k, l, m: nothing about touch (0.3 MB and no unit added).
BASE AND HOUR: the go names the newest proven set at that moment and the run folders of its proof (at 2026-12-24 04:00 proven/1: set 858939dabcc5, root.tar.gz 71388a07, runs 2026-12-24-6, -7 and -8 under ~/.local/share/devlab/xiaomi-surya/start-root-from-memory/, proven/1 passed whole (hour, lapse); if the console font has passed, its set and folders, the candidate repacked on it). Three starts from memory, one of them `--stage hour` (hold 3600 s, the health read at its end too: docs one-flow section 13, point 2), then procedures/compare-starts.rs. Command: under `lpoco lab keeper take surya-keeper`, `rust-script --force procedures/start-root-from-memory.rs [--stage hour]`. Set and sums: from the real pack. Nothing is written to the phone.
LETTERS (procedures/first-root-from-memory.md): b, c, d, e, g: no start of the root; on the old system, or where it was (g). f: nothing answers, nothing more is sent: a person's hand on the power key. h: the run waited 355 s (back_wait 240 + lease reach 115) for the old system and the image still answers: it is told to restart; if it does not, the petter ends it 115 s after the last renewal and never past 4500 s of uptime; the old system comes back, no hand. i: cut short; old system. j, k, l, m: the root as a whole did not get in or hold; old system back (l once the lease lapses, at most about 2 min). n: up but not as it should be, restarted by command, old system back; composed-base failing there means two parts without a run: repack, no finding about this part.

ALSO MEASURED (from proven/1's hour, run 2026-12-24-8: 910 of about 950 kernel error lines were the touch driver asking for its firmware every 4 s): touch-firmware-loaded fails if any try fails after "Touch IC fw loaded ok", and no-error-without-end (surya's own, tests/health/base/no-endless-error.sh: no kernel error line more than 20 times, numbers taken out; the hour's next most was 10) goes into root_checks with this part. Expected: the lines only for the tries before the root is entered, the hour's errors about 40. must_pass gains no-error-without-end.

READY (2026-12-24 08:25): branch builder/surya-part-touch stands on the font's composition (288c64a), its candidate keys filled but for the set and sum (candidate_must_pass touch-device touch-firmware-loaded no-error-without-end). If the font passes, the base is its set 89b0eba624e0 and its runs; pack then: `rust-script --force procedures/pack-root.rs` in the branch's worktree.

PACKED AND REHEARSED (2026-12-24 09:00, ahead of the font's verdict; thrown away and packed again if the font fails): set a98105694984 on the font's composition (console/readable run 20261224-072656), root.tar.gz d921af9cdb24a7649b8ae8b3b57fdf3a1889a1e527bac5ce76d1e87045b31eb0, rootfs.img 159e74e716d95797565f1779540967c2bb7b9c70192a6016ba99b8281317d394, boot-surya-root.img d6096c402ff2401c663aafd634d4f8f4eb63fb9503075e3cb576078d8d5b501c (unchanged); two builds equal; the panel's two firmware files the only new ones, marked not to be passed on. Declared on branch builder/surya-part-touch as candidate_set, candidate_root_sha256 and candidate_must_pass (touch-device touch-firmware-loaded no-error-without-end), not landed: the proven keys come from the font's record. In the virtual machine (--stage hour, 60 s hold) the run went whole and ended (n) from hardware the machine lacks: composed-base passes and says "brought up now: touch", no-error-without-end, root-stays-as-built and sshd-takes-no-password pass; touch-device and touch-firmware-loaded fail there (no panel chip), so the firmware's load is first shown on the phone.

EXPECTED TO DIFFER in compare-starts, against the proven root's report (proven/1 with the font; its hour's report 20261224-072656: 42 pass, 3 known gaps, 15 not measured, 0 fail): touchscreen touch-device skip becomes pass; touchscreen touch-firmware-loaded is new and passes; kernel no-error-without-end is new and passes. So 45 pass, 3 gaps, 14 not measured, 0 fail. composed-base passes as before, its detail now naming "brought up now: touch". In the kernel log (no health line of its own) the touch driver's "request fw fail" lines, about 900 in an hour, stop after the few tries before the root is entered. Every other outcome as before; anything else worse is a finding.

Waits
: lab-tools' shared parts no-storage, words-to-the-kernel-log and usb-access's shape (one-flow design, piece 9)

Waits kind
: none

Blocked by
: surya-part-console

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 15


<a id="surya-part-sensors"></a>
### Sensors in the Debian root

Status
: open

Note
: From memory, one part: the ADSP's firmware, hexagonrpcd-sns with libssc2 and iio-sensor-proxy (rootfs/sensors, debian/hexagonrpcd-sns). NEVER a 180 degree udev rule beside firmware 971dfbf. Proof: health's motion-and-light passes; no ADSP crash in the run.

GO TEXT: surya's root from memory with the one change `sensors`. The ADSP starts (adsp.mbn, when udev loads qcom_q6v5_pas, the PD mapper loaded first); CDSP and modem have no file and do not start. must_pass: motion-and-light adsp-running.
Missing file: kernel "remoteproc remoteproc0: Direct firmware load for qcom/sm7150/xiaomi/surya/adsp.mbn failed with error -2" and adsp-running fails as offline: packing fault. Processor failing: "crash detected in adsp" lines and no-processor-crashes fails, adsp-running may still pass after its recovery: the sensor daemon or its registry is the question. motion-and-light failing with the ADSP up and no crash: iio-sensor-proxy started before the DSP had built its registry (seen once on the old system's first fresh start; here every start is fresh): read, no restart by hand. l: a DSP that hangs the machine, the petter's end.
BASE AND HOUR: the go names the newest proven set at that moment and the run folders of its proof (at 2026-12-24 04:00 proven/1: set 858939dabcc5, root.tar.gz 71388a07, runs 2026-12-24-6, -7 and -8 under ~/.local/share/devlab/xiaomi-surya/start-root-from-memory/, proven/1 passed whole (hour, lapse); if the console font has passed, its set and folders, the candidate repacked on it). Three starts from memory, one of them `--stage hour` (hold 3600 s, the health read at its end too: docs one-flow section 13, point 2), then procedures/compare-starts.rs. Command: under `lpoco lab keeper take surya-keeper`, `rust-script --force procedures/start-root-from-memory.rs [--stage hour]`. Set and sums: from the real pack. Nothing is written to the phone.
LETTERS (procedures/first-root-from-memory.md): b, c, d, e, g: no start of the root; on the old system, or where it was (g). f: nothing answers, nothing more is sent: a person's hand on the power key. h: the run waited 355 s (back_wait 240 + lease reach 115) for the old system and the image still answers: it is told to restart; if it does not, the petter ends it 115 s after the last renewal and never past 4500 s of uptime; the old system comes back, no hand. i: cut short; old system. j, k, l, m: the root as a whole did not get in or hold; old system back (l once the lease lapses, at most about 2 min). n: up but not as it should be, restarted by command, old system back; composed-base failing there means two parts without a run: repack, no finding about this part.

ALSO MEASURED, the mechanism at every start and not the outcome: health adsp-mapper-first (in part sensors) passes only when the kernel log says qcom_pd_mapper was loaded before qcom_q6v5_pas and before "powering up adsp", and probed before "remote processor adsp is now up", with the four times; a card that came up in the other order is a fail. The count of starts without a card goes on beside it over all later starts; 0 of 3 is no proof (8 of 42 gives 3 good in a row by luck 53 times in 100). must_pass gains adsp-mapper-first.

READY (2026-12-24): branch builder/surya-part-sensors stands on touch's candidate (builder/surya-part-touch), its candidate keys filled but for the set and sum (candidate_must_pass motion-and-light adsp-running adsp-mapper-first). Before its pack: touch's run name on [[composition.part]] touch (two parts without a run fail composed-base), taken from touch's hour once it has written its report, and the proven keys from touch's record. Then `rust-script --force procedures/pack-root.rs` in the branch's worktree, with [images.surya-root] root_sha256 taken out for that pack.
EXPECTED TO DIFFER against the root with touch: sensors motion-and-light and proximity-reads skip become pass; kernel adsp-running is new and passes; sensors adsp-mapper-first is new and passes. Everything else as touch's report; no-processor-crashes must stay pass.

Blocked by
: surya-part-touch

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 16


<a id="surya-part-sound"></a>
### Sound in the Debian root, heard by surya's own microphones

Status
: open

Note
: From memory, one part: the ADSP's audio services, the card's UCM profile (rootfs/sound), the PD mapper's order. Count the starts without a card (surya-adsp-audio-boot-race).
Who hears it: NO microphone is plugged into the lab machine (walleye's steward looked, 2026-12-23), so surya hears itself, as it does in a call: a quiet tone on the speaker, recorded by its own two microphones, then on the earpiece, by ALSA alone (docs health-sound-checks-without-a-graphical-session, lab-tools'). Shown for each: the tone's frequency in the recording, well above the same recording without a tone, and the left and right speaker told apart by two frequencies. One limit to say in the result: a speaker and a microphone of the same phone can also share a fault in the same digital path; the recording with the amplifiers off, where the tone must be gone, shows that it went through the air. The Pixel 2's microphone is a second ear, agreed with walleye's coordinator, if surya's own leaves a doubt. Low level: device.toml [hear], the author's word.
Proof: health's sound-card passes; the tone found in the recording, and not found with the amplifiers off.

GO TEXT: surya's root from memory with the one change `sound` and the candidate kernel, tree a11bd79b (the base and three sound topics, assembled by rhizoid; its own boot image, so a new boot sum; its release says -proven-2 only because composed-base asks a proven name, row surya-composed-base-candidate; it is proven/2 in no record until sound has passed, its tag local and never pushed before that). must_pass: sound-card ucm-loads mic-records speaker-left-heard speaker-right-heard earpiece-heard speakers-silent-amps-off.
First tone: -47.9 dBFS digital (device.toml [hear]: -6 dBFS at 20 % on a cubic curve), amplifiers at 0 dB, earpiece 18 dB lower, 1 s each; the check refuses above -30 dBFS and plays nothing if the level cannot be computed.
The card missing on any one of the three starts is (n), not a pass: the candidate kernel is not proven until the race has its cause and cure (research surya-adsp-pd-mapper-order) or the count says 0 of 3. No healing restart is in the root. speakers-silent-amps-off failing: the tone went through the digital path, no proof of hearing. k or l may here be the kernel's; boot-warnings names a new warning.
BASE AND HOUR: the go names the newest proven set at that moment and the run folders of its proof (at 2026-12-24 04:00 proven/1: set 858939dabcc5, root.tar.gz 71388a07, runs 2026-12-24-6, -7 and -8 under ~/.local/share/devlab/xiaomi-surya/start-root-from-memory/, proven/1 passed whole (hour, lapse); if the console font has passed, its set and folders, the candidate repacked on it). Three starts from memory, one of them `--stage hour` (hold 3600 s, the health read at its end too: docs one-flow section 13, point 2), then procedures/compare-starts.rs. Command: under `lpoco lab keeper take surya-keeper`, `rust-script --force procedures/start-root-from-memory.rs [--stage hour]`. Set and sums: from the real pack. Nothing is written to the phone.
LETTERS (procedures/first-root-from-memory.md): b, c, d, e, g: no start of the root; on the old system, or where it was (g). f: nothing answers, nothing more is sent: a person's hand on the power key. h: the run waited 355 s (back_wait 240 + lease reach 115) for the old system and the image still answers: it is told to restart; if it does not, the petter ends it 115 s after the last renewal and never past 4500 s of uptime; the old system comes back, no hand. i: cut short; old system. j, k, l, m: the root as a whole did not get in or hold; old system back (l once the lease lapses, at most about 2 min). n: up but not as it should be, restarted by command, old system back; composed-base failing there means two parts without a run: repack, no finding about this part.

ALSO MEASURED, the mechanism at every start and not the outcome: health adsp-mapper-first (in part sensors) passes only when the kernel log says qcom_pd_mapper was loaded before qcom_q6v5_pas and before "powering up adsp", and probed before "remote processor adsp is now up", with the four times; a card that came up in the other order is a fail. The count of starts without a card goes on beside it over all later starts; 0 of 3 is no proof (8 of 42 gives 3 good in a row by luck 53 times in 100). must_pass gains adsp-mapper-first. Here the candidate kernel is proven with it: a card missing on any start is still (n).

Blocked by
: surya-part-touch

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 17


<a id="surya-part-wifi"></a>
### Wi-Fi and Bluetooth in the Debian root, with nothing written to storage

Status
: in-progress

Note
: Wi-Fi alone (Bluetooth: surya-part-bluetooth). Part landed, not composed (parts/wifi.toml; research surya-radio-parts). Packing waits for the coordinator's word (order: console font, touch, sensors, sound, Wi-Fi, modem); then: compose on what landed before (branch builder/surya-candidate-wifi as of main 65a0f1f, to be redone), pack twice equal, rehearse in the virtual machine with a disk of the partition names.

PACK RISKS (from the packages' scripts and units; no pack finished): (1) rootfs.img is 512 MiB by osfact's default, about 445 used with this part: [procedures.surya-pack-root] size_mib gives more; of firmware-atheros' 95 MiB surya needs one file (ath10k/WCN3990/hw1.0/firmware-5.bin). (2) A stopped pack leaves files of the user namespace in OUT/.packing: the pack program removes them itself. (3) Adds 14 packages, the modem 19 more; no timer in any; rmtfs-dir and tqftpserv-populate-readwrite masked; shadow dates are fixed (SOURCE_DATE_EPOCH, read in the proven root). (4) wireless-regdb's default database is Debian-signed, our kernel trusts upstream's: one error line, a passive scan unaffected. (5) stays-as-built needs its run in the composition first, else two unproven parts fail 96-composed-base.

GO. The newest proven root + the one part wifi, from memory, nothing written. Image boot-surya-root.img (the declared one, unchanged); root.tar.gz sum and set folder: from the pack. Stages, each from the candidate's worktree with rust-script --force procedures/start-root-from-memory.rs: plain; --stage hour; plain; then procedures/compare-starts.rs against the newest proven set of that moment.
Conditions, measured by the run: the phone under surya-keeper's lease, answering on the old system; battery 3700 mV or more; files with the declared sums. SIM: none assumed; with one in, the modem may attach to the network by itself (not known).
Health: pass wifi-interface, wifi-scans (a count above 0), modem-running, storage-untouched, root-stays-as-built, sshd-takes-no-password and all that passed before; skip wifi-connected, wifi-reaches-gateway, bt-controller, bt-powered, modem-seen, sim-ready; no fail.
ABOVE ALL (n1): any sector written or discarded on any partition (written.txt) stops everything; the coordinator tells the Top; no further run until explained.
Outcomes: (a) as above: Wi-Fi receives, the modem's processor runs with rmtfs -r; proves the part for memory starts, not joining, not Bluetooth. (g)/(b) nothing started; (c) unguarded; (d)(e) image not started; (f) nothing answers: stop, tell the coordinator; (h)/(m) root restarted or outlived its lease (a modem fault taking the machine down, where kernel-stream.txt ends in modem lines); (i) cut short; (j)(k)(l) root not pushed, handed over or answering.
(n), in this order. n1 above. n2 surya-storage-read-only failed (no partition after 60 s, or not read-only): the lock refused, no modem server started. n3 modem-running fails, by kernel-stream.txt: MISSING FILE = request_firmware failed -2 for qcom/sm7150/xiaomi/surya/modem.mbn; NOT STARTED = no "powering up modem" line (rmtfs did not run: its unit, the lock, /dev/qcom_rmtfs_mem1); DEAD START = "Booting fw image .../modem.mbn" then "failed to authenticate image", "start timed out", "fatal error received", "watchdog received" or "crash detected in modem" with "handling crash"; no second try. n4 modem runs, wifi-interface fails: wlanmdsp.mbn not served (tqftpserv "failed to open"), or ath10k cannot fetch board-2.bin or firmware files; no ath10k line at all: Wi-Fi's firmware never announced itself. n5 interface there, wifi-scans fails: the scan did not run (ath10k lines) or 0 networks (look where the phone stands first). n6 another line fails (a new driver's warning, composed-base): named in health.txt.

Blocked by
: surya-part-touch

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 18


<a id="surya-part-modem"></a>
### The modem seen in the Debian root, without a SIM

Status
: in-progress

Note
: Part landed, not composed (parts/modem-manager.toml, needs wifi; research surya-radio-parts). After Wi-Fi is proven: compose, take modem out of [health] absent, let sim-ready accept a disabled modem, pack on the coordinator's word, rehearse.

PACK RISKS beyond Wi-Fi's: 19 more packages (ModemManager, polkit, dbus-broker...), no timer; users messagebus and polkitd, their shadow dates fixed by SOURCE_DATE_EPOCH.

GO. The proven root with wifi + the one part modem-manager, from memory, nothing written. Image as for Wi-Fi; root.tar.gz sum and set folder from the pack. Stages: plain; --stage hour; plain; compare-starts against the newest proven set of that moment.
Conditions: as for Wi-Fi. No SIM assumed: with one in, lpoco-health's modem-registered fails a modem nothing enables (lab-tools' to settle before that go).
Health: pass modem-seen, modem-firmware (the revision, no identifier), and all of Wi-Fi's; skip modem-registered, sim-ready, mobile-data; no fail.
ABOVE ALL: any sector written or discarded stops everything; the coordinator tells the Top.
Outcomes: letters as for Wi-Fi. (a) ModemManager sees the modem and reads its firmware revision, nothing connects: proves the part; no calls, SMS or data. (n) in this order: n1 a sector written; n2 the lock refused; n3 modem-running fails (as Wi-Fi's: missing file, not started, dead start); n4 modem runs, modem-seen fails: ModemManager or polkit failed (failed units), or no port for it (qrtr, rmnet_ipa0: ipa_fws.mbn, the ipa driver's lines); n5 seen, modem-firmware fails: ModemManager gives no revision (its journal); n6 another line, by health.txt. Nothing may show the IMEI or a number: a report that does is a fault of the check, and stays on the lab machine.

Blocked by
: surya-part-wifi

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 19


<a id="surya-old-as-reference"></a>
### What Debian will be compared with, read off the old system before it goes

Status
: done

Note
: Done 2026-12-23: read off the old system by reading only (research surya-old-as-reference, and surya-recovery-kind for surya-recovery-second). Not read: the mixer while a sound plays (the UCM files carry the sequences; the idle state has the speaker route set) and the sensor chips' names. For surya-part-touch: the old system loads the touch firmware from its initramfs. For surya-root-clock: RTC plus a kept offset, then NTP. For surya-part-wifi: rmtfs -r, partitions by label.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 13


<a id="surya-write-read-back"></a>
### Debian's root and boot image written to named partitions and read back

Status
: open

Note
: surya has one boot and one userdata, no second slot. A finished image is written to a NAMED partition and read back by sha256, and the tool refuses to write unless it is given the way back's files with their sums and has checked them. fastboot cannot read a partition back; our image started from memory can write and read over the cable, and it is also how the way back would be written if fastboot's own flashing failed. The tool's home is lab-tools (docs osfact-writes-a-phone-without-slots; image-install writes only NAME_{other} today). Not to be written a second time here. Proof: in a virtual machine with disks laid out as surya's (sizes from the read-off): both written, both read back equal; a wrong name, a wrong size, a missing way back and a short write each refused or seen.

A partition is named by its PARTLABEL only, looked up at the moment of the write: the sdX letters are not stable across starts (boot, dtbo and vbmeta on sde in the read-off, on sdf on 2026-12-23, read by the keeper). A name such as /dev/sdf45 is refused; the label must exist exactly once and have the size expected.

THE ORDER, decided 2026-12-24 (procedures/first-write.md): `boot` first, then `userdata`; the first block of `boot` and the first MiB of `userdata` written LAST, after the rest is read back; `userdata` discarded whole before (the old system's own partition table inside it has a backup at its end), and blkid says one thing after; the read-back past the page cache; an allow-list of labels, `boot` and `userdata`, in device.toml. The writer is today's second small image, started from memory; the image written to `boot` is another (surya-starts-from-boot), so the plan declares two.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: build

Rank
: 20


<a id="surya-starts-from-boot"></a>
### Debian starts by itself from boot, and falls back to the bootloader when it does not come up

Status
: in-progress

Note
: Written to boot, our image has no lab machine beside it. To design and prove before the wipe: it finds the root on userdata by its label and enters it; the petter holds the watchdog until the root says it is up (health's boot check, not a lease from the lab machine); when Debian does not come up in time, the phone goes to the BOOTLOADER by restart2's word (proven from the old system, not from our image), not round in circles; no count of failed starts is kept (the author's ruling of 2026-12-23: nothing is kept across starts), so ONE start that does not come up in time goes to the bootloader, where the lab or a person takes it from there; whether that is too strict for a phone in a pocket is said to the author beforehand, on the page of what changes, and holds up nothing. What a Debian upgrade may never touch: the boot partition (our empty zz-qcom-bootimg hook), no `mobile.model=`. Proof in a virtual machine: a good root starts by itself with no lab machine; a root whose init fails, one that hangs, and one without sshd each end at the bootloader's stand-in. On the phone, from memory, before the wipe: our image reaches fastboot by the word.
FROM surya-recovery-second (2026-12-23), not known and not tried: does the bootloader start recovery by itself when boot fails, and does the restart word `recovery` reach it. The e/OS recovery there is also our one way out of a PMIC watchdog restart loop (its power-off): writing over it needs a replacement first.

FROM THE WRITE'S TABLE, 2026-12-24 (procedures/first-write.md): (1) with no whole root of ours on userdata it restarts by the word `bootloader`, shown on the phone FROM MEMORY, three times, the old system in place, before anything is written; (2) the petter's own fall-back carries that word too (docs lease-petter-falls-back-to-a-choice: needed now, no longer "later"); (3) before it enters the root it waits some seconds on its USB network for the lab machine's "stay", so that a root that panics in a circle can be caught. NOT KNOWN: whether the word can be set beforehand (PMIC register 0x88f) so that ANY restart before the root is up, a panic or the watchdog, ends in fastboot; that would close the circle without a lab machine.

2026-12-24: design recorded (research surya-default-boot-design). The image that shows the way to fastboot is packed and rehearsed in a virtual machine (procedures/way-to-fastboot.md); next: a keeper runs procedures/show-the-way-to-fastboot.rs. The default image itself waits for lab-tools' [boot.root] and fall-back.

2026-12-24: the root on storage is mounted ro,noload on a node set read-only, under a tmpfs overlay, never read-write (the init's mount options); 'ours and unclean' is its own verdict and ends as 'no root'. The two proofs of the default's petter on the phone are planned in research surya-default-boot-proofs: (1) a lapsed lease after the root reaches fastboot by the word, (2) no hard limit holds only with the lease.

2026-12-24 (surya-way-shown): shown on the phone from memory, three starts in a row: no root of ours, nothing written, fastboot by the word.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: build

Rank
: 20


<a id="surya-way-back-rehearsed"></a>
### The way back to the kept image, rehearsed as far as it goes without writing

Status
: open

Note
: procedures/way-back-to-the-kept-image.md has never been run in its present form. As far as it goes without a write: the files' sums on the lab machine; the copy fetched from the Pixel 2 and unpacked, its sums equal; in fastboot, by reading: product, unlocked, the size of boot and userdata against the files, max-download-size against how the image is split; the page made one program (nobody types a flash command by hand) whose dry run lists exactly two writes, boot and userdata, by surya's serial; the same two writes and a read-back done whole on a virtual machine's disks, and the old image seen starting from them as far as the machine allows. Proof: that dry run and those reads.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 20


<a id="surya-kernel-proven"></a>
### Proven/1: the kernel's proven list is the base alone, and the root starts on it

Status
: done

Note
: DONE 2026-12-24: steps A, B and C. proven/1 (the base alone) in the root started three times with agreeing health, once for an hour, and ended by a lapse (surya-proven-held). Next by the order: console/readable as the first N+1.

Blocked by
: surya-health-scheduled

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: build

Rank
: 12


<a id="surya-recovery-second"></a>
### The recovery partition looked at as a second start for a phone with one boot partition

Status
: done

Note
: surya has one boot partition; recovery could hold a second start. Known from the read-off of 2026-12-23, on the lab machine: recovery is 134217728 bytes, the same size as boot, and begins with an Android boot image (page size 4096, kernel at 0x8000, a stock command line). So something Android's is on it and our image would fit. To read, by reading only (asked of the keeper of surya-old-as-reference): which recovery it is, and whether misc holds a command. NOT KNOWN: whether the bootloader starts recovery by itself when boot fails; stock bootloaders of this kind go to fastboot instead (inferred, not measured), and enter recovery by keys, by misc's command or by the restart reason `recovery` (mode-recovery = 1 is in our device tree; restart2 can send the word, which has reached the bootloader for `bootloader`). What follows for surya-starts-from-boot: fastboot is the fall back we have proven; recovery would add a start without the lab machine. Writing it is a write to the phone: only with the wipe's own go, and what is on it now is kept in the read-off.
DONE 2026-12-23, by reading only (research surya-recovery-kind). Its one use in our records: in November 2026 the author started it by hand and used its power-off to end a restart loop after a PMIC watchdog bite ("a full power-off from eOS recovery, 30 s, USB out", item surya-pmic-wdt-proof). SO BEFORE ANYTHING ELSE IS WRITTEN THERE, THAT WAY OUT NEEDS A REPLACEMENT. The keys that start it are in none of our records. Read: 134217728 bytes, as boot; Android boot header v2 (kernel 17777757 B, ramdisk 14344498 B, own dtb and recovery_dtbo); /e/OS 3.1.4 recovery, Android 15; misc without a command (first 2048 bytes zero). Still not known, asked in surya-starts-from-boot: whether the bootloader goes there by itself, and whether the word recovery reaches it.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 20


<a id="surya-part-console"></a>
### The console's font readable on surya's screen, by the shared part

Status
: done

Note
: DONE 2026-12-24 (research surya-console-proven): three starts from memory agree, one for an hour, console-readable passes, no sector written; 89b0eba624e0 is the proven root. Left elsewhere: two udevd errors a start from Debian's console-setup rule (lab-tools item console-readable-masks-debians-console-setup-rule).

Blocked by
: surya-root-hour

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 15


<a id="surya-nice-refusal-untested"></a>
### The root start's refusal at a nice value above 0 has no test of its own

Status
: open

Note
: Left from surya-storage-check-wider: the program refuses (g) above 0; no test holds it.

About
: surya-bare-root-first-boot

Opened
: 2026-12-23

Needs
: build


<a id="surya-old-userdata-kept"></a>
### What only the old userdata holds is found and copied before it goes

Status
: done

Note
: DONE 2026-12-24 (research surya-old-userdata, #610): userdata holds only the old system; what is only there was copied to the lab machine and checked by sha256.

About
: surya-bare-root-default

Opened
: 2026-12-23

Needs
: phone

Rank
: 10


<a id="surya-root-keys-only"></a>
### The root's sshd offers keys only: no password method

Status
: done

Note
: DONE 2026-12-24 (surya-proven-held, test run 20261224-020640): sshd-takes-no-password pass on the phone; root and a made-up user refused with publickey only; the key works.

About
: surya-bare-root-default

Opened
: 2026-12-24

Needs
: build


<a id="surya-part-bluetooth"></a>
### Bluetooth in the Debian root, after Wi-Fi

Status
: open

Note
: The chip asks qca/crbtfw01.tlv and crnv01.bin, in no Debian package: the old system took them from firmware-google-sunfish 2-r0 (names and sums: research surya-radio-parts). Then bluez and its address: the old system made one up (bootmac), which needs a choice. Wi-Fi does not wait for it.

Blocked by
: surya-part-wifi

About
: surya-bare-root-default

Opened
: 2026-12-24

Needs
: build

Rank
: 19


<a id="surya-smmu-splash-faults"></a>
### The display's IOMMU reports ten context faults at each start of surya's root

Status
: open

Note
: Seen in proven/1's kernel log (run 2026-12-24-8): ten 'arm-smmu 15000000.iommu: Unhandled context fault', fsr=0x402, iova=0x9c003000, SID 0x800 (mdss, sm7150.dtsi), at 2.3-2.6 s, before msm_dpu binds at 3.7 s. INFERRED, not shown: the display still scans the bootloader's splash buffer when the SMMU takes it over. The test that settles it: that buffer declared as reserved memory with its IOMMU mapping in the device tree, one start, and the faults are gone. Belongs to the screen's work.

About
: surya-bare-root-default

Opened
: 2026-12-24

Needs
: research


<a id="surya-composed-base-candidate"></a>
### lab-tools: composed-base takes a candidate's kernel from [layer.kernel] as declared, so a candidate carries no proven name

Status
: open

Note
: A row for lab-tools. composed-base passes only when the kernel's release ends -proven-N and the composition's kernel line ends /N (read 2026-12-24 at osfact-v0.61.0 and main), so a candidate kernel built from its own list must call itself the next proven number before it has passed. Wanted: a candidate's N, or its tag, taken from [layer.kernel] as the manifest declares it. Proof: a test with a candidate tag of another list that passes, and a wrong release that fails.

Waits
: lab-tools (health/suite/checks/base/96-composed-base.sh)

Waits kind
: none

Opened
: 2026-12-24

Needs
: build


<a id="surya-reboot-hang-ends"></a>
### A restart of surya's Debian that hangs ends by itself

Status
: open

Note
: Part `hung-restart-ends` (parts/hung-restart-ends.toml) sets RebootWatchdogSec=30s; health's hung-restart-ends (tests/health/base) asks systemd for it. Ready, NOT composed, nothing run on the phone. Why: Debian's systemd 257.13 opens the watchdog for a reboot with 10 min unless told; surya's holds 32 s at most (qcom-wdt.c at fd78d17954a8: 0xFFFFF ticks of the 32000 Hz sleep clock), so it is refused and disarmed (src/core/main.c, src/shared/watchdog.c). Small; may go between sensors and sound; the coordinator says when.

The proof is built: start-root-from-memory `--stage hang` and `--stage hang-control` (procedures/steps root_hang.rs). Rehearsed in a virtual machine with surya's own qcom_wdt (research surya-hung-restart-vm): without the part systemd is refused and the watchdog disarmed; with it, held at 30 s. The VM cannot bite.

NEXT, before the go: the coordinator composes the part, as the one change beside the proven root (as touch was, candidate_must_pass hung-restart-ends): [[composition.part]] hung-restart-ends; base/hung-restart-ends.sh in root_checks; that file and its name in PIECE_FILES in parts/lab/health.toml (the count in the test health_is_the_roots_checks_and_the_env_of_device_toml grows by one).

GO TEXT: two runs from memory under `lpoco lab keeper take surya-keeper`, nothing written to the phone, sets and sums from the real pack. (1) `rust-script --force procedures/start-root-from-memory.rs --stage hang`: the root with the part (the candidate). (2) the same with `--stage hang-control`: the proven root, without it. After its health check each run puts into the running root, never into a part, a hook in /usr/lib/systemd/system-shutdown/ that starts its own sender of the kernel log, sleeps 60 s, writes `surya-hang: the sleep is over` and lets the restart go on; then `reboot`. Kept: hang.txt (the verdict, systemd's lines), hang-stream.txt.

LETTERS of the hung restart, with where the phone is (the run's own letter beside each):
(a) part root: systemd says `Watchdog running with a hardware timeout of 30s.`, the phone stops answering about 30 s after the hook begins and the 60 s line never comes: the watchdog ended a hung restart. Phone on its old system. Run (a).
(b) control: systemd says `Failed to set watchdog hardware timeout to 10min`, the line comes at 60 s and the restart goes on: without the part nothing ends a hung restart. Old system. Run (a).
(c) control also ends at about 30 s, no line: the watchdog was not disarmed and the part is not what does it: a finding, not a pass. Old system. Run (n).
(d) part root, the line comes: the part did not hold. Old system. Run (n).
(e) the phone goes at another time, or the hook's words or systemd's line are not read: nothing is shown; hang.txt and usb.txt say what was seen. Old system. Run (n).
(f) the old system does not come back: the run's own letter f or h: nothing more is sent, tell the coordinator; with f a person holds the power key.
(g), (i) the root does not fit the stage, or the hook was not put: no restart was made hung. Old system.

AGAINST A HANG OF THE HOOK ITSELF: it waits for nothing but its sleep of 60 s; its sender runs behind it, a write to the kernel log does not block; systemd-shutdown ends its hooks after 90 s (src/shared/exec-util.c, do_execute's alarm), which is why the sleep is 60 and not 90: a 90 s hook would be ended before its line. With the part the watchdog ends it besides. In the control nothing else does: if the sleep and systemd's alarm both failed, the phone would stay hung until the power key is held.

About
: surya-bare-root-default

Opened
: 2026-12-24

Needs
: build

Rank
: 17


<a id="surya-watchdog-sysfs"></a>
### surya's next kernel config turns CONFIG_WATCHDOG_SYSFS on, so the phone says which watchdog it has and its limits

Status
: open

Note
: A one-line change of kernel/surya.config, a wish for the kernel after the sound candidate, not into it. Read on the phone 2026-12-24 (touch's run): /sys/class/watchdog/watchdog0 has only dev, device, power, subsystem, uevent; identity, timeout, max_timeout and min_hw_heartbeat_ms are not there. Until then the 32 s maximum is the driver's arithmetic.

Opened
: 2026-12-24

Rank
: 30
