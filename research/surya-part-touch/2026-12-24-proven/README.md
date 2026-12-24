# touch, the chip's firmware, on proven/1 with the font: three starts that agree, one of them an hour

surya-keeper's runs of 2026-12-24, set `a98105694984`, root.tar.gz `d921af9c`, boot image `d6096c40` (unchanged),
kernel `int/surya/proven/fd78d17954a8/1`, checkout 82d2580, image-install 0.1.0. The run folders (`2026-12-24-13` to
`-15`) stay on the lab machine. All three ended (a) with no sector written.

| Run | Report | pass / known / not measured / fail |
|---|---|---|
| 1, plain | 20261224-123113 | 47 / 3 / 14 / 0 |
| 2, the hour, start | 20261224-123511 | 47 / 3 / 14 / 0 |
| 2, the hour, end | 20261224-133529 | 47 / 3 / 14 / 0 (counted from its lines) |
| 3, plain | 20261224-133917 | 47 / 3 / 14 / 0 |

Against the font's reports: `touch-device` skip becomes pass ("Novatek NT36XXX Touchscreen"), `touch-firmware-loaded`
("the chip runs its firmware, after 4 tries that found no file") and `no-error-without-end` (most repeated line 10
times) are new and pass. 47, not the 45 the go expected: the two more are the piece-file lines of the two new checks.

"request fw fail": 4 lines in each start and in the whole hour (the font's hour had 904). Two of them come after the
petter's "entered the root" and before the root is: that line, and "handing over", are said before the switch, which
comes 3 s later, so those tries still looked in the ramdisk (`touch-lines.txt`; the reading and its test are in item
surya-part-touch's note). Not shown: a finger being felt (the moment of hands).

The hour was held 3610 s, password logins refused, 61 notes none missing. Uptime, memory, hottest zone without the
PMIC's constant, battery: 128 s, 5097616 kB, 36.4 C, 100 % 4484 mV; 1949 s, 5105200 kB, 35.8 C, 4479 mV; 3739 s,
5103504 kB, 36.1 C, 4479 mV.

Not one of the three: one plain start with image-install 0.2.0 from checkout 76c2e46, the first on the phone, folder
`2026-12-24-16`, report 20261224-134241: (a), the same tests and outcomes as start 1, and after the listed commands the
new line in `image-install-0.2.0.txt`.

Watchdog, read in the hold over ssh: `identity`, `timeout`, `max_timeout` and `min_hw_heartbeat_ms` of
`/sys/class/watchdog/watchdog0` are not there (it holds dev, device, power, subsystem, uevent).
