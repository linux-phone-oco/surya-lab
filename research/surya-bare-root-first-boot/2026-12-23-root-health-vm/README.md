# surya's packed root with its health check, in a virtual machine (2026-12-23)

Where the fixtures of `procedures/steps/tests/health_checks.rs` come from. Root 27a8f900236f (osfact 0.57.0, lpoco-health
0.64.2) entered from a tmpfs in QEMU with Debian's cloud kernel 6.12.122, not surya's, with `loop` loaded so that a
file system from /dev can be mounted. `health.sh` is what was asked over ssh, `output.txt` what was said.
`tests/fixtures/root-in-memory-mounts.cap` and `root-in-memory-swaps.cap` are the root's `/proc/mounts` and
`/proc/swaps`; `root-with-a-loop-mounted-mounts.cap` is `/proc/mounts` with `/dev/loop0` on `/mnt`.
