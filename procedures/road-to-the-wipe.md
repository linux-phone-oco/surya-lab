# The road to the wipe

What must be shown before Debian is written to surya as its only system (item `surya-bare-root-default`), each point with
its proof and who does it. Every run on this road is from memory: nothing is written to the phone, a bad try costs a
restart, and none of them needs a word from the author. The state of each point is its item's, not this page's:
`tad q row --id ITEM`; what may be taken now: `tad q ready`.

## Shown

| Point | Shown by |
|---|---|
| surya starts our image from memory, and it restarts by itself when its lease lapses | runs of 2026-12-23, research `surya-lease-lapse` |
| Debian starts from memory, up in 24 s, health check without a fail, ends by command, the old system back | research `surya-root-from-memory` |
| The phone goes from its old system to fastboot by command | research `surya-restart2-reaches` |
| What only this phone holds has been read off | item `surya-read-off-before-the-wipe` |
| The way back's files lie on two devices, sums equal | research `surya-way-back-two-places` |

## To show

**The order** (docs decision `2026-12-23-one-lab-layout-and-the-flow-to-the-default`), one change per step: 1, 2 and 4 in one
root, since they are what judges every later run; then 15, only the kernel changed; then 6; then 17, the first change to go
the whole way; then 7 to 11, once lab-tools has the shared parts they stand on. 12 to 14 go beside them.

| | Point | Item | Proof | Who |
|---|---|---|---|---|
| 1 | The health check runs by itself after each start | `surya-health-scheduled` | its timer fires in the root on the phone | a surya builder, then a keeper |
| 2 | The root knows the time, with nothing kept across starts | `surya-root-clock` | a report stamped with the right date, the time given by the lab machine; never earlier than the root's own build date | a surya builder, then a keeper |
| 3 | The suite reads Debian's packages | `surya-pieces-on-debian` | `lab-pieces` names what dpkg has, and says "not known" where it cannot ask | lab-tools |
| 4 | A write to the phone's storage would be seen | `surya-storage-check-wider` | the written-sectors counters equal before and after each run | a surya builder |
| 5 | The old system read as the reference | `surya-old-as-reference` | the numbers Debian's parts are compared with, in research | a keeper, by reading only |
| 6 | Debian holds for an hour and over three starts in a row, falls back when its lease lapses, refuses a password | `surya-root-hour` | the run's lines for each | a keeper |
| 7 | Touch, with the marked firmware package | `surya-part-touch` | `touch-device` passes | a surya builder, then a keeper |
| 8 | Sensors | `surya-part-sensors` | `motion-and-light` passes, no crash of the ADSP | the same |
| 9 | Sound | `surya-part-sound` | surya's own microphones hear its speaker and earpiece, and hear nothing with the amplifiers off (no microphone is plugged into the lab machine); needs lab-tools' sound checks without a session | the same, and lab-tools |
| 10 | Wi-Fi and Bluetooth, nothing written to storage | `surya-part-wifi` | both checks pass, a scan sees networks, the counters of point 4 | the same |
| 11 | The modem seen, without a SIM, nothing written to storage | `surya-part-modem` | `modem-seen` passes | the same |
| 12 | Debian written to a named partition and read back | `surya-write-read-back` | whole on a virtual machine's disks laid out as surya's, wrong names and sizes refused | lab-tools (docs `osfact-writes-a-phone-without-slots`), tried by surya |
| 13 | Debian starts by itself, and goes to the bootloader when it does not come up | `surya-starts-from-boot` | in a virtual machine: a good root, a failing one, a hanging one; on the phone, our image reaches fastboot by the word | a surya builder, then a keeper |
| 14 | The way back rehearsed as far as it goes without a write | `surya-way-back-rehearsed` | its dry run lists exactly two writes; sizes and sums read; whole on a virtual machine's disks | a surya builder, then a keeper |
| 15 | Proven/1: the kernel is the base alone, the topics join with the check that covers them | `surya-kernel-proven` | the root starts on it, no check worse, `96-composed-base` passes | a surya builder, then a keeper |
| 16 | The recovery partition looked at as a second start | `surya-recovery-second` | what is on it, its size, and what is known of the bootloader's way into it, by reading only | a keeper |
| 17 | The console's font readable, by the shared part | `surya-part-console` | `console-readable` passes; no hand and no radio needed, so it comes right after 1 to 4 | a surya builder, then a keeper |

Points 12 to 14 need nothing from 7 to 11 and go beside them. If 10 or 11 turns out to need a write to the modem's
partitions, that is asked by itself and holds up no other point.

**What is written at the end is the newest proven composition** (the author's word of 2026-12-23, docs decision
`2026-12-23-the-default-is-the-newest-proven-composition`): it starts with the parts of the first Debian run and grows by
one change per run from memory, each part naming in `device.toml` the run that proved it. A change that did not pass is not
in it. After the wipe every later one goes the same way.

## Then the one question

When every item above is done, the author is asked once: **may surya's old system go?** With the question, on one page:
- what is written: `boot` and `userdata`, the two files with their sums, nothing else;
- what Debian does as well as the old system, what it does better, and what it does not do yet, by the numbers of point 5;
- what will be gone: the screen's interface. The Debian root has none: after the wipe surya is a phone for the lab
  until an interface is chosen, and that choice is the author's;
- the way back, how long it takes, and what it cannot bring back: everything in the old system's `userdata`.

After the go: the SIM back in, a cable in the headphone jack and a hand over the proximity sensor, in one moment
(`surya-sim-back-measured`, `verify-headphone-mic-earpiece`, `sensors-proximity-cover-witnessed`).
