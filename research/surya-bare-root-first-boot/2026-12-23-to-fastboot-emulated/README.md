# The kept image and restart2 on an emulated machine, for the way to fastboot by command

2026-12-23, image sha256 1bff0dfc (not repacked), on QEMU 10.0.13 `virt` in a Debian trixie container, as research
`surya-petter-started` started it (its `run.sh` and `ifconfig`). No phone. `restart2-test.txt`: the released restart2 in
the image, asked its dry run and then run. `start-test.txt`: the start program's one start, with the real shell and lease;
its `kernel-log-at-Ns` lines, one per look during the hold, are left out here.

Not run there: the script that sends the old system to fastboot (it is run by the lab machine's `sh` on made files,
`procedures/steps/src/to_fastboot_tests.rs`), the sysrq remount of a real root, and reboot(2) RESTART2 on a phone's
bootloader.
