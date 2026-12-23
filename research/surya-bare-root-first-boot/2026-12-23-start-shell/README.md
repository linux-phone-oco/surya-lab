# The start program's shell and lease on the running ramdisk

`run.sh` starts the small image's own init under QEMU with an emulated network card named `usb0`, its telnet shell
reachable on the lab machine's loopback; the ignored test `the_shell_and_the_lease_on_the_running_ramdisk` of
`procedures/steps` then speaks to it with the real code (osfact's shell and lease keeper). `who.txt`, `lease.txt`,
`null.txt` and `watchdog.txt` are what the shell said on 2026-12-23, byte for byte as the test printed it. The machine
has no watchdog, so `watchdog.txt` shows the not-held case; `null.txt` shows the count of holders on a node that is
held. No phone.
