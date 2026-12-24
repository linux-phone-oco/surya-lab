# console/readable, the first change on proven/1: three starts that agree, one of them an hour

surya-keeper's runs of 2026-12-24, set `89b0eba624e0`, root.tar.gz `9a96f269`, boot image `d6096c40` (unchanged),
kernel `int/surya/proven/fd78d17954a8/1` (7.1.0-sm7150-proven-1), checkout 288c64a. The run folders
(`2026-12-24-10` to `-12`) stay on the lab machine. All three ended (a) with no sector written.

| Run | Report | pass / known / not measured / fail |
|---|---|---|
| 1, plain | 20261224-072234 | 42 / 3 / 15 / 0 |
| 2, the hour, start | 20261224-072656 | 42 / 3 / 15 / 0 |
| 2, the hour, end | 20261224-082713 | 42 / 3 / 15 / 0 (counted from its lines) |
| 3, plain | 20261224-083107 | 42 / 3 / 15 / 0 |

`console-readable` passes in every report: "a row of tty1 is 3.0 mm tall (50 rows on 154 mm of 70x154 mm; at least
2.2 mm wanted)". Against proven/1's report of 2026-12-24-7 it is the one difference (skip to pass). Nobody has looked
at the screen: the size is what the program measured.

The hour was held 3609 s. Uptime, memory, hottest zone without the PMIC's constant 37.0 C, battery: 128 s, 5103628 kB,
34.8 C, 100 % 4494 mV; about 1900 s, 5103048 kB, 35.8 C, 100 % 4529 mV; 3737 s, 5105440 kB, 35.8 C, 100 % 4518 mV.
Highest zone seen 36.1 C. Password logins as root and as a made-up user were refused.

Each start has two udevd errors, one for vtcon0 and one for vtcon1 (`udevd-lines.txt`; the rehearsal showed one, the
starts of proven/1 none): Debian's console-setup rule. No test fails on it. It is lab-tools' item
`console-readable-masks-debians-console-setup-rule`.
