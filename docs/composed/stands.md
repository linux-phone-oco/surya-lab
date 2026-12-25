<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## debian-on-surya (2026-12-25)

surya is a Xiaomi POCO X3 NFC phone; the aim is a bare Debian as its only system. Nothing has been written to the phone: its old system is whole on its storage, and all below ran from memory, sent over USB (surya-how-it-stands).

Proven, each by three starts and an hour with no failed check:
- the base root: it writes nothing to the storage, and when the lab computer goes silent the phone restarts into the old system by itself (surya-proven-held, surya-lease-lapsed);
- readable console text, rows 3.0 mm tall (surya-console-proven);
- the touch chip runs its firmware; no finger press tried yet (surya-touch-proven);
- a restart that hangs ends by itself after about 30 s (surya-hung-restart-proven).
The proven root is 2e16307be842.

Sensors: tried 2026-12-24, two good starts and an hour, the third without light and proximity: not proven; cause being sought (surya-part-sensors).

Also shown: our image, finding no system of ours, goes to the bootloader by itself (surya-way-shown); the way back to the old system is one program (surya-way-back-rehearsed-read).

Next: the cable's lease (branch builder/surya-cable-lease), the power key (surya-power-key), sound, Wi-Fi, Bluetooth, the modem (surya-part-sound, -wifi, -bluetooth, -modem), the root saying for itself that it is up (surya-starts-from-boot).

Before the first write, the six points of the gate (procedures/road-to-the-wipe.md): point 1 is met, point 4 in part; 2, 3, 5 and 6 not yet.

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

