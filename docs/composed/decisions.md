<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Decisions

Every decision still in force - one that a later decision supersedes is left out - the newest first.

| date | decision | about |
|---|---|---|
| 2026-12-29 | `2026-12-29-surya-writes-the-root-alone` surya's next system is written to userdata alone, boot's D unchanged; first the set on the phone over itself, then the proven root | surya-bare-root-default |
| 2026-12-28 | `2026-12-28-surya-needs-no-sysrq-part` surya gets no part shutdown-ends/sysrq: the watchdog the petter leaves armed ends a hung poweroff at about 30 s, so the next base may be written without it | surya-reboot-hang-ends |
| 2026-12-28 | `2026-12-28-surya-write-has-its-own-declaration` A write's words live in write.toml, never in device.toml; check-host.rs runs a start's host-only steps for real before a lease | surya-old-ways-retired |
| 2026-12-27 | `2026-12-26-surya-up-timer-stays-as-built` surya-up.timer is allowed by name in the check 'the root stays as built'; every other timer stays refused | surya-bare-root-default |
| 2026-12-27 | `2026-12-27-surya-rehearses-good-alone-on-the-phone` surya: only good is rehearsed on the phone; write-day's before and compare have a visit of their own right before the write | debian-on-surya |
| 2026-12-27 | `2026-12-27-surya-s-write-day-d-is-answered-bootloader` surya's write day: D is answered bootloader beside each userdata write; only a proven write lets D start | debian-on-surya |
| 2026-12-24 | `2026-12-24-surya-fastboot-writes-by-the-way-back` surya: fastboot writes nothing but boot and userdata, only by the way back's two writing stages, only once our own write has begun, on the lane coordinator's go |  |
| 2026-12-23 | `2026-12-23-surya-first-start-comes-back` No separate start of the kept image: surya's small image asks whether it starts from memory, comes back as walleye's does, and a refusal writes boot only | surya-bare-root-first-boot |
| 2026-12-23 | `2026-12-23-surya-old-system-gets-no-more-work` The old Nura system gets no more experiments: its questions are asked again on Debian, one item each; its tools and items go, only its way back stays until the wipe | surya-bare-root-default |
| 2026-12-23 | `2026-12-23-surya-runs-its-own-phone-steps` A keeper runs surya's phone steps under the lease and a go, as walleye's does; no program asks a person; the author gives the go for writes, his hands, eyes and ears | surya-small-image-started |
| 2026-12-23 | `2026-12-23-surya-takes-rmtfs-from-testing` Surya's Debian root takes rmtfs 1.3-1 from testing, as a fourth named package: it is the version its modem was measured with | surya-debian-packages-and-files |
| 2026-11-19 | `2026-11-19-attended-only-when-one-command-away` Ask the author to attend only when the whole attended sequence is one command away and was tested without him first | deep-sleep |
| 2026-11-19 | `2026-11-19-hang-trace-host-first` Trace a freeze from the host first (USB timeline, PMIC reset reason), bound the reboot, and give a try kernel ESP breadcrumbs from second one; no debug-shell, no serial yet | deep-sleep |
| 2026-11-18 | `2026-11-18-bt-suspend-way` Bluetooth stays on through s2idle: measure first, then the mainline CTS bias, then a serdev unbind hook as the fallback, and a suspend gate for the wedge; never rfkill block | deep-sleep |
| 2026-11-18 | `2026-11-18-resume-stall-way` A stalled resume gets a way back by sysctl (panic_on_rcu_stall, panic=5, ramoops) first; the cause is shut out by stopping the ADSP's clients across a suspend; the PMIC watchdog covers a total hang | deep-sleep |
| 2026-11-17 | `2026-11-17-adsp-is-not-the-floor` sleep-adsp-awake is not the blocker of CX/AOSS/DDR sleep: the weakest link moves to the Apps side (sleep-cluster-params first) | deep-sleep |
| 2026-11-17 | `2026-11-17-cluster-params-are-not-the-floor` surya's cluster sleep parameters are not what blocks CX/AOSS/DDR sleep: the cluster enters 0x4100c244 and cxsd/aosd/ddr still read 0; the cause is unknown | deep-sleep |
| 2026-11-17 | `2026-11-17-deep-sleep-measured-s2idle` Deep sleep on surya is made on mainline s2idle and taken to the SoC's floor step by step, each step measured by the SoC's own sleep counters (qcom_stats: CX collapse, AOSS sleep) across a real susp... | deep-sleep |
| 2026-11-17 | `2026-11-17-deep-sleep-way-back` A suspend try's way back is the SoC watchdog kept armed through sleep (patched qcom_wdt), the RTC set first, and ramoops read back after; proven by a dry run that suspends nothing | deep-sleep |
| 2026-11-17 | `2026-11-17-floor-read-the-entry` Floor: read the suspend entry (RSC flush, last-CPU state, interrupt rate) before any more subtraction; SH0 owner-hunt paused | deep-sleep |
| 2026-11-17 | `2026-11-17-floor-research-path` Way to the floor: subtract holders one at a time, DSPs-never-started and a clock/cmdline read first; not more cluster or DSP code, not S2RAM | deep-sleep |
| 2026-11-17 | `2026-11-17-microphones-analog-wcd-path` surya's microphones are made to work as the analog mics they are: AMIC1 (bottom) and AMIC3 (top) on the WCD9375's ADC1 and ADC2 (ADC2 MUX at INP3), over the TX SoundWire bus (capture on <&swr2 1>, ... | audio-mic |
| 2026-11-17 | `2026-11-17-r3-bluetooth-on-aborts-partial` r3: Bluetooth stays on; the loop aborts itself 'aborted, partial' on a Bluetooth failure or 4 non-sleeping cycles; irq 157 quieting queued after | deep-sleep |
| 2026-11-17 | `2026-11-17-r3-stops-itself-when-bluetooth-fails` r3 runs with Bluetooth on but ends itself, unscored, before any cycle after a Bluetooth failure or 4 non-sleeping cycles | deep-sleep |
| 2026-11-17 | `2026-11-17-r3-waits-on-the-bluetooth-choice` r3 does not start until the lane coordinator picks how the run treats Bluetooth; r2's samples are not scored | deep-sleep |
| 2026-11-17 | `2026-11-17-r4-quiets-irq-157-and-stops-bluetooth-retries` r4 must outlast the irq 157 storm: boot once with noirqdebug so irq 157 is never auto-disabled, and end the run if hci0 fails, leaving no retry loop behind | deep-sleep |
| 2026-11-17 | `2026-11-17-sensors-install-by-script-not-by-flash` The lasting sensors helper is a lab script run on the phone (build + install), the stock mask stays in device.toml until it has run | sensors-without-crash |
| 2026-11-17 | `2026-11-17-sensors-registry-kept-current` The sensors on surya come through the stack postmarketOS already ships - hexagonrpcd's sensors helper, libssc and iio-sensor-proxy - with the firmware's own pre-parsed registry kept current so the ... | sensors |
| 2026-11-17 | `2026-11-17-serial-wakeup-off` Bluetooth stays up through suspend with the serial's power/wakeup off for the cycle; blocking, unbinding and a device-tree change rejected | deep-sleep |
| 2026-11-17 | `2026-11-17-sh0-owner-by-tag` SH0 sleep vote: remove the console UART's (then the QUP) ALWAYS tags in a one-shot dtb; QMP is read-only first and off the path | deep-sleep |
| 2026-11-17 | `2026-11-17-standby-current-is-the-arbiter` Standby current in a real s2idle cycle is the arbiter of deep sleep; the counters and the AOP's view are clues, regulators and wakeups are the hunt | deep-sleep |
| 2026-11-17 | `2026-11-17-standby-drain-test` Standby drain becomes the test standby-current: median of 3 runs of >=60 min, scored from the charge counter, witness unplugs | deep-sleep |
| 2026-11-17 | `2026-11-17-test-kernels-from-branches` A test kernel that proves a part is built from pushed branches of linux-phone-oco/linux (a test branch merging the fix branches), never from a hand-edited tree. Hand-edited trees stay for one-off e... | audio-mic |
| 2026-11-17 | `2026-11-17-the-lab-s-own-conveyor-retires` surya-lab gives up its own conveyor scripts, devlab now doing their work for any phone: lib/phone.sh (devlab phone: the same script-on-stdin way, the USB address then the learned Wi-Fi one, now fro... |  |
| 2026-11-17 | `2026-11-17-the-macro-hw-vote-release-stays-out-of-the-kept` The macro hw-vote release stays out of the kept kernel: it did not move adsp, so it is a candidate patch, not a fix | deep-sleep |
| 2026-11-11 | `2026-11-11-efi-kernel` Test kernels are booted from their EFI image (vmlinuz.efi), and the conveyor refuses anything else. |  |
| 2026-11-11 | `2026-11-11-lpi-mux-from-vendor` The audio pin driver's function slots for the SoundWire pins follow the phone's own Android kernel (gpio19 swr_tx_data in slot 3, gpio23 swr_rx_data in slot 2). |  |
| 2026-11-11 | `2026-11-11-measure-before-changing` Boots that come up without the sound card are measured over a run of reboots before anything is changed. |  |
| 2026-11-11 | `2026-11-11-modem-read-only-first` With the SIM in, the modem is examined read-only first; switching the radio on is the only change made, and nothing that calls, messages or uses data happens without the author's word. |  |
| 2026-11-11 | `2026-11-11-not-power-management` The capture failure is not chased in runtime power management. |  |
| 2026-11-11 | `2026-11-11-right-is-bottom` The right channel is the bottom speaker. |  |
| 2026-11-11 | `2026-11-11-show-both` Where the community's report and our measurement disagree, both are shown side by side; where we know nothing, the report is shown outlined, dated, as reported. |  |
| 2026-11-11 | `2026-11-11-telephony-checks` Telephony is checked in three modes: automatic now (registration; a small download over mobile data), half-manual (the phone calls the author's other phone, the author confirms through the inbox), ... |  |

