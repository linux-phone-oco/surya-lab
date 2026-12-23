# proven/1 started from memory: what was measured

surya-keeper's run of 2026-12-24 from main 37a9d89, `procedures/start-root-from-memory.rs`, outcome (a), all 9 steps
passed (test run 20261223-234148). Step B of item `surya-kernel-proven`: last night's root with only the kernel changed,
to the base alone. Set `f83094bc77fd`, root.tar.gz `3b796bef`, boot image `d6096c40`. The go was opened by the lane
coordinator at 00:40 CET for this one run; it is used. The run's folder stays on the lab machine; here are numbers and
`health.txt` as the phone wrote it.

- **Kernel**: `7.1.0-sm7150-proven-1`; `composed-base` passed: kernel `int/surya/proven/fd78d17954a8/1`; parts core,
  health/awake, health/suite, kernel, lab/health, lab/usb-access, lab/words-to-the-kernel-log, no-storage, way-back.
- **Report**: 38 pass, 3 known gaps, 17 not measured, 0 fail. Against run 20261223-210618 one outcome changed:
  `composed-base` skip to pass.
- **Storage**: `written.txt` names no device; `storage-untouched`: "mounted from /dev: none; swap: none; 81 block
  devices: none written, all read-only".
- **Kernel log, priority error and above**: 82 lines, 83 in the run before. No new line, numbers aside; the one fewer
  is a repeat of the touchscreen's firmware request failing. Nothing differs for codec, SoundWire, amplifiers or calls.

Not shown: sound and calls, which no check on Debian covers; three starts and an hour (step C); a lapsed lease
bringing this root back.
