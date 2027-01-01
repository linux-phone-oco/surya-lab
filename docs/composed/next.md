<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# The work ahead

The open work in order: what is in progress first, then what is open by rank, the lowest rank first (an item with no rank comes last); the rank column shows it.

| rank | item | status | about | what |
|---|---|---|---|---|
| 1 | `surya-starts-from-boot` | in-progress | surya-bare-root-default | Debian starts by itself from boot, and falls back to the bootloader when it does not come up |
| 2 | `surya-part-restart-word` | in-progress | surya-bare-root-default | The restart word as a part of the base: lab-tools' boot/restart-word |
| 3 | `surya-power-key` | in-progress | surya-bare-root-default | What surya's power key does on the written Debian: short press nothing, long press off |
| 5 | `surya-hung-poweroff` | in-progress | surya-bare-root-default | Measured: what ends a hung poweroff on surya |
| 11 | `surya-root-clock` | in-progress | surya-bare-root-first-boot | surya's Debian root knows the time, so its health reports carry the right date |
| 15 | `adsp-handover-loop` | in-progress | surya-part-sensors | A kernel whose smp2p does not replay the DSP's old signals (the repeated handover line) |
| 18 | `surya-part-wifi` | in-progress | surya-bare-root-default | Wi-Fi and Bluetooth in the Debian root, with nothing written to storage |
| 19 | `surya-part-modem` | in-progress | surya-bare-root-default | The modem seen in the Debian root, without a SIM |
| 1 | `surya-demo-cleared` | open |  | The rings' demo is off surya's screen before any run on the phone |
| 4 | `surya-part-shutdown-wd` | open | surya-bare-root-default | Our part hung-restart-ends swapped for the shared shutdown-ends/watchdog |
| 7 | `surya-osfact-parts` | open |  | Surya declared in osfact's new shape: its parts for Debian, its boot image, its first composition |
| 9 | `surya-cameras-from-public-work` | open |  | The public camera work on surya read file by file: authors, licences, what to carry first |
| 12 | `surya-health-checks-for-debian` | open | surya-osfact-parts | surya's own health checks are Debian's: each carried, rewritten, handed to the shared suite or dropped |
| 13 | `surya-debian-root-check-is-shell-logic` | open |  | debian/in-the-root.sh is a kept check that parses apt and systemctl text in shell and types the parts, packages and snapshot again |
| 16 | `surya-part-sensors` | open | surya-bare-root-default | Sensors in the Debian root |
| 17 | `surya-part-sound` | open | surya-bare-root-default | Sound in the Debian root, heard by surya's own microphones |
| 19 | `surya-part-bluetooth` | open | surya-bare-root-default | Bluetooth in the Debian root, after Wi-Fi |
| 21 | `surya-bare-root-to-baseline` | open |  | Parts added to the bare root one at a time until it passes what run 20261119-174310 passed |
| 21 | `surya-kept-words-when` | open | surya-small-image-started | Which ends of a kernel keep its last words on surya, and which lose them |
| 23 | `surya-sim-back-measured` | open |  | SIM back in: calls, SMS and data measured on the bare root |
| 24 | `surya-osfact-landing-4` | open | surya-osfact-parts | Surya takes the release that moves osfact's commands: the installer is a tool of its own |
| 24 | `surya-start-runs-place` | open | surya-small-image-started | A start from memory is recorded in a place of its own, not as a health suite's run |
| 25 | `surya-generated-pages` | open |  | The rendered pages are marked as generated, so a rebase settles them by itself |
| 26 | `surya-pack-leftover` | open |  | A killed pack leaves root/.packing that the next pack cannot delete |
| 27 | `surya-root-run-edges` | open |  | The root's start program: the smaller faults its review found |
| 29 | `gps-measurable` | open |  | GPS: a component and a failing test, so location can be measured |
| 30 | `surya-gps-first-fix` | open |  | GPS: the receiver runs, the satellites it sees counted, a fix if the place allows |
| 30 | `surya-watchdog-sysfs` | open |  | surya's next kernel config turns CONFIG_WATCHDOG_SYSFS on, so the phone says which watchdog it has and its limits |
| 31 | `sensors-proximity-cover-witnessed` | open | sensors | Witnessed: cover the proximity sensor at the ear, see the reading go near |
| 32 | `verify-headphone-mic-earpiece` | open | audio-mic | Sound from the headphone jack heard |
| 40 | `bt-pairing` | open |  | Bluetooth pairs and carries audio: from partial to works |
| 40 | `surya-shutdown-hang-pr66` | open |  | The frozen restart on Debian: twenty restarts with a bound, with and without sm7150-mainline PR 66 |
| 41 | `surya-adsp-audio-boot-race` | open | audio-speaker | A boot can come up with the ADSP lacking its audio services (no sound card): find why, make it self-heal |
| 50 | `surya-kernel-supported-line` | open |  | Surya's kernel on a supported line |
| 50 | `volte-and-emergency` | open |  | VoLTE and emergency calls, to finish calls and messages |
| 51 | `surya-kernel-pmic-wdt` | open | deep-sleep | surya's kernel with the PMIC watchdog series (linux-phone-oco/linux topic/pmic-wdt-wake-in-suspend) and &pm6150_wdt enabled, wakeup-source |
| 52 | `surya-pmic-wdt-proof` | open | deep-sleep | Prove the PMIC watchdog way back on surya: it bites unpetted, and its bark wakes a suspend with nothing else to wake it |
| 60 | `surya-sleep-is-safe-on-debian` | open | deep-sleep | Sleep is safe on surya's Debian: twenty suspend cycles, no ADSP crash, no stalled processor, Bluetooth back |
| 61 | `sleep-wakes-for-calls` | open | deep-sleep | Waking from deep sleep for calls and messages |
| 62 | `off-state-charging` | open |  | The phone stays off when it is told to, and charges while off |
| 70 | `surya-audio-cleanup` | open | surya-bare-root-default | The build area ~/Projects/surya-audio read and cleaned: what the way back needs stays until the wipe |
| 80 | `surya-sleep-on-debian` | open | deep-sleep | Deep sleep on surya's Debian: what keeps CX, AOSS and DDR up in s2idle, and the standby current beside Android's |
| - | `cable-judging-and-fixed-address-have-no-decision` | open | surya-cable-lease | The cable's judging by link and address and its fixed address stand with no decision row |
| - | `how-it-stands-test-asks` | open |  | The how-it-stands test asks the base and the manifest instead of reading their files |
| - | `hung-module-built-from-a-branch` | open | surya-bare-root-default | The hung-shutdown module in device.toml is built from a branch commit, not a release |
| - | `hung-module-lines-typed-again` | open | surya-bare-root-default | The hung-shutdown step types the test module's log lines again |
| - | `radio-vm-run-reads-decl` | open | surya-part-wifi | The radio-storage VM try reads its root, tools version and services from what declares them |
| - | `reserved-ranges-shared` | open | debian-on-surya | walleye's reserved-ranges tool to lab-tools, both phones using its release |
| - | `surya-composed-base-candidate` | open |  | lab-tools: composed-base takes a candidate's kernel from [layer.kernel] as declared, so a candidate carries no proven name |
| - | `surya-leaves-the-lab` | open | surya-bare-root-default | surya leaves the lab: what changes in the root and its fall back |
| - | `surya-next-root-write` | open |  | surya's next root is written to userdata by the day program |
| - | `surya-nice-refusal-untested` | open | surya-bare-root-first-boot | The root start's refusal at a nice value above 0 has no test of its own |
| - | `surya-off-start-seen` | open | surya-bare-root-default | surya started from switched off: Debian comes up from its storage |
| - | `surya-old-rest-cleaned` | open | surya-bare-root-default | What was kept of surya's old system until the write leaves this repository |
| - | `surya-old-ways-retired` | open | surya-bare-root-default | Procedures that need the old system on the storage are retired or given new expectations |
| - | `surya-package-has-no-run` | open | surya-bare-root-default | A changed package has nowhere to carry the run that proved it |
| - | `surya-smmu-splash-faults` | open | surya-bare-root-default | The display's IOMMU reports ten context faults at each start of surya's root |
| - | `surya-touch-devm-kfree` | open | debian-on-surya | The touch driver calls kfree on devm memory when a firmware upload is refused |
| - | `surya-usb-names-its-start` | open | surya-bare-root-default | The cable says whether surya started from memory or from its storage |
| - | `surya-wait-after-stop` | open |  | A stopped day keeps the phone out of an unproven root, and ends when it sees fastboot |
| - | `surya-xbl-aop-rest` | open | debian-on-surya | Keep the rest of Android's XBL/AOP range (0x85f40000+0xbf000) from Linux |
| - | `up-facts-typed-again` | open | surya-bare-root-default | The part up's and D's facts asked from where they are held, not typed again |
| - | `write-steps-ask-in-shell` | open | surya-bare-root-default | The write steps wait and find partitions in shell beside tools that do it |

