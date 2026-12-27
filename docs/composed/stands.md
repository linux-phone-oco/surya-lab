<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## debian-on-surya (2026-12-27)

surya is a Xiaomi POCO X3 NFC phone; the aim is a bare Debian as its only system. Nothing has been written to the phone; all below ran from memory, over USB (surya-how-it-stands).

The proven root is 24b0ede369cb. It is 85369a0387bc and the part up: the root itself writes the petter's lease while ssh is active. Under the default boot image D's petter line it held 4606 s by itself, fell back to fastboot when ssh stopped (610 s) and when the petter was killed (9 s); health 51 pass, 0 fail (surya-default-on-phone). The kernel is proven/3 (surya-touch-fault-held).

D with no root of ours reaches fastboot by itself; the storage is read healthy (surya-default-on-phone). Readable console, touch firmware, a restart that hangs ending by itself and the cable's address are proven (surya-console-proven, surya-touch-proven, surya-hung-restart-proven, surya-cable-lease-holds). The write holds on virtual disks (surya-write-holds-on-virtual-disks).

Not shown: D entering a root on the real storage, sensors at every start, sound, Wi-Fi, Bluetooth, the modem, the power key, sleep.

Before the first write (procedures/road-to-the-wipe.md): the write rehearsed on the phone on a disk in its memory, then the gate's six points on the day.

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

