# Does a sender of the kernel log outlive the switch to the root? (virtual machine, 2026-12-23)

surya's own kernel (running-fd78d17954a8-1), the second image's ramdisk `ramdisk-surya-root.gz` (sha256 84f787e566bb...)
and the packed root `root.tar.gz` (sha256 9043e789...) in qemu 11.1.2 `virt`, an e1000 card named `usb0` standing in
for the cable, in a private network namespace. `mk-initrd.sh` says what differs from the image: no wait for a USB
controller, a longer petter window (the machine has no watchdog) and a STAND-IN for lab-tools' hand-over, which is not
released. `stream.sh NAME ROOT.tar.gz reboot|panic [CMDLINE]` is the run; the `*-kmsg.txt` files are what the lab side
read from the port:

- `a-reboot-kmsg.txt`: the image's own command line.
- `b-panic-kmsg.txt`: with `printk.devkmsg=on systemd.journald.forward_to_kmsg=1`, ended by `echo c > /proc/sysrq-trigger`.
- `c-reboot-kmsg.txt`, `c-root.txt`: the same command line, `systemd-networkd` and `dnsmasq` restarted (their
  `ActiveEnterTimestampMonotonic` went from 115.4 s and 119.9 s to 133.7 s and 133.3 s) and a unit made to fail; `c-root.txt`
  is what the root said over ssh.

a and b ran `stream.sh` as first written, which also asked for a restart of the network and a failed unit by commands
this root lacks (no `ip`, no D-Bus): their marks after those do not show that either happened. c is the run that does.

Not shown: a real USB gadget, the phone's watchdog, a link that goes down, anything of the phone.

`image-install-dry-run.txt`: image-install 0.1.0's dry run of the plan packed 2026-12-23 (c6120bb17c78).
