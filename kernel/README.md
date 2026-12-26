# kernel - what surya's kernel is made of

`topics.toml`: the base and the topic branches of linux-phone-oco/linux it is assembled from, with
`rhizoid assemble running --lists kernel/topics.toml --repo ~/Projects/linux-phone-oco/linux` (docs decision
2026-11-23-structure-kernel-topics-and-integration). `surya.config`: its configuration.

List `running` is the kernel run 20261119-174310 was measured on: with `--reproduces 29d92793b` its tree is equal
(2026-12-23, tag `int/surya/running/fd78d17954a8/1`). It takes the place of the hand-picked `test/surya-calls`.
The base is sm7150-mainline's own tree, which surya boots by and mainline does not have.

| topic | commits of the line it replaces | what it is for |
|---|---|---|
| `topic/surya-wcd9375-sound` | cadeb5a68, 7089300651, 12102e524, 413fc07dd, c93385cd9 | microphones and headphone: device tree |
| `topic/sm7150-lpass-lpi-swr-data` | 35f292752 | the microphones' pins: upstream candidate |
| `topic/tas2562-i2s-slot-and-volume` | c2815377c, 2e6c6521d | the speaker amplifiers: upstream candidates |
| `topic/surya-voice-calls` | 29d92793b | call sound, by pulpoff; stands on `topic/surya-wcd9375-sound` |

The PMIC watchdog series (`topic/pmic-wdt-wake-in-suspend`) is not in it: the running kernel does not carry it.

Built from that tag on 2026-12-23 with `surya.config` and clang 23.1.7, no error and no warning: `Image.gz`, both device trees and the modules
are in `~/.local/share/devlab/xiaomi-surya/kernel/running-fd78d17954a8-1/` with their `SHA256SUMS`. Not booted. The tag is local until an
image names it (`lpoco bringup kernel publish`); the topics are on the fork.

List `proven` now holds the base and one repair, the touch driver that read freed firmware (research surya-touch-fault): proven/3, tag
`int/surya/proven/fd78d17954a8/3` (commit 6c1e8d7a62fd72effeba10e6ab4f3c248d6af18f), release `7.1.0-sm7150-proven-3`, on the fork, built 2026-12-25 into
`~/.local/share/devlab/xiaomi-surya/kernel/proven-fd78d17954a8-3/` with no warning; its modules' code and both device trees equal proven/1's.
Proven on the phone from memory the same day (research surya-touch-fault-held).
proven/2 is the sound candidate's.

proven/4 is proven/3 and `topic/smp2p-edges-replayed` (deee11b156ad, upstream's 954c2b1bbd77): tag `int/surya/proven/fd78d17954a8/4` (commit
1097f2581643226bc216c477c54243555c2b6bee), release `7.1.0-sm7150-proven-4`, built 2026-12-26 into `~/.local/share/devlab/xiaomi-surya/kernel/proven-fd78d17954a8-4/`
with no warning; both device trees equal proven/3's, the configuration but for the release's name. Held, not published; not started yet (item adsp-handover-loop).

Before, `proven` was the base alone, `entries = []`: proven/1, tag `int/surya/proven/fd78d17954a8/1` (commit fd78d17954a86ea6ceb0c535e618ea129e09f8dd, tree
2834969df75bc757786ccc57c89169f5d03c67d6), assembled with rhizoid 0.5.2 by
`rhizoid assemble proven --lists kernel/topics.toml --repo ~/Projects/linux-phone-oco/linux --reproduces fd78d17954a8`;
an older rhizoid refuses the file. The tag is on the fork, as `running`'s is. Release `7.1.0-sm7150-proven-1`.
