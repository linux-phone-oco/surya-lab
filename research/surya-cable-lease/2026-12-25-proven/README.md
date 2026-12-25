# The cable's lease outlives the hand-over: three starts that agree, one held past the ramdisk's 3600 s

surya-keeper's runs of 2026-12-25, set `8a19cad53e08`, root.tar.gz `7e658dee`, boot image `d6096c40` (unchanged), kernel
`int/surya/proven/fd78d17954a8/1`, checkout 658e203. The run folders (`2026-12-25-44` to `-46`) stay on the lab machine. All
three ended (a) with no sector written.

| Run | Report | pass / known gaps / not measured |
|---|---|---|
| 1, plain | 20261225-075550 | 49 / 3 / 14 |
| 2, the hour | 20261225-075917 | 49 / 3 / 14 |
| 3, plain | 20261225-090313 | 49 / 3 / 14 |

The known gaps are the proven root's own: reader-exposed, and image-sensor twice. `cable.txt` is the hour's word on the address,
read from the lab machine's journal; `compare-starts.txt` the program's. In the hour's kernel log dnsmasq acknowledges the lease
(one DHCPACK) and refuses none; the root before it refused every renewal (research surya-cable-lease-refused).

The hour beside the proven root's (2026-12-25-2), median/highest: processor 33.9/36.2 C (35.6/36.2), memory chip 34.5/36.1 C
(35.8/36.4), battery 28.6/29.7 C (30.0/30.3), idle 99.9 %, free memory 4985 MiB (4986).
