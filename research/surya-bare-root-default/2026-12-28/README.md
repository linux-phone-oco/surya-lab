# The first write to surya's storage

2026-12-28, 02:25 to 02:52 CET, with a last look at 03:11; by a keeper, following `procedures/first-write.md`. The finding is the
research row `surya-first-write-done`; this folder holds what carries it. The keeper's whole logs stay on the lab machine
(`~/.local/share/devlab/xiaomi-surya/write/2026-12-28/`), and so do the sums of the phone's own partitions, which are private.

- `record.txt`: the verdicts as the day's program wrote them, unchanged. Three stages in it read as failed and are not a
  fault of the phone: `prove` ran between the two writes, before `userdata` was written; `health` and `reboot` counted the
  three declared gaps (the health check itself had ended with status 0).
- `on-the-cable.txt`: when the writer left the cable after the `boot` run, and the last look at the running system. Cut
  from two of the keeper's logs: other devices on the lab machine's USB and the start's id are left out.
- The health report of the written system is the fixture
  `procedures/steps/tests/fixtures/health-of-the-written-root.cap` (the lines cut to the fields the judgement reads).

What was used: `image-install` 0.3.0; the day's program of commit `65175af` (sha256 `04793c6e...`); `boot` = D, sha256
`679e02ac...`; `userdata` = the image of the root set `24b0ede369cb`, sha256 `7ee72654...`.

| image-install's own times, seconds of its run | `boot` | `userdata` |
|---|---|---|
| the partition's first block cleared | 19.3 | 20.1 |
| the whole partition discarded | not done | 20.1 to 23.6 |
| all but the first MiB sent, written and flushed | 19.5 to 21.0 (14 MB) | 23.9 to 40.8 (536 MB) |
| that read back and summed | 21.0 to 21.2 | 40.8 to 45.1 |
| the first block written, the last write | 21.4 | 45.3 |
| the whole image read back a second time | 21.4 to 21.6 | 45.3 to 49.4 |

So about 32 MB/s for sending and writing together (which of the two bounds it was not measured), and about 125 to 130 MB/s
for reading back and summing.
