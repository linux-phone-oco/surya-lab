<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

## surya-bare-root-first-boot (2026-12-23)

Done: surya's Debian root started from memory on 2026-12-23, outcome (a) (surya-root-from-memory, test run 20261223-195612): handed over, running with no failed unit, health 35 pass, 3 known gaps, 0 fail, restarted by command, old system back; nothing written. Earlier: the small image guarded and restarting on a lapsed lease (surya-first-from-ram, surya-lease-lapse), rehearsed in a virtual machine (surya-root-start-rehearsed). Not shown on the phone: a lapsed lease bringing the Debian root back, anything past uptime 50 s, a password login refused. Faults to mend: surya-pieces-on-debian, surya-root-clock.

