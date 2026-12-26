# The part up in a virtual machine (2026-12-24)

Whether systemd runs the units of `parts/up.toml` as the part means them: the lease written while sshd is active,
kept through a killed sshd, left to pass once sshd is masked and stopped. `output.txt` is what `guest.sh` said on the
serial console; the number before each line is the machine's uptime in seconds. No phone, no petter, no network.

## The machine

QEMU 11.1.2 (`qemu-system-aarch64`, emulated, `-M virt -cpu cortex-a76 -smp 4 -m 4096`), surya's kernel proven-1
(`Image.gz` under `~/.local/share/devlab/xiaomi-surya/kernel/`), and as its initramfs the packed proven root itself,
`root/a98105694984/root.tar.gz` (sha256 `d921af9c...`), with a second archive laid over it:

- the three files of `parts/up.toml` at their paths, and the link `timers.target.wants/surya-up.timer` (osfact makes
  it on the real root);
- `tests/health/base/surya-up.sh` where the suite looks for a device's checks;
- `guest.sh` as `/guest.sh`, started by a unit `vmtest.service` (`After=ssh.service`, wanted by multi-user.target).

    bsdtar -cf - --format=newc @root.tar.gz | gzip -1 > root.cpio.gz
    (cd overlay && bsdtar --format=newc --uid 0 --gid 0 -cf - .) | gzip -1 > overlay.cpio.gz
    cat root.cpio.gz overlay.cpio.gz > initrd.gz
    qemu-system-aarch64 -M virt -cpu cortex-a76 -smp 4 -m 4096 -display none -no-reboot -kernel Image.gz \
      -initrd initrd.gz -append "console=ttyAMA0 rdinit=/sbin/init panic=-1 loglevel=4" -serial file:console -monitor none

## What it showed

| Asked | Seen |
|---|---|
| the lease is written while sshd is active | yes, every 30 s, uptime + 600; `surya-says-up` passes |
| sshd killed with `kill -9` | started again by systemd (1 restart, within 5 s); the writes go on |
| sshd masked and stopped | no write after the stop; the start is `Result=exec-condition`, not a failed unit |
| the lease afterwards | it passed at its last value; `surya-says-up` then fails |
| the kernel log | no line names surya-up |

The write at 261 s, while the stop was still under way, is the last. `lpoco-health.service` is failed in this machine
because it lacks the phone's hardware, as in every rehearsal of this root.

Not shown: the petter and its fall back, the phone, the first write's time on the phone (here sshd is up only at about
95 s: emulation), and osfact switching the timer on.
