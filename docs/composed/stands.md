<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## debian-on-surya (2026-12-28)

surya is a Xiaomi POCO X3 NFC phone. Since 2026-12-28 a bare Debian is its only system, on its storage (surya-first-write-done).

The proven root is 8a5dc210a5b7. It is 37a3f5289ced, which added logind for the power key (short press nothing, long press off), with lpoco-health 0.67.2, whose reports say which system wrote them. From memory, runs 017, 018, 019 (an hour): each (a), compare-starts status 0 (surya-health-says-seen). No finger, long press or real poweroff is shown. A hung poweroff ends by the watchdog at about 30 s (surya-hung-poweroff-seen; key driver unbound, memory petter), so no sysrq part is waited for (2026-12-28-surya-needs-no-sysrq-part). The phone holds 24b0ede369cb, also the write's way back.

On the phone that root runs under our default boot image D: both read back equal, 73 other partitions unchanged. It starts by itself and came back from one restart; health 50 pass, 0 fail, 15 not measured, 3 known gaps (fingerprint reader, two cameras). Read-only: changes are gone at the next start.

Shown before, from memory: D's way to fastboot (surya-default-on-phone), kernel proven/3 (surya-touch-fault-held), console, touch, hung restart, cable, restart word (surya-console-proven, surya-touch-proven, surya-hung-restart-proven, surya-cable-lease-holds, surya-restart-word-judged).

Not seen on the written system: a start from switched off or without the cable, sleep, screen, poweroff. Not shown: sensors at every start, sound, Wi-Fi, Bluetooth, modem.

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

