<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How it stands

## debian-on-surya (2026-12-25)

surya is a Xiaomi POCO X3 NFC phone; the aim is a bare Debian as its only system. Nothing has been written to the phone: its old system is whole, and all below ran from memory, over USB (surya-how-it-stands).

Proven, each by three starts and an hour with no failed check:
- the base root: writes nothing to storage, and restarts into the old system when the lab computer goes silent (surya-proven-held, surya-lease-lapsed);
- readable console text, rows 3.0 mm tall (surya-console-proven);
- the touch chip runs its firmware (surya-touch-proven), its driver repaired: the old kernel faulted at bind 16, the new held 2000 (surya-touch-fault-held); no finger press tried;
- a restart that hangs ends by itself after about 30 s (surya-hung-restart-proven);
- the USB cable's address holds past an hour (surya-cable-lease-holds).
The proven root is 85369a0387bc.

Sensors: missing at some starts; three causes named, cures being tried (surya-sensors-greeting).

Also shown: our image, finding no system of ours, goes to the bootloader (surya-way-shown); the way back is one program (surya-way-back-rehearsed-read); the write holds on virtual disks (surya-write-holds-on-virtual-disks).

Next: sensors, power key, sound, Wi-Fi, Bluetooth, modem, start from storage (surya-starts-from-boot).

Before the first write, the gate (procedures/road-to-the-wipe.md): 1 met; 2 and 5 shown on virtual disks only; 4 in part; 3 and 6 not yet.

## deep-sleep (2026-12-23)

Deep sleep on surya is s2idle (2026-11-17-deep-sleep-measured-s2idle). Measured in November on the old system: real cycles reach cluster sleep, 31 to 120 mA, 63 % asleep; the CX, AOSS and DDR counters stay 0. The ADSP and the cluster parameters are not the floor. What ended the runs was safety, not the floor: the ADSP crashed after a resume with the sensor daemon attached and a processor stalled (stop the daemon for sleep; panic_on_rcu_stall), Bluetooth's irq 157 and controller crashes, and a restart that froze about once in ten. The processor's watchdog reset an idle phone and only warned in a half-alive hang. Since 2026-12-23 nothing more is tried on the old system (2026-12-23-surya-old-system-gets-no-more-work): first surya-sleep-is-safe-on-debian, then surya-sleep-on-debian; the restart is surya-shutdown-hang-pr66, the PMIC watchdog surya-kernel-pmic-wdt.

