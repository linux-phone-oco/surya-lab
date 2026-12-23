# The petter started by the init, from the packed image, on an emulated machine

2026-12-23, image sha256 1bff0dfc (`boot-surya-small.img`, packed with `[[boot.start]]` by lpoco 0.63.0): its own
kernel and ramdisk on QEMU 10.0.13 `virt`, its own init as init, its own command line (`run.sh`). No phone. No
watchdog there, so the unguarded way only; the guarded way was run on another machine (research
`surya-petter-emulated`). `init-as-packed.txt` is the /init the generator writes for the entry.

Test-only archives appended to the ramdisk, never part of an image: `ifconfig` names the emulated network card `usb0`
and routes answers back (all runs with a shell); a `modules.list` without qcom-wdt; a qcom-wdt that is no
module. The `-test.txt` files are what the ignored tests of `petter_emulated.rs` printed, the `-serial.txt` files the
serial line's lines of the init, the petter and the restart.

| Run | What was seen |
|---|---|
| `unattended` | the init started the petter at 3.1 s, UNGUARDED at 3.3 s, fell back at 180 s by itself, a second start |
| `two-starts` | start-from-memory's two starts with the real shell and lease: started, petter's word, release, uptime, kernel log; second start: "the lease was not tried" |
| `two-starts-before-the-fix` | the same, when a new boot of the image answering at the address was taken for the ended one staying up ("a fault of the petter"); the program now reads an uptime gone back as another boot |
| `killed` | the petter killed: `lpoco-lease-petter ended (137): self-reboot now`, sysrq sync, sysrq b 1 s later, restarted |
| `module-not-listed`, `module-fails` | "module qcom-wdt was not loaded from /modules.list: starting all the same", and it starts |
| `no-network` | with no usb0 the init says "usb0 did not come up", then "telnetd on ..." and "ready" all the same; nothing the start program reads rests on "ready" |

The USB controller never probes there, so the init waits its 60 s before the network: a phone's network comes sooner.
