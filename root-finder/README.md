# root-finder - lpoco-root-finder: is there a root of ours on the partition of this name?

A Rust crate of this repository, released on its own tag (`lpoco-root-finder-vVERSION`); its changes are in
CHANGELOG.md. For an image's ramdisk, before it enters a root: find the ONE partition with this name in its table
(`PARTNAME` in sysfs, never a node's letter, which moves from start to start), set its node read-only, read its ext
superblock, and say. It writes nothing and knows no device: names, label, port and word are arguments (`--help`).

## What it answers

One JSON line on standard output, the kernel log (`lpoco-root-finder: ...`) and, with `--port`, to whoever connects.
Its shape is `schema/report.schema.json`, made from the type `Report` (also the library's, for who reads the line) and
held to it by a test.

- `root`: a whole filesystem with our label, and its node's name.
- `no-root`, with why: `no-partition`, `several-partitions`, `no-ext-filesystem`, `other-label`, `needs-recovery`.
- `unread`, with why: something could not be read, so whether there is a root is not known.
- `sectors`: written and discarded, summed over every whole disk since the machine started; null when unreadable.

"A whole root" is what the superblock says: the writer of a root writes its first block last, so a label is there only
on a root written to its end. The finder does not check the filesystem.

Exit status: 0, 1, 2 for the three; 64 a wrong line. With `--restart PROGRAM --word WORD` it then runs
`PROGRAM --command WORD` (restart2) whatever it found, after at most `--listen-for` seconds; an answer of `WORD` on
the port ends that wait. Exit 3 means the restart did not happen. The port says nothing but the line and takes nothing
but the word.

## The release

The release `lpoco-root-finder-vVERSION` carries `lpoco-root-finder-aarch64-unknown-linux-gnu` and its `.sha256`.
`packaging/build-static.sh lpoco-root-finder lpoco-root-finder OUT_DIR` builds the same from a checkout.

**It has not run on a phone.**

Here a copy of lab-tools' `root-finder/` (branch builder/root-finder-crate), for the type the steps read its line with; it goes when
the crate is released and the steps name its tag.
