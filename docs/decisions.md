<!-- Generated from data/ by tad. Do not edit by hand. -->

# Decisions

<a id="2026-11-17-deep-sleep-measured-s2idle"></a>
### 2026-11-17-deep-sleep-measured-s2idle

Date
: 2026-11-17

Brief
: Deep sleep on surya is made on mainline s2idle and taken to the SoC's floor step by step, each step measured by the SoC's own sleep counters (qcom_stats: CX collapse, AOSS sleep) across a real susp...

Decision
: Deep sleep on surya is made on mainline s2idle and taken to the SoC's floor step by step, each step measured by the SoC's own sleep counters (qcom_stats: CX collapse, AOSS sleep) across a real suspend: first a measured sleep on today's kernel, then the cluster sleep parameters from surya's own firmware tables, then whatever holds the audio DSP awake, then the FastRPC helpers stopped across suspend so the sensors come back; waking for calls and messages follows on that floor, by the modem's IPCRTR wakeup with ModemManager's quick suspend/resume, as postmarketOS does on the OnePlus 6. The check soc-sleeps says it after every boot: unknown until the phone has slept, broken if it slept and the SoC stayed up, works once the SoC reached its floor.

Why
: Every step is small, falls back by itself (one sleep woken by the clock; a test kernel tried once) and is settled by a number the SoC counts itself, so progress is certain rather than claimed - nobody has published a measured floor for SM7150 on mainline, and the postmarketOS page that calls suspend working has no measurement behind it. The first step settles the biggest unknown: whether this SoC reaches its floor at all on mainline, before effort goes into waking it. Two causes are already in sight and both are cheap to try: the device tree asks the firmware for SC7180's cluster parameters (0x41001244, 0x4100b244) where surya's own tables have 0x41002244 and 0x4100c244, and the deepest was never entered once; and the audio DSP has never slept this boot. What it changes - a device tree fix, a vote released, a hook - goes upstream to the SM7150 series, pmaports and ModemManager, for every SM7150 phone. Reckoned: the measured sleep 2-3 agent-hours with its devlab verb; the cluster parameters 2; the audio DSP 4-8; the helpers 2-4; waking for calls 6 and a SIM card.

Rejected
: Waking for calls first on today's kernel (postmarketOS's OnePlus 6 recipe as it is): no SIM card in the lab to prove it, it says nothing of whether the SoC sleeps - a phone that rings but drains in a day is not deep sleep - and it is still reported broken on OnePlus 6/6T and Pixel 3a; it is the last step here, not the first. Android's kernel through Halium (Ubuntu Touch runs on surya): deep sleep works there, but on the vendor's 4.14 kernel and Android's blobs, with nothing upstream and the mainline conveyor abandoned; kept only as observed behaviour - its standby current is the number to match. Runtime idle without suspend (the screen off, userspace running, the SoC left to reach CX collapse in idle): nobody has reached the floor that way on Qualcomm mainline, userspace timers keep waking the CPUs, and it needs every vote released that s2idle needs; the counters measure runtime idle too, so nothing of it is lost. A power manager of our own, as Crust on the PinePhone: Qualcomm's always-on subsystem runs signed firmware and the modem is inside the SoC with no ring line, so it cannot be done. Guessing at the cluster parameters or the audio DSP without a measured sleep first: a change could not be told to help without the counters across a suspend.

About
: deep-sleep


<a id="2026-11-11-efi-kernel"></a>
### 2026-11-11-efi-kernel

Date
: 2026-11-11

Brief
: Test kernels are booted from their EFI image (vmlinuz.efi), and the conveyor refuses anything else.

Decision
: Test kernels are booted from their EFI image (vmlinuz.efi), and the conveyor refuses anything else.

Why
: A gzip kernel was chosen by the bootloader, counted down, and could not start - silently, before any log.

Rejected
: Sort keys, a stored default entry, a second boot partition - each checked and ruled out.


<a id="2026-11-11-lpi-mux-from-vendor"></a>
### 2026-11-11-lpi-mux-from-vendor

Date
: 2026-11-11

Brief
: The audio pin driver's function slots for the SoundWire pins follow the phone's own Android kernel (gpio19 swr_tx_data in slot 3, gpio23 swr_rx_data in slot 2).

Decision
: The audio pin driver's function slots for the SoundWire pins follow the phone's own Android kernel (gpio19 swr_tx_data in slot 3, gpio23 swr_rx_data in slot 2).

Why
: A bus clash on the TX bus came right before the codec's timeout; the driver's table disagreed with the vendor's pin description on exactly these pins; corrected, the codec came up on the first boot.

Rejected
: Treating the clocks switching off as the cause; changing the macros' autosuspend.


<a id="2026-11-11-measure-before-changing"></a>
### 2026-11-11-measure-before-changing

Date
: 2026-11-11

Brief
: Boots that come up without the sound card are measured over a run of reboots before anything is changed.

Decision
: Boots that come up without the sound card are measured over a run of reboots before anything is changed.

Why
: It happened once in several boots; the audio processor's service channel never appeared. A guess at a cause would be untestable without a rate.

Rejected
: Unmasking the helper service masked for the suspend crash, on a hunch.


<a id="2026-11-11-modem-read-only-first"></a>
### 2026-11-11-modem-read-only-first

Date
: 2026-11-11

Brief
: With the SIM in, the modem is examined read-only first; switching the radio on is the only change made, and nothing that calls, messages or uses data happens without the author's word.

Decision
: With the SIM in, the modem is examined read-only first; switching the radio on is the only change made, and nothing that calls, messages or uses data happens without the author's word.

Why
: A SIM card costs money and reaches people; the phone's state stays known.

Rejected
: Trying a call or a data connection straight away.

Research
: the-modem-with-a-sim


<a id="2026-11-11-not-power-management"></a>
### 2026-11-11-not-power-management

Date
: 2026-11-11

Brief
: The capture failure is not chased in runtime power management.

Decision
: The capture failure is not chased in runtime power management.

Why
: With the bus controllers, macros, codec and SoundWire devices all forced awake, the read failure came at the same moment, the same way.

Rejected
: Changing the macros' autosuspend or the controller's clock-stop handling.


<a id="2026-11-11-right-is-bottom"></a>
### 2026-11-11-right-is-bottom

Date
: 2026-11-11

Brief
: The right channel is the bottom speaker.

Decision
: The right channel is the bottom speaker.

Why
: With the microphone at the bottom speaker the right channel read 7 dB louder (-20.4 against -27.6 dBFS; room -85.7).

Rejected
: An earlier 2 dB lean, taken while the microphone was not yet placed.


<a id="2026-11-11-show-both"></a>
### 2026-11-11-show-both

Date
: 2026-11-11

Brief
: Where the community's report and our measurement disagree, both are shown side by side; where we know nothing, the report is shown outlined, dated, as reported.

Decision
: Where the community's report and our measurement disagree, both are shown side by side; where we know nothing, the report is shown outlined, dated, as reported.

Why
: A disagreement is the most telling part of the comparison - the sensors one may be of our own making.

Rejected
: Hiding a report behind our measurement; filling unknowns as if measured.

Research
: wiki-against-our-checks


<a id="2026-11-11-telephony-checks"></a>
### 2026-11-11-telephony-checks

Date
: 2026-11-11

Brief
: Telephony is checked in three modes: automatic now (registration; a small download over mobile data), half-manual (the phone calls the author's other phone, the author confirms through the inbox), ...

Decision
: Telephony is checked in three modes: automatic now (registration; a small download over mobile data), half-manual (the phone calls the author's other phone, the author confirms through the inbox), and fully automatic later (a two-phone stand, or a number that answers with a tone). The number to call lives in a private file on the lab machine, never in a repository.

Why
: The author allowed data and calls to his other phone, and asked that the checks become part of the test suite so a stand can run them unattended.

Rejected
: Calls by hand without a check; keeping the number in the device manifest.

Research
: checking-calls-automatically


<a id="2026-11-17-the-lab-s-own-conveyor-retires"></a>
### 2026-11-17-the-lab-s-own-conveyor-retires

Date
: 2026-11-17

Brief
: surya-lab gives up its own conveyor scripts, devlab now doing their work for any phone: lib/phone.sh (devlab phone: the same script-on-stdin way, the USB address then the learned Wi-Fi one, now fro...

Decision
: surya-lab gives up its own conveyor scripts, devlab now doing their work for any phone: lib/phone.sh (devlab phone: the same script-on-stdin way, the USB address then the learned Wi-Fi one, now from device.toml, and held for each change), tests/run.sh with tests/automatic/checks.sh (the phone runs its own suite after every boot: lab-tools health/suite and tests/health here), tests/to-docs.sh (devlab gather, through tad - the Python dc.py it called is gone), flash/flash-dtb.sh (pointed at a flash.sh already gone; devlab flash --dtb). ui/switch.sh now reaches the phone through devlab.

Why
: One way to reach and test a phone, held and measured, instead of two that drift (device-template dt-surya-from-template). The reasons each script carried were read first: the full kernel log from the journal and BusyBox-safe awk live on in lab-tools health/suite/lib.sh; the checks not yet carried are on lab-tools backlog health-carry-old-checks.

Rejected
: Keeping the scripts as a fallback (a second way nobody runs drifts, as flash-dtb.sh had); moving them into the template (devlab already does each, for any phone).


<a id="2026-11-17-test-kernels-from-branches"></a>
### 2026-11-17-test-kernels-from-branches

Date
: 2026-11-17

Brief
: A test kernel that proves a part is built from pushed branches of linux-phone-oco/linux (a test branch merging the fix branches), never from a hand-edited tree. Hand-edited trees stay for one-off e...

Decision
: A test kernel that proves a part is built from pushed branches of linux-phone-oco/linux (a test branch merging the fix branches), never from a hand-edited tree. Hand-edited trees stay for one-off experiments (switches, traces), their changes kept as patches in surya-audio/patches; a finding becomes a commit before it is called proven.

Why
: On 2026-11-17 the WCD device tree on feat/surya-wcd937x-mic-headphone turned out never to have been the tree proven on the phone - wrong SoundWire controller addresses, a vote the DSP rejects, the reset's polarity - because the proven tree in surya-audio/kernel-rc3/src-wcd was edited by hand and never committed. The branch kernel built from PRs 3-5 then booted healthy with the codec.

Rejected
: Keeping the working tree that proved something as the reference: nothing reads it, it drifts from the branches, and what is sent upstream is not what was tested.

About
: audio-mic

Research
: microphone-codec-drops-off


<a id="2026-11-17-deep-sleep-way-back"></a>
### 2026-11-17-deep-sleep-way-back

Date
: 2026-11-17

Brief
: A suspend try's way back is the SoC watchdog kept armed through sleep (patched qcom_wdt), the RTC set first, and ramoops read back after; proven by a dry run that suspends nothing

Decision
: Before any further suspend: (1) set the RTC (hwclock -w -u); (2) load a qcom_wdt built from the kernel's own source with one change, keep_armed_in_suspend=1, so an armed watchdog is NOT stopped in late suspend; (3) arm it with a timeout longer than the sleep (sleep + 30 s at least) by BusyBox watchdog and kill that process hard, so nobody pets it: it bites if the phone does not come back, and a stuck phone resets itself, boots the stock kernel and is reachable again; the script stops it by the magic close the moment rtcwake returns; (4) the log: a marker to /dev/kmsg before the fuse and the ramoops console (read from /sys/fs/pstore by sleep/way-back.sh collect) show what the last seconds were. Done as sleep/way-back.sh (verbs check, rtc, load, fuse, defuse, collect, cycle; no verb prints usage; cycle refuses unless the way back is in place) and sleep/build-wdt.sh. The way back is proven by 'fuse' on the idle phone (nothing suspends) before the one measured cycle; if the phone does not come back from that by itself, no suspend is tried and the author is told.

Why
: The first timed s2idle hung with no log and no USB return and needed the author's hands. The stock watchdog is stopped by the driver in late suspend, so it could not have rescued that hang (it ends only a hang before the late phase); the patched module is the only way found that needs no kernel rebuild, no reboot to test and no hands, and a reboot or rmmod undoes it. A bite is a hardware reset and does not depend on USB, the RTC alarm or a CPU that is alive.

Rejected
: Stock watchdog alone: stopped in late suspend, covers only a hang before it. A timed reboot (rtcwake -m off/disk or a systemd timer): needs the RTC alarm or timers to fire out of the very state being tested, and a power-off wake is the bootloader's business on this phone. Keeping USB awake (devlab-usb-awake): it does not return a phone whose CPUs are stuck in s2idle, and the first hang showed no USB at all. Only a log that survives (pstore): it shows what happened but gives no way back, the author would still hold the power key. A rebuilt kernel with the patch built in: a long build and a boot-counted try for what a module loaded at run time does; kept as the upstream form (the parameter is a small patch for mainline) once the cycle is measured. Serial console: no serial pins open on surya.

About
: deep-sleep

Research
: 2026-11-17-surya-way-back-inventory


<a id="2026-11-17-serial-wakeup-off"></a>
### 2026-11-17-serial-wakeup-off

Date
: 2026-11-17

Brief
: Bluetooth stays up through suspend with the serial's power/wakeup off for the cycle; blocking, unbinding and a device-tree change rejected

Decision
: way-back.sh cycle SLEEP bt-on: unblock Bluetooth, write 'disabled' to /sys/bus/platform/devices/88c000.serial/power/wakeup before suspend, put the old value back after. Bluetooth cannot wake the phone for now (wanted later only for paired devices, with the sleep-wakes-for-calls work).

Why
: The wake that ended s2idle was the serial's dedicated RX wake irq 158, armed because that device's wakeup is on; the sysfs switch is the mainline way, reversible, needs no module build or reboot, and keeps hci0 and its firmware loaded (resume needs no re-setup). Result: 3 cycles woke by the RTC alarm, Bluetooth up after.

Rejected
: rfkill block bluetooth before suspend (the earlier way: the phone hung at suspend entry once, and Bluetooth is wanted up); unbinding hci_uart/btqca before suspend (loses hci0, reloads firmware at every resume, and a failed rebind could leave the UART dead); deleting the second interrupt in the device tree (a dtb rebuild and a reboot for what one sysfs write does, and it removes the paired-device wake for good); persisting the off state in a udev rule now (not until the sleep path is proven)

About
: deep-sleep

Research
: 2026-11-17-qca-uart-wake-across-suspend


<a id="2026-11-17-the-macro-hw-vote-release-stays-out-of-the-kept"></a>
### 2026-11-17-the-macro-hw-vote-release-stays-out-of-the-kept

Date
: 2026-11-17

Brief
: The macro hw-vote release stays out of the kept kernel: it did not move adsp, so it is a candidate patch, not a fix

Decision
: Keep the patch as research material only; the kept kernel and the dts stay as they are. Next measure the DSP side (what the ADSP firmware waits for: sensors PD, call audio, a vote from another subsystem) before touching more LPASS code.

Why
: Measured on the phone: cycle 15 bt-on on the try kernel gave adsp 0, cxsd 0, aosd 0 as on the kept one; sound checks still pass (35/0).

Rejected
: Landing it into the kept kernel as a fix: no measured effect and not yet explained why clk_summary still shows count 3. Switching rx/tx to the full PM clock framework conversion now: bigger change, same unproven effect.

About
: deep-sleep


<a id="2026-11-17-adsp-is-not-the-floor"></a>
### 2026-11-17-adsp-is-not-the-floor

Date
: 2026-11-17

Brief
: sleep-adsp-awake is not the blocker of CX/AOSS/DDR sleep: the weakest link moves to the Apps side (sleep-cluster-params first)

Decision
: No more LPASS or DSP-vote code for deep sleep now. The audio DSP's own qcom_stats counter stays a separate, smaller question (not known yet whether its firmware counts). The next try is the prepared cluster-parameters dtb (sleep-cluster-params) judged on a cycle, now possible because the wake is solved; after that the sleep set / the UARTs' CX votes.

Why
: A cycle with the audio DSP stopped, and one with adsp, cdsp and modem all stopped, still counted cxsd 0, aosd 0, ddr 0; the PSCI cluster state S2 was entered in the cycle.

Rejected
: Stopping the remoteproc for good (sound and calls need it); more macro-clock work (no effect measured twice); treating adsp count 0 as the cause (the counter may simply not be filled by this firmware: not known yet); a third DSP try (the logs show the DSP is not the cause).

About
: deep-sleep

Research
: 2026-11-17-adsp-stopped-cx-aosd-ddr-stay-0


<a id="2026-11-17-cluster-params-are-not-the-floor"></a>
### 2026-11-17-cluster-params-are-not-the-floor

Date
: 2026-11-17

Brief
: surya's cluster sleep parameters are not what blocks CX/AOSS/DDR sleep: the cluster enters 0x4100c244 and cxsd/aosd/ddr still read 0; the cause is unknown

Decision
: sleep-cluster-params waits on a deeper decision; no more cycles on this dtb until a candidate (SH0 owner, qcom_aoss knobs, XO/VRM, USB, display RSC) is chosen

Why
: 8 cycles with ftrace: cluster S2 used, CX/MX 0, sleep set clean except SH0 x=1 y=3, counters 0

Rejected
: More cycles on the same dtb: they repeat the same zeros

About
: deep-sleep

Research
: 2026-11-17-cluster-params-clean-yet-no-collapse


<a id="2026-11-17-floor-research-path"></a>
### 2026-11-17-floor-research-path

Date
: 2026-11-17

Brief
: Way to the floor: subtract holders one at a time, DSPs-never-started and a clock/cmdline read first; not more cluster or DSP code, not S2RAM

Decision
: Chosen vector: measured subtraction on the existing s2idle, ranked by evidence. Order: (1) floor-read-holders (read only: cmdline, clk, regulator, icc, genpd, cpuidle); (2) floor-dsps-never-started (module_blacklist=qcom_q6v5_pas); (3) floor-no-ignore-unused if the cmdline has it; then one subtraction per cycle: WLAN, UDC, the SH0 owner, aoss knobs; a late-suspend dump kernel only if still open. Each is one change judged by way-back.sh cycle 15 bt-on and the soc-sleeps check (the failing test: it fails after a suspend with cxsd and aosd 0, and passes only at the floor). health-soc-sleeps-ddr widens the check to ddr and the rung. The decisions adsp-is-not-the-floor and cluster-params-are-not-the-floor stand for what they measured, but adsp-is-not-the-floor rested on stopped DSPs, not never-started ones; floor-dsps-never-started settles that.

Why
: Others reach the floor on mainline s2idle only by removing holders one by one (X1E, QCS8550) or fail on named clock votes (sm8250); surya's cluster state equals downstream's and apps_rsc equals sc7180's, so no system mode is missing. The counters are valid but name no client on this layout, so subtraction is the only instrument; the biggest unknowns (kernel cmdline, clk holders, latched DSP votes) are read-only or one cmdline away.

Rejected
: Another cluster-state value (state taken equals downstream/sm8150; 8 cycles repeat zeros); PSCI SYSTEM_SUSPEND / s2ram (firmware does not offer it, kernel series NACKed); smp2p sleepstate port (not in mainline for this SoC, weakest evidence, large work); more LPASS macro clock work (no effect twice); treating the counters as broken before standby current says so (kept as hypothesis 6 / sleep-standby-current); a downstream-style lpm-levels port (the flush mainline does matches).

About
: deep-sleep

Research
: 2026-11-17-floor-research


<a id="2026-11-17-sh0-owner-by-tag"></a>
### 2026-11-17-sh0-owner-by-tag

Date
: 2026-11-17

Brief
: SH0 sleep vote: remove the console UART's (then the QUP) ALWAYS tags in a one-shot dtb; QMP is read-only first and off the path

Decision
: Chosen vector: subtract the SH0 sleep vote at its source, in the device tree. Step 1 (read only): at late suspend list which interconnect paths through qns_llcc/SH0 carry a SLEEP-bucket vote. Step 2: one-shot dtb with uart8's (debug UART) interconnect tags set ACTIVE_ONLY, console moved or the UART unbound, then cycle 15 bt-on: judged by the sleep-set flush (SH0 gone) and soc-sleeps. Step 3, only if SH0 stays: the other QUP/crypto TAG_ALWAYS nodes one at a time. If SH0 goes to zero and the counters still read 0, SH0 is cleared as a holder and the next suspects are hypotheses 2/3/6 (clocks, UFS/GDSCs, counter validity; sleep-standby-current). QMP no-ack: read-only discriminators, no change to the AOP path.

Why
: SH0 is the keepalive BCM of LLCC on sdm845, sm8150, sc7180 and sm7150 alike (bcm-voter forces it only in AMC/WAKE), so the sleep-set x=1,y=3 is a consumer's TAG_ALWAYS vote through qns_llcc, visible and removable in the device tree; uart8 (debug UART, avg 1 peak 1 across suspend) is the recorded candidate. It is the only non-zero sleep entry and one dtb away, while the QMP no-ack has no cheap explanation and serves only a low-ranked hypothesis. Whether SH0 blocks aosd is not known yet; the test settles it by the counters.

Rejected
: Fixing QMP first (the knobs only test hypothesis 5, unlikely; wiring equals sm8150, nothing points at the cause; kept as a read-only item). A late-suspend dump kernel first (a build and install for what one dtb answers; kept waiting). Zeroing SH0 by a driver patch or keepalive=false (it is by-design on all siblings and hides the consumer; the DT tag is the honest change and the one that could go upstream as a correction). Treating SH0 as a firmware latch (the sleep bucket is built only from consumer tags). Reading the Aspire 1 sleep set as proof SH0 is harmless (not measured by anyone).

About
: deep-sleep

Research
: 2026-11-17-sh0-and-aop-research


<a id="2026-11-17-floor-read-the-entry"></a>
### 2026-11-17-floor-read-the-entry

Date
: 2026-11-17

Brief
: Floor: read the suspend entry (RSC flush, last-CPU state, interrupt rate) before any more subtraction; SH0 owner-hunt paused

Decision
: Read the entry before subtracting anything more. Two phone items, both read-only on the kernel (tracefs, procfs, debugfs; one 15 s cycle via way-back.sh cycle 15 bt-on with the watchdog armed): (1) floor-entry-trace: the rpmh sleep-set writes of the last CPU, the last CPU's idle state, per-CPU cpuidle and cluster genpd deltas, the interrupt delta, wakeup_sources, and every qcom_stats node before and after; (2) floor-irq-quiet: if the interrupts are not quiet, name the top sources and silence them one at a time (the pattern that fixed the same symptom on the Odin 2). Counters are treated as valid; SH0 is treated as one unexplained entry, not the blocker, and its owner-hunt (floor-sh0-owner, floor-sh0-qup-tags) pauses until the trace says whether the flush is what the AOP sees. A build item makes the interrupt check a suite test. Standby current stays the arbiter of last resort for counter validity.

Why
: The counter files exist because their names were read from the RAM, ddr_stats passed its key and moves; the awake icc read that pointed at SH0 is not the state at the flush (USB's 240000 is dropped by dwc3_qcom_suspend, the large peaks are tag 3); and every subtraction so far (DSPs, WLAN, USB, uart8) changed nothing while the three facts that decide whether the SoC can sleep at all - flush, last-CPU state, wake rate - were never read. The closest measured sibling (Odin 2) was held by an IRQ storm through a suspend that reported success. Reading is cheaper and safer than another one-shot dtb.

Rejected
: More owner-hunting for SH0 by tag or by unbinding drivers (three tries, no effect, and a BT-blocked cycle resets the phone); the debug late-suspend kernel first (a build, when tracefs gives the same facts without one); calling the counters broken (their names and ddr rows read fine); porting downstream lpm-levels or smp2p sleepstate (already rejected, no new evidence); the rpmh timeout debug series with cmd_db name lookup (unmerged, useful later to name holders once something is held); dwc3 skip-phy-init quirk (host-mode PHY refcount on the Odin 2; surya is a gadget and the UDC-unbound cycle changed nothing).

About
: deep-sleep

Research
: 2026-11-17-floor-research-validity


<a id="2026-11-17-standby-current-is-the-arbiter"></a>
### 2026-11-17-standby-current-is-the-arbiter

Date
: 2026-11-17

Brief
: Standby current in a real s2idle cycle is the arbiter of deep sleep; the counters and the AOP's view are clues, regulators and wakeups are the hunt

Decision
: The floor is judged by battery-only average current across a suspended cycle (charge_counter delta over the time, screen off, modem on), the line to match being 9 mA until Android on surya is measured. Next phone steps in order, each read-only or one change per cycle: (1) read every power-domain idle_states row and regulator_summary users before and after one cycle; (2) allow USB runtime PM (power/control auto on the PHY and controller) and read again; (3) the standby-current cycle itself. The AOP view is not chased further: the flush is sound and has no Linux-side reader.

Why
: The entry is in order (flush, deepest cluster state, quiet IRQs). The closest peer (pmaports#4846) shows counters can read poorly while holders are fixed one by one with no current change, and that regulators and USB, not the AOP, were what moved the draw; a measured 9 mA Droidian figure on the same generation gives a line. Only current is independent of the doubts about the counters.

Rejected
: Reading the AOP's log or message RAM beyond the stats (no mainline reader; downstream-only); more tracing of the flush (done: floor-entry-trace); S2RAM (rejected by floor-research-path); measuring Android by flashing surya now (changes the phone, not research's, and the miatoll figure gives a line meanwhile); treating aosd/cxsd counts as the only pass (peers show they can stay 0 while the draw is dominated by rails)

About
: deep-sleep

Research
: 2026-11-17-floor-aop-view-and-standby


<a id="2026-11-17-standby-drain-test"></a>
### 2026-11-17-standby-drain-test

Date
: 2026-11-17

Brief
: Standby drain becomes the test standby-current: median of 3 runs of >=60 min, scored from the charge counter, witness unplugs

Decision
: Entered as a test with a witness step (the author unplugs USB), threshold 15 mA, scored as mean current from the charge_counter delta over the window (current_now only a cross-check), at least 60 min measured after a 10 min settle, Wi-Fi on, Bluetooth on and off as separate runs, screen off, samples every 30-60 s, charging samples discarded, invalid runs kept as invalid. The one-off run now prepared is the first such run (Bluetooth on).

Why
: Made repeatable so every kernel change is scored the same way; the charge counter avoids the wake-sample bias; see research standby-drain-as-a-repeatable-test.

Rejected
: A single 10 minute measurement (counter too coarse); scoring by battery percentage (least trustworthy); a name 'suitcase test' as a standard (none exists); Android's number as a gate now (not known yet).

About
: deep-sleep

Research
: standby-drain-as-a-repeatable-test


<a id="2026-11-17-sensors-registry-kept-current"></a>
### 2026-11-17-sensors-registry-kept-current

Date
: 2026-11-17

Brief
: The sensors on surya come through the stack postmarketOS already ships - hexagonrpcd's sensors helper, libssc and iio-sensor-proxy - with the firmware's own pre-parsed registry kept current so the ...

Decision
: The sensors on surya come through the stack postmarketOS already ships - hexagonrpcd's sensors helper, libssc and iio-sensor-proxy - with the firmware's own pre-parsed registry kept current so the audio DSP never needs to write it: the 46 sensor configs given Android's fixed mtime (1230768000) so they match the registry's record, sensorspd alone unmasked (rootpd stays masked). First a bounded probe on the kept kernel; then it made lasting in the device manifest and offered upstream (firmware-xiaomi-surya, pmaports, a word on hexagonrpc #19/#29); then the helper across suspend, tied to deep sleep's sleep-fastrpc-helpers; then proximity blanking the screen in a call. If the probe still sees the DSP write, the fallback is write support in hexagonrpcd (sensors-registry-writes). Proven by the suite: motion-and-light and proximity-reads, with no-processor-crashes and the microphone and call checks unchanged in the same boot.

Why
: The crash is explained by two conditions the trials of 2026-11-09 never met together - every config looks changed to the DSP (real mtimes against the registry's 1230768000) and the version marker is unreachable - and the first of them is settled with no code: a touch of 46 files and one service unmasked, undone by masking it again. The registry already holds the light and proximity sensor, so neither writes nor the panel property are needed if nothing is re-parsed. It disturbs the DSP that carries the microphones and calls only for the length of a probe whose fallback is the mask that holds today, and every step is proven by the same boot's audio checks. What it yields - configs at the vendor mtime - is a packaging fix every SM7150 phone with these firmware packages can take (davinci's loop looks the same), where write support is days of work on a daemon whose maintainers have not settled where writes go. Reckoned: the probe 1-2 agent-hours; lasting 1-2; across suspend 2-4; proximity in calls 3-6; the fallback, if needed, 8-16. Research: sensors-registry-rebuild, sensors-hardware-surya, sensors-family-state, sensors-across-suspend.

Rejected
: Write support in hexagonrpcd first (#27, a -S state dir, the 700-line #29 patch): days, our own build of a daemon upstream has not decided on, and on X1E it stopped the crash yet found no sensors; kept as the fallback, not the first step. Serving the phone's real persist registry (!8203, the 2026-11-09 real trial): without the marker served it changed nothing here, and serving it needs the same hexagonrpcd change; closed upstream. Linux drivers for the chips on the sensor core's buses: the DSP owns those buses and would fight for them (X1E), stk3a5x has no mainline driver, and it costs power. Android's sensor stack through Halium: the vendor's 4.14 kernel, nothing upstream, the mainline work abandoned. Leaving the sensors masked and faking proximity with the touchscreen: no light, no rotation, no real proximity - the author ranked the sensor hub second.

About
: sensors

Research
: sensors-registry-rebuild


<a id="2026-11-17-microphones-analog-wcd-path"></a>
### 2026-11-17-microphones-analog-wcd-path

Date
: 2026-11-17

Brief
: surya's microphones are made to work as the analog mics they are: AMIC1 (bottom) and AMIC3 (top) on the WCD9375's ADC1 and ADC2 (ADC2 MUX at INP3), over the TX SoundWire bus (capture on <&swr2 1>, ...

Decision
: surya's microphones are made to work as the analog mics they are: AMIC1 (bottom) and AMIC3 (top) on the WCD9375's ADC1 and ADC2 (ADC2 MUX at INP3), over the TX SoundWire bus (capture on <&swr2 1>, ADC2 on its own master port 3 by qcom,tx-port-mapping <2 3 4 5>), the TX macro's decimators and the DSP's TX_CODEC_DMA_TX_3 - the path pulpoff/linux-surya and sm7150-mainline PR 60 use, and the one bring-up proved on 2026-11-17 (run 20261117-044744: mic-hears-speaker and mic-top-hears-speaker pass on the kept kernel 7.1.0-sm7150-mic+). What is left, in order: capture through the sound server by a UCM profile (mic-ucm-capture, first: the biggest unknown left for anyone using the phone, since every check so far sets the mixer by hand), the microphones held across boots and out of the known gaps (mic-held), the fixes upstream by joining PR 60 (mic-upstream), the DMIC experiment kept out (mic-dmic-dropped), and the call uplink with the calls feature (calls-audio-q6voice).

Why
: Measured, not inferred: both built-in mics hear a quiet tone 45-67 dB above their noise on this phone. An independent mainline tree on the same phone records both mics and carries calls this way and names the DMIC pins unconnected; the DMIC reading came from Qualcomm's reference board. What is left is configuration and carrying it upstream, each step proven by a check on the phone; no reverse engineering is needed. Research: microphones-are-analog, mic-zeros-meant-no-input, bolero-v1-capture-family (microphones-are-analog and bolero-v1-capture-family stay in linux-phone-oco/docs).

Rejected
: DMICs through the TX decimators with the VA block's clocks (the vendor's va-without-decimation model, bring-up's lead until 05:00 on 2026-11-17): surya has no digital mics - the routes are the QRD board's and the pins are unconnected; the model stays recorded (bolero-v1-capture-family) for siblings that have DMICs. The VA macro's own path (VA_CODEC_DMA_TX_0): this ADSP rejects the port (0xb021, error 3), nobody streams it on SM6150/SM7150, and there is nothing for it to record. pulpoff/linux-surya as surya's kernel: it works, but it is 7.2.15 (end of life), squashed into one commit and packaged for Debian, while the conveyor builds tested branches of linux-phone-oco/linux toward sm7150-mainline - we take its findings with credit, not its tree. Driving LPASS codec DMA from Linux without the ADSP (lpass-cpu, as ADSP-less Chromebooks do): unnecessary and a large, risky driver. A surya capture series of our own for upstream: davinci's PR 60 already carries three of the four fixes; a parallel series would split the review.

About
: audio-mic

Research
: mic-zeros-meant-no-input


<a id="2026-11-17-r3-waits-on-the-bluetooth-choice"></a>
### 2026-11-17-r3-waits-on-the-bluetooth-choice

Date
: 2026-11-17

Brief
: r3 does not start until the lane coordinator picks how the run treats Bluetooth; r2's samples are not scored

Decision
: r2 is closed unscored. r3 (a run that needs the author to unplug again) is not armed yet: the run must survive Bluetooth's failure, and that has three ways, a turning point sent to the surya coordinator: (a) bt-on as now, but the loop stops itself and writes BAD when a cycle sleeps 0 s twice in a row or hci0 reports a hardware error, so it ends with an honest 'not measured' instead of a reset; (b) Bluetooth rfkill-blocked for the run (it hung the phone hard in cycle 15 with BT blocked, research 2026-11-17-surya-s2idle-bt-blocked-hang, so only with the watchdog fuse and the UART wake irq handled); (c) the QCA UART irq 157 quieted first (research 2026-11-17-qca-uart-wake-across-suspend: the serial's power/wakeup switch).

Why
: The cause is in the run's own design, not the phone: a stalled cycle past the 30 s fuse resets it, so any r3 on the same script meets the same end once BT fails, and each try costs the author an unplugging.

Rejected
: Re-arm r3 unchanged: the same stall resets it again and costs the author's hands. A longer fuse: the qcom watchdog counts 32 s at most.

About
: deep-sleep

Research
: 2026-11-17-r2-reboot-was-the-fuse


<a id="2026-11-17-r3-stops-itself-when-bluetooth-fails"></a>
### 2026-11-17-r3-stops-itself-when-bluetooth-fails

Date
: 2026-11-17

Brief
: r3 runs with Bluetooth on but ends itself, unscored, before any cycle after a Bluetooth failure or 4 non-sleeping cycles

Decision
: Option (a) of 2026-11-17-r3-waits-on-the-bluetooth-choice, taken on the coordinator's order to make r3 safe: standby-run.sh counts hci hardware error / irq 157 nobody cared / freeze refused in dmesg and, once the count rises, or after 4 cycles in a row that slept 0 s, writes STOPPED and ends without another cycle (no fuse can fire then); a run without DONE and a full measure phase is never scored. r1 marked INVALID, r2 UNSCORED on the phone. The first cycle that stalls can still reset the phone; then the run is unscored and the boot journal says so.

Why
: Bluetooth blocked hangs the phone hard (research 2026-11-17-surya-s2idle-bt-blocked-hang) and irq 157 quieting is untried; (a) changes only the run and keeps the phone as stock.

Rejected
: (b) BT blocked: hung hard before. (c) quieting irq 157 first: a driver/dt change no research decided.

About
: deep-sleep

Research
: 2026-11-17-r2-reboot-was-the-fuse


<a id="2026-11-17-r3-bluetooth-on-aborts-partial"></a>
### 2026-11-17-r3-bluetooth-on-aborts-partial

Date
: 2026-11-17

Brief
: r3: Bluetooth stays on; the loop aborts itself 'aborted, partial' on a Bluetooth failure or 4 non-sleeping cycles; irq 157 quieting queued after

Decision
: Coordinator's choice (a) taken (supersedes 2026-11-17-r3-waits-on-the-bluetooth-choice). The abort is on 4 zero-sleep cycles in a row, not 2: 24 of r2's 47 cycles slept 0 s with Bluetooth healthy, so 2 would abort on noise. The abort writes STOPPED 'aborted, partial'; samples before it with charger_online 0 still count. No cycle starts after a Bluetooth failure, so the 30 s fuse cannot meet the retry loop; only the first stalled cycle can still reset the phone. (c) is backlog sleep-irq157-quiet, after r3.

Why
: Same evidence as the research; the zero-sleep rate is r2's cycles.log.

Rejected
: 2 zero-sleep cycles (noise); BT blocked (hung hard).

About
: deep-sleep

Research
: 2026-11-17-r2-reboot-was-the-fuse


<a id="2026-11-17-r4-quiets-irq-157-and-stops-bluetooth-retries"></a>
### 2026-11-17-r4-quiets-irq-157-and-stops-bluetooth-retries

Date
: 2026-11-17

Brief
: r4 must outlast the irq 157 storm: boot once with noirqdebug so irq 157 is never auto-disabled, and end the run if hci0 fails, leaving no retry loop behind

Decision
: r4 repeats r3 (Bluetooth on, 75 min, waits for unplug) with two changes: (1) a once-tried boot with noirqdebug on the cmdline (boot-counted, falls back by itself) so the kernel does not disable IRQ 157 after 'nobody cared' and BT does not die at ~65 min; (2) on any Bluetooth failure r4 ends scored as partial AND stops bluetooth.service / blocks hci0 with the phone awake and plugged-in-agnostic so the QCA retry loop (which preceded a reset) is not left running. Needs the author to unplug again. Lane coordinator to confirm (1) is a kernel-cmdline change.

Why
: r3 ran 63 min clean and died exactly when 'irq 157: nobody cared' disabled the Bluetooth UART line (research 2026-11-17-r3-partial-and-the-reset-after); the retry loop that followed ended in a reset.

Rejected
: Bluetooth blocked or unbound: hangs s2idle hard (earlier research). Treating the 63-min partial as the score: below the 75 min asked, and 31 mA median is not Android-comparable. Assuming the fuse caused the reset: the journal has no sign of it.

About
: deep-sleep

Research
: 2026-11-17-r3-partial-and-the-reset-after


<a id="2026-11-17-sensors-install-by-script-not-by-flash"></a>
### 2026-11-17-sensors-install-by-script-not-by-flash

Date
: 2026-11-17

Brief
: The lasting sensors helper is a lab script run on the phone (build + install), the stock mask stays in device.toml until it has run

Decision
: lab/build-hexagonrpcd-sns.sh builds the patched daemon on the lab; lab/sensors-install.sh installs it on the phone. device.toml keeps sensorspd masked (a fresh flash has no patched daemon: the stock one would crash-loop the audio DSP); the health gap 'sensors' is removed because the suite now passes it.

Why
: Three boots with 0 crashes (research 2026-11-17-sensors-lasting-install-three-boots).

Rejected
: A binary committed to the repo: 0.7 MB of build output. Unmasking in device.toml: breaks a fresh flash. A package: no pmaports route yet (sensors-upstream).

About
: sensors-without-crash

Research
: 2026-11-17-sensors-lasting-install-three-boots


<a id="2026-11-18-bt-suspend-way"></a>
### 2026-11-18-bt-suspend-way

Date
: 2026-11-18

Brief
: Bluetooth stays on through s2idle: measure first, then the mainline CTS bias, then a serdev unbind hook as the fallback, and a suspend gate for the wedge; never rfkill block

Decision
: The way, in this order, each step one phone item measured on way-back.sh cycles with the watchdog armed and the serial's wakeup switch left ON (production state): (1) bt-trace-cycles: 20 cycles of 15 s and 3 of 120 s with dyndbg on hci_qca and trace_geni_serial_irq, to read whether the irq 157 storm comes before or after the controller crash; (2) bt-sleep-cts-pulldown: a one-shot dtb with CTS pull-down in qup-uart3-sleep like sc7180-trogdor, the same cycles; (3) if (1) or (2) still lose the controller: bt-unbind-hook, a sleep hook that unbinds only 88c000.serial:0 from hci_uart_qca before suspend and binds it after (SteamOS 2845's workaround), the same cycles plus a BT audio reconnect; (4) bt-suspend-gate, always: sxmo's autosleep does not call rtcwake while hci0 is not UP or an rfkill is in D state, so the r4 wedge cannot recur whatever the controller does. Proof: tests/health/base/bt-suspend.sh passes after the cycles (no storm, no crash lines, hci0 up, no stuck rfkill, wakeup on).

Why
: Surya's device tree already equals the one mainline phone-class wiring that sleeps (sc7180-trogdor) except CTS bias, so a device-tree rewrite or a driver patch would be a guess; the failures are a 200 ms sleep wait that times out and a level irq that storms once the port is suspended, whose order nothing has measured; the r4 wedge was sxmo's suspend loop on a controller in SSR, which a gate removes independently; the only user-space remedies others report are power off or a serdev unbind.

Rejected
: rfkill block or hci down before sleep: BT blocked hung suspend entry hard twice and its mutex wedged r4; noirqdebug or disabling irq 157: hides the storm, r4 showed it did not stop it; keeping the serial's wakeup off as the product: it is the test switch, RX wake is the design; BT permanently off in standby (bluetoothctl power off): drops BT peripherals, kept only as the last fallback; patching hci_qca timeouts first: upstream-shaped but needs the cause measured, queued after step 1.

About
: deep-sleep

Research
: 2026-11-18-bt-suspend-how-it-stands


<a id="2026-11-18-resume-stall-way"></a>
### 2026-11-18-resume-stall-way

Date
: 2026-11-18

Brief
: A stalled resume gets a way back by sysctl (panic_on_rcu_stall, panic=5, ramoops) first; the cause is shut out by stopping the ADSP's clients across a suspend; the PMIC watchdog covers a total hang

Decision
: Three layers. (1) WAY BACK, no kernel change: kernel.panic_on_rcu_stall=1 and kernel.panic=5 (sysctl.d on the phone), so a stalled CPU1 ends in a panic that ramoops keeps and a reboot in about 30 s; proven by an ATTENDED repro (way-back.sh cycle 15 probe without stop-sensors, the known ADSP-crash cycle) reading back the pstore dmesg: the stall's stack at last. (2) CAUSE SHUT OUT: a suspend never leaves the ADSP a client that crashes it: stop sensorspd and the other FastRPC helpers before, start after (measured 3 of 3 cycles, no crash); the sleep hook must also restart them after a real systemctl suspend. If the repro in (1) shows CPU1 on an LPASS access, also stop the audio stack (card, then macros) before the sleep. (3) TOTAL HANG: the PMIC watchdog (surya-kernel-pmic-wdt, surya-pmic-wdt-proof) stays queued, after (1) is read.

Why
: Research 2026-11-18-resume-stall-how-it-stands: the console shows the order ADSP crash (sensor_process) -> wcd9370 -16 flood -> stuck CPU1; the kernel's own RCU detector fired 22 s after the SoC bark while the console lived 4+ min, so a panic on that signal is within reach with sysctl only, the cheapest certain progress, and it also yields the stack nobody has. The cause (sensorspd attached) is already measured away. Cost: about 2 agent-hours plus one attended cycle.

Rejected
: Pretimeout panic governor: needs CONFIG_WATCHDOG_PRETIMEOUT_GOV (not set), a kernel build, for what panic_on_rcu_stall does today; kept as a later hardening. Fix the wcd9370/soundwire resume in the kernel first: the -16 is a symptom of the ADSP's recovery, mainline has no handling and no peer reports it; a large upstream piece with the cause unread. Pseudo-NMI backtrace kernel: would show CPU1 but is a kernel change for one fact the panic path may give free. qcom_wdt bite as the way back: it did not come with the system half alive (try 4, this one). Unbinding the codec around each suspend alone: leaves the ADSP crash, which still hurts sensors.

About
: deep-sleep

Research
: 2026-11-18-resume-stall-how-it-stands

Amends
: 2026-11-17-deep-sleep-way-back

Tracked by
: resume-stall-way-back


<a id="2026-11-19-attended-only-when-one-command-away"></a>
### 2026-11-19-attended-only-when-one-command-away

Date
: 2026-11-19

Brief
: Ask the author to attend only when the whole attended sequence is one command away and was tested without him first

Decision
: A session that needs the author (hands or eyes) is written as one Rust program run with one command, with its checks, stops, on-screen prompts and the way-back rule; it is dry-run and every safe unattended piece is run for real on the device before he is asked. surya's is surya-attended-one-command. The entry file reads like a checklist: one plainly named call per step (boot_pmicwdt_kernel, read_probe, ask_author, bite, wait_for_restart), each a Result that stops the run, the whole procedure in one screen; plumbing, parsing and retries live in helper modules or lpoco's shared runner.

Why
: The author, 2026-11-19, verbatim: 'please, ask me to attent only when everything is preped 1 launch sequence away with test sequences being prepered as rust-script or something and they test them before asking me to attend'. The attended window opened at 12:15 had no ready program: the keeper skipped the item three times. Added the same day, verbatim: 'make sure the rust program reads cleanly and simply on the top entry file level, like any other simple scripted procedure would read'.

Rejected
: Keeping a keeper waiting for relayed per-step go messages (what we had): the author waits at the phone while sessions message each other, capped; shell sequences: practice 21. An entry file with the logic inline: unreadable to the author.

About
: deep-sleep

Scope
: surya lane: coordinator, keeper, builder; every attended session

Tracked by
: surya-attended-one-command


<a id="2026-11-19-hang-trace-host-first"></a>
### 2026-11-19-hang-trace-host-first

Date
: 2026-11-19

Brief
: Trace a freeze from the host first (USB timeline, PMIC reset reason), bound the reboot, and give a try kernel ESP breadcrumbs from second one; no debug-shell, no serial yet

Decision
: The next calls4 try gets four small things, in this order: (1) the host's own USB timeline printed when no new boot answers (surya-host-usb-timeline); (2) the PMIC's last reset reason in every boot's report (surya-pon-reason-every-boot); (3) a bounded reboot on the kept kernel, RebootWatchdogSec=20s, proven by 20 reboots (surya-reboot-watchdog-bound), and if a freeze still needs a power cycle, the PMIC watchdog kernel (surya-kernel-pmic-wdt) is the way; (4) breadcrumbs from the try's own initramfs hook to the ESP from its first second (surya-try-heartbeat-to-esp), for a hang inside a try kernel. calls4 is retried only with (1) and (2) in place. The calls4 'hang' itself is not a calls4 fault: it was the reboot out of calls+.

Why
: Measured: the host's USB log shows the phone frozen and connected for 15 min after calls+ stopped clean, and the boot counter shows calls4 was counted once (the cold boot), so calls4 never ran on the frozen boot; nothing an initramfs hook or a try-kernel console carries could have seen it. The host timeline and the PMIC reason need no phone change and answer 'frozen or looping, and what reset it'. The ESP is the one store that survives a power cycle on its own.

Rejected
: pmos.debug-shell: halts the boot for a person, never unattended (lane rule). Serial console / earlycon on uart8: needs a cable and breakout nobody owns (tad q hardware is empty); queue it only if (1)-(4) leave a hang unexplained. USB ACM serial gadget from the initramfs: needs the debug-shell hook and the freeze happened with no initramfs running. Relying on ramoops alone: needs a DRAM-keeping reset; the freeze produced none, and the saved console ends 142 s into the boot, long before the reboot. Retrying calls4 first 'to see if it repeats': costs the author a power cycle each time and teaches nothing without the host timeline. Blaming calls4's image: no evidence, it booted healthy twice.

About
: deep-sleep

Research
: 2026-11-19-calls4-hang-was-the-reboot-out-of-calls-plus

Tracked by
: surya-host-usb-timeline


<a id="2026-12-23-surya-takes-rmtfs-from-testing"></a>
### 2026-12-23-surya-takes-rmtfs-from-testing

Date
: 2026-12-23

Brief
: Surya's Debian root takes rmtfs 1.3-1 from testing, as a fourth named package: it is the version its modem was measured with

Decision
: rmtfs 1.3-1 from testing joins tqftpserv, iio-sensor-proxy and libssc2; everything else stays trixie's.

Why
: The kept image carries rmtfs 1.3 and surya's modem was measured on that image; walleye's modem runs rmtfs v1.3 too, with its own fsg_oem patch (its coordinator, 2026-12-23). trixie's 1.1-4 has run on neither phone. 1.3-1's dependencies are met by trixie at snapshot 20261218T000000Z. A modem fault on Debian is then not also a change of version.

Rejected
: 1.1-4 because it is stable's: the plan said it fits, on no run. All modem packages from testing: nothing shows qrtr-tools 1.1 to be a problem.

About
: surya-debian-packages-and-files

Research
: surya-debian-pieces-fit

Scope
: xiaomi-surya

Tracked by
: surya-osfact-parts


<a id="2026-12-23-surya-first-start-comes-back"></a>
### 2026-12-23-surya-first-start-comes-back

Date
: 2026-12-23

Brief
: No separate start of the kept image: surya's small image asks whether it starts from memory, comes back as walleye's does, and a refusal writes boot only

Decision
: Step 8 ends with the read-off, done 2026-12-23. The separate start of the kept U-Boot image from memory is dropped. Whether surya's bootloader starts from memory is learned from surya's own small image, the first half of step 9. How that start comes back is procedures/first-start-from-memory.md: walleye's lease, petter, hard limit, clean restart and bounded waits taken over; panic on a stalled processor added; the landing place is the old system on the storage in place of a second slot. If the bootloader refuses, only boot is written, never userdata: the plan had the wipe come first there.

Why
: The author, 2026-12-23, on the start of the kept image: "do we really need it ? we already have experience of safe reboots from our walleye work". A yes would have been weak: the image equals the stored one, so a silent fall to the storage looks the same. The small image is ours and says so when it answers. Writing boot alone can be undone from the kept U-Boot image and leaves the old system whole; the wipe cannot.

Rejected
: Running the start of the kept image again (its answer decides nothing the small image does not decide better). The wipe before a first start, as the plan said for a refusal: it gives up the old system to learn whether Linux starts. The PMIC watchdog in the first image: on walleye its bite was a power-off that needed hands. Trusting the processor's watchdog alone: in surya's half-alive hang it warned and did not reset.

About
: surya-bare-root-first-boot

Scope
: xiaomi-surya

Tracked by
: surya-bare-root-first-boot


<a id="2026-12-23-surya-old-system-gets-no-more-work"></a>
### 2026-12-23-surya-old-system-gets-no-more-work

Date
: 2026-12-23

Brief
: The old Nura system gets no more experiments: its questions are asked again on Debian, one item each; its tools and items go, only its way back stays until the wipe

Decision
: Nothing more is tried on the old system. An open item that was one experiment on it is dropped with its reason; the question behind it is kept once, for Debian: surya-sleep-on-debian, surya-sleep-is-safe-on-debian, surya-shutdown-hang-pr66 (the frozen restart), surya-kernel-pmic-wdt. What only served the old system goes from the repository, with what replaces it or why nothing does. Kept until the wipe: the way back and its images, the read-off, and what reading or reflashing the old system needs. Kept for good: research, test runs and session logs, as history.

Why
: The author, 2026-12-23: 'have they reviewed and cleaned up surya repo from all previous irrelevant files and systems, and are they now using latest flows that were discovered through walleye ?' Half was: the new half follows walleye's flows, the old half was never cleaned as a whole. About forty of sixty open items were steps of November's hunts on the old system, most without a rank, and hid what is next. A result on the old system would have to be measured again on Debian anyway.

Rejected
: Archiving the old files in a folder: git keeps them, and a folder is read as work. Keeping the old items unranked: they came first in the queue. Dropping the questions with the experiments: deep sleep, the frozen restart and Bluetooth in sleep are the chip's, not the system's. Finishing the November hunts first on the old system: it goes.

About
: surya-bare-root-default

Scope
: xiaomi-surya


<a id="2026-12-23-surya-runs-its-own-phone-steps"></a>
### 2026-12-23-surya-runs-its-own-phone-steps

Date
: 2026-12-23

Brief
: A keeper runs surya's phone steps under the lease and a go, as walleye's does; no program asks a person; the author gives the go for writes, his hands, eyes and ears

Decision
: Surya's phone runs are the lane's own, as walleye's are: a keeper runs the program under the phone's lease, on a go that names the image by sha256, with measured conditions and lettered outcomes. No program of surya's asks a person anything: where one would have asked for a key, it waits its bound, says what it saw, and ends with that as its outcome. A hang that nothing catches is an outcome too: the keeper stops, leaves the phone alone and says so; the author is then asked for one key press, when it suits him, and nobody waits beside the phone. This holds for the Debian root from memory and everything after it. The author's stay: the go before anything is written to the phone; what only hands can do (a card, a cable, a key when all else failed); what only eyes or ears can judge.

Why
: The author, 2026-12-23: "how did you came up to such solution where i want to run any of such commands when walleye lane works autonomosly and doesnt ask me to run commands for these ?" It was carried from the plan's line "a person holds the power key", written when nothing brought surya back by itself, into the program and the item, and nobody asked again after the petter, the lease and the bounds were there. Nothing is written by a start from memory, and the old system is what every restart lands on.

Rejected
: The author at the lab machine for the first start: it costs his time for what a bound measures. Waiting with the first start until the old system is known to reach the bootloader by command: surya is in fastboot now, which is all the first start needs. Asking him to stand by for a hang: it is one key press later, if at all.

About
: surya-small-image-started

Scope
: xiaomi-surya

Tracked by
: surya-small-image-started


<a id="2026-12-24-surya-fastboot-writes-by-the-way-back"></a>
### 2026-12-24-surya-fastboot-writes-by-the-way-back

Date
: 2026-12-24

Brief
: surya: fastboot writes nothing but boot and userdata, only by the way back's two writing stages, only once our own write has begun, on the lane coordinator's go

Decision
: fastboot writes nothing on surya except by the stages put-back-boot and put-back-boot-and-userdata of procedures/way-back-to-the-kept-image.rs, to boot and userdata; only from the moment our own write has begun, on the lane coordinator's go. It opens nothing before the gate of quality. No switch in the code holds it: [fastboot] writes stays absent.

Why
: surya's lane coordinator, 2026-12-24. The way back has to work on the day something went wrong: a code switch forgotten that day would block it. The program itself refuses both writes while the old system answers or no log of our write says userdata was cleared.

Rejected
: Turning [fastboot] writes on in device.toml before the gate (it would also open lpoco lab flash); a code switch read by the program (forgotten on the day, it blocks the way back).

Scope
: surya-lab: its keepers, builders and coordinator

Tracked by
: surya-way-back-rehearsed
