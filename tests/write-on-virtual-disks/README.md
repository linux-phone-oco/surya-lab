# surya's write of `boot` and `userdata`, tried on a virtual machine

The harness of item `surya-write-read-back`: what [procedures/first-write.md](../../procedures/first-write.md) says
must hold of the first write, held against a virtual machine whose disks are laid out as surya's. No phone is asked
anything. The write tool is lab-tools' `image-install`; the harness takes it as a path, and without one the cases
that need it say `not run: no tool`.

```text
cargo run --manifest-path tests/write-on-virtual-disks/Cargo.toml -- run [--tool FILE] [--rootfs FILE] [--petter FILE] [--finder FILE] [--case NAME] [--work DIR]
```

`--petter` and `--finder` try another build of the writer's petter or of D's finder: each is laid over the image's own
in the harness's copy of the ramdisk, the image files and the lab's tools folder untouched.

`--help` lists the cases and what each must show (the table is `src/cases.rs`); each case prints the tool's last
words, what was missed and what this machine cannot show of it. Exit: 0 all passed, 1 a case failed, 3 a case was
not run. On the lab machine only: it needs the read-off before the wipe (only partition names and sizes are read
from it), the kept kernel, small images and way-back files `device.toml` declares, and QEMU 11.1.2 from the nix
store. A case takes two to five minutes on an idle machine (the writer alone waits 60 s for a USB controller the
virtual machine has not).

A few cases (`cases.rs` `DAY_CASES`) also ask the writer the day's own questions (procedures/write-day.rs; `src/day.rs`)
before the runs and after them: what it says of `boot` and `userdata` must be what the disk's file holds, and no other
partition may be said to differ.

## A case

1. In a user, network and mount namespace of its own: no way to a phone by address, `fastboot` or `adb`.
2. Two sparse LUN files: `userdata` and `boot` where the read-off has them, each between its neighbours (a stand-in
   after `userdata`, which is last). The neighbours are filled, so that any byte written over one shows; `userdata`
   begins as the old system's does, `boot` as an old image.
3. A copy of `device.toml` with the write's tables, and an image set: the files the tool is handed (`src/tool.rs`).
4. One run of the tool for each partition asked, each on a writer W started anew from memory (the ramdisk of
   `boot-surya-root.img`, the kept kernel). From outside, only the disks, the machine's block counters and the tool's
   words are looked at: what the two partitions hold, in which order, and what was read from the disk after the write
   (a read served from W's page cache never reaches the disk). At a moment the machine is killed; for the lapse the
   cable is pulled; for a late answer the whole machine stands still.
5. D (today `boot-surya-word.img`, the finder) started from memory on the same disk: what it says, that it restarts by
   the word, and that `userdata`'s bytes are the same before and after that start. Then the judging (`src/judge.rs`),
   which in every case also asks that no run that sent a write said nothing was written.

## Faults the harness makes

Beside the cuts and the refusals: a first block that never takes a write (`blkdebug`, as a cut inside one write of
the clearing may leave it), a byte of `boot` flipped in the disk's file once its new first block is there, a cut at a
point too short for the watching loop (between the clearing of the first block and of the rest; as the first block is
zeroed again), and one answer of the writer's shell held back by a relay between the tool and W (`src/relay.rs`).
Such a case is a test the tool passes or fails; those a commit of the tool failed stay in the table. A case whose
point never came says `the case was not made`.

## What the harness knows of the tool

`src/tool.rs` alone: `plan now --device --set`, then `run now --plan set/install-write.toml --partition NAME`, the
declaration's shape as in the release image-install 0.3.0, on which every case held (2026-12-25, research
`surya-write-holds-on-virtual-disks`; 0.9.0 is pinned since). A result with an unreleased build counts for no gate point.
A way-back file's `partlabel` is written only where the
tool's own `schema --kind install` has it. A stand-in `fastboot` on the tool's PATH takes a start from memory as done
and refuses the rest; the harness checks that the file asked for is the writer's. `back_on` is replaced by `true` in
the copy: the way back is not judged.

## What no run here shows

The bootloader (D is started from memory, never from `boot`), UFS (the disks are USB, 4096-byte sectors, a killed
machine keeps what it was given), the USB gadget and the real watchdog (a network card and a serial port stand in),
D entering a root. Each case names its own.

## The day's program itself

`cargo run --release --bin day-before -- CASE` runs `procedures/write-day.rs` unchanged against the writer in the
virtual machine, over disks laid out as the phone (D on `boot`, the root on `userdata`), `fastboot` and `lpoco` standing
in on its PATH (`AGENT_BUILD` set). Cases: `whole`, `reading-fails`, `start-fails` (`--stage before`); `prove-equal`,
`prove-changed` (`before`, then `prove`); `same-written`, `same-left-out` (the root written over itself by the pinned
`image-install`, and the same with the write left out, which must fail); `cut-then-again`, `tool-killed-then-again` (cut,
run again on the same baseline); `way-back`; `check-fails`; `app-dies` (the write and `--stage after` over the bridge, the app killed mid-write) and its
`app-dies-no-bridge` beside it (the same with pipes; its expectation has not run yet). The source says what each shows. One at a time, a few minutes
each, and after `cargo build --release --bin write-day-as-kept`.

## The stand-in writer

`examples/stand-in-writer.rs` is **not** the write tool. It writes the virtual disk files from the host and nothing
else, and serves the harness's own proof that cuts, refusals, the lapse and the read-back are seen:

```text
cargo test                                    # the layout, the case table, the judging (CI)
cargo test --test machine -- --ignored        # the machinery in the virtual machine, lab machine, about 20 minutes
```

It cannot show a write the disk refuses (it writes past the machine): that the injection refuses is asked of
`qemu-io`.
