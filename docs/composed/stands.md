<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## debian-on-surya (2026-12-28)

surya is a Xiaomi POCO X3 NFC phone. Since 2026-12-28 a bare Debian is its only system, on its own storage (surya-first-write-done).

The proven root is ec8f3595e5e1. It is 24b0ede369cb and the root's own restart word. It passed the judge from memory: starts 008, 011 and 012 agree and are no worse than 002, and 010 held the proven root an hour (surya-restart-word-judged). It is not on the phone: userdata still holds 24b0ede369cb, which is also the write's way back.

On the phone that root runs under our default boot image D: both read back equal, the 73 other partitions unchanged. It starts by itself and came back from one restart; no failed unit; health 50 pass, 0 fail, 15 not measured, 3 known gaps (fingerprint reader, two cameras). It is read-only with an overlay in memory: changes are gone at the next start.

Shown before, from memory: the root writes the petter's lease while ssh is active, and held 4606 s by itself; when ssh stops or the petter is killed the phone goes to fastboot (surya-default-on-phone). The kernel is proven/3 (surya-touch-fault-held). Console, touch firmware, a hung restart ending by itself and the cable's address are proven (surya-console-proven, surya-touch-proven, surya-hung-restart-proven, surya-cable-lease-holds).

Not seen on the written system: a start from switched off (surya-off-start-seen) or without the cable, sleep, the screen, poweroff. Not shown: sensors at every start, sound, Wi-Fi, Bluetooth, the modem, the power key.

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

