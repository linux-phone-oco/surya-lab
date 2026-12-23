# The root's run rehearsed in a virtual machine (2026-12-23): outcome (a)

`procedures/start-root-from-memory.rs` itself, run whole against a virtual machine: surya's own kernel, the second
image's ramdisk and the packed root (3a360b511ba6), the pinned image-install 0.1.0, the host's ssh, and the
**hand-over of lab-tools' init as written but not yet released** (its worktree `builder/init-hands-over-to-a-root`,
read only, built apart on this machine).

`build.sh LAB-WORKTREE` makes the image, the set and a copy of the lab; `run.sh` runs the program in a private network
with `bin/fastboot` and `bin/lpoco` standing in for the bootloader, the lease and the old system. What differs from the
phone: no USB gadget (an e1000 card named `usb0`), no watchdog (a stand-in petter says GUARDED and does nothing), and
the root is given the line of `lab/health` in its composition and a stand-in `lpoco-health` (it carries neither), since the program gives a trial
root to no phone. `outcome.txt`, `root.txt`, `health.txt`, `install.txt` and `kernel-stream-excerpt.txt` are what the
run kept.

Shown: the plan and dry run accepted, the push after GUARDED, the hand-over, the sender of the log outliving it, the
root's answers judged good, the restart and the way to (a). Not shown: a petter and a watchdog (the lease was written
but nothing enforced it), `restart2`, anything of the phone. image-install's lease writes failed while the root was
handing over, which the lines in `install.txt` say. The image's petter keeps the furthest deadline it has read, so what
was written before still holds (procedures/first-root-from-memory.md, "in numbers"). The lease of this run was 90 s
every 30 s and the receiver did not wait for a reader of the log.
