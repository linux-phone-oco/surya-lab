#!/bin/sh
# Inside a debian:trixie container with qemu-system-arm: the packed image's own kernel and ramdisk on QEMU's virt
# machine, its own init as init, the image's own command line.  run.sh RAMDISK SECONDS
# RAMDISK is the image's ramdisk, with the test-only archive that names the emulated network card usb0 appended (not
# for the runs that look at the init without a network). The telnet shell is at the container's port 2323; a restart
# shows as the kernel's first lines printed again.
set -eu
timeout "$2" qemu-system-aarch64 -M virt -cpu cortex-a76 -smp 2 -m 2048 -nographic -kernel /emu/kernel \
    -initrd "/emu/$1" -netdev user,id=n,net=172.16.44.0/24,host=172.16.44.2,hostfwd=tcp::2323-172.16.44.1:23 \
    -device e1000e,netdev=n,romfile= \
    -append "clk_ignore_unused panic=5 sysctl.kernel.panic_on_rcu_stall=1 ignore_loglevel console=ttyAMA0" </dev/null || true
