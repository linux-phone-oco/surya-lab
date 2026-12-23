# The small image's ramdisk on an emulated arm64 machine

`run.sh` starts the kernel and the packed ramdisk under QEMU's `virt` machine in a `debian:trixie` container, and
`emulated-start.txt` is what it printed on 2026-12-23 (the kernel's own stamped lines left out): first the image's own
init, then the same init run from a shell, followed by what it made. Ramdisk: sha256 c32a923a of
`ramdisk-surya-small-nopetter.gz`. A second trial the same day: `insmod /zst/qcom-wdt.ko.zst` answered status 0 and a
following `insmod` of the plain module said `File exists`, so this busybox hands `.zst` modules to the kernel.
