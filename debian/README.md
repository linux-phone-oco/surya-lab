# debian - what surya needs that Debian does not ship

Packages for trixie, built on the lab machine, and the check that they, and the files in `rootfs/` of the parts not yet
osfact parts, fit a real arm64 trixie root. What a part in `parts/` places is checked on the packed root (`procedures/pack-root.rs`).

```bash
sh debian/build-packages.sh OUT
```

```bash
sh debian/pack-kernel.sh KERNEL OUT
```

```bash
sh debian/check.sh OUT WORK
```

| package | what is in it | may be published |
|---|---|---|
| `firmware-xiaomi-surya-{touch,adsp,radio,other}` | sm7150-mainline's firmware for this phone at 971dfbf, split by what its presence starts: the touch panel's; the audio and sensor DSP's and what it is served; the modem's, the data path's and the Wi-Fi board file with surya in it (under `updates/`, where the kernel looks before Debian's own); the rest, which no part takes (compute DSP, video codec, GPU zap shader) | **never**: no licence lets anyone pass it on |
| `hexagonrpcd-sns` | hexagonrpc's pull request 27 with our patch: the DSP can write its sensor registry's version, else it crashes; static, with the `fastrpc` user and the device rule | not decided |
| `linux-xiaomi-surya` | the kernel, both device trees and 838 modules, from the build kept on the lab machine (`pack-kernel.sh`; no compile) | free software; publishing it means its source beside it: not decided |

Nothing built here enters git. The last build is kept in `~/.local/share/devlab/xiaomi-surya/packages/`.

- `build-packages.sh`: sources at pinned commits, then `in-the-container.sh` in Debian by digest. Two runs give the same bytes.
- `first-start.md`: what the root must show when it first starts, in a virtual machine.
- `check.sh`: `enter-arm64.sh` opens the root under an emulator only its own namespace knows; `in-the-root.sh` installs and checks.

The sensor's 180 degree turn is in the firmware since 971dfbf (its registry's orientation), as in the image the phone runs. No udev
rule may add it again.
