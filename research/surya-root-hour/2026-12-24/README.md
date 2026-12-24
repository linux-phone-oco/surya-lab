# The root from memory: two starts, then the hour, which ended (n)

surya-keeper's runs of 2026-12-24 from main 5ae49de, set `f83094bc77fd`, root.tar.gz `3b796bef`, boot image
`d6096c40`, kernel `int/surya/proven/fd78d17954a8/1`. The go (00:49 CET) was for four runs, each only after an (a):
it stopped at the third. The run folders (`2026-12-24-2`, `-3`, `-4`) stay on the lab machine.

| Run | Outcome | Report | pass / known / not measured / fail |
|---|---|---|---|
| 1 | a | 20261223-235147 | 38 / 3 / 17 / 0 |
| 2 | a | 20261223-235545 | 38 / 3 / 17 / 0 |
| 3, the hour, start | n | 20261223-235920 | 38 / 3 / 17 / 0 |
| 3, the hour, end | n | 20261224-005949 | 38 / 3 / 17 / 0 |

No outcome differs between the four reports, nor from 20261223-234148. No sector was written in any run.

**Why (n)**: the root's sshd offers password logins, to `root` and to a made-up user: `Permission denied
(publickey,password)` (`logins.txt`). Both logins were refused and the root holds no password; the check asks that the
method is not offered. The root is the same as in every start before, so it was so then too.

**The hour** (`held.txt`, 61 notes; start / middle / end):

| | start | middle | end |
|---|---|---|---|
| uptime, s | 148 | 1966 | 3753 |
| memory noted, kB | 5133636 | 5129248 | 5131276 |
| hottest zone (pm6150), C | 37.3 | 37.3 | 37.7 |
| battery temperature, C | 30.1 | 30.4 | 30.8 |
| battery capacity, % | 83 | 85 | 86 |
| battery voltage, V | 4.224 | 4.238 | 4.261 |

Highest temperature: 37.8 C (pm6150) at uptime 3693 s. Charging throughout.

**Kernel log, priority error and above**: runs 1 and 2 show the kinds of the run before (89 lines). The hour has 1087:
repeats of known kinds and one new kind, `systemd-networkd-wait-online: Timeout occurred while waiting for network
connectivity.`

Not run: the lapsed lease (`--stage lapse`), `compare-starts`.
