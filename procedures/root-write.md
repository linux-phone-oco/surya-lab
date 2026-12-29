# A write of the root

surya runs our Debian from its storage. A write of the root puts another root of ours, or the same one again, on
`userdata`, and nothing else. `boot` keeps D (`[procedures.surya-default-boot]`), which is never written by it.
`write-day.rs` holds the checks, `image-install` (0.9.0) writes, `write.toml` declares the one partition. A keeper runs it
with surya's lease held and the phone on USB. The first write, which also put D into `boot`, is `first-write.md`.

`persist`, `modemst1`, `modemst2`, `fsg`, `fsc` and every partition but `userdata` stay as they are, `boot` among them,
and are summed before and after.

## Which root

- **The proven root** (`[procedures.surya-start-root-from-memory]`): what `--stage folder` takes.
- **The root on `userdata` now** (`[procedures.surya-on-userdata]`): what `--stage folder-back` takes, the way back.

`image-install` checks the plan's images against the folder's set; `write-day.rs` checks the folder's against the sums
`device.toml` declares, and says in `record.txt` which of the two roots the write to come puts there.

**The same root over itself** (the way back, run while nothing is at stake): steps 1, `--stage back`, then 3 to 7.

## Where the phone is left, moment by moment

D enters a root by the ext4 label `debian` and then `/sbin/init`; it checks no sum. "The word" is the restart into
fastboot.

| Moment | An unplanned restart from here | Way back |
|---|---|---|
| before `userdata`'s first block is cleared | D enters the root as it was | run the write again |
| cleared, or half written (the first block is written last) | D finds no root of ours: the word | the same plan again, or the way back's |
| written, the last read-back not heard | D would enter it; `--stage after` answers D's wait with the word | `--stage prove`; not equal: write again |
| proven and restarted | D enters the written root | `--stage home`, then the way back |

**Every write has its own folder and its own `before`**, and the baseline is named by that folder. A write that is cut,
or a phone taken back, goes on **the latest baseline**: no `before` again, and `before` refuses to write one over, or to
take one from a folder a write has run from. `before` also refuses until the way back's folder is there, holds the root
`userdata` has and is planned from the declarations as they are.

After the same root over itself, when the new root follows is decided by what that first write showed: read back, started
from storage, its health at the end.

## The day's commands

One built file (`cargo build --release --locked --manifest-path tests/write-on-virtual-disks/Cargo.toml --bin
write-day-as-kept --bin day-before`), run from the worktree it was built in (it finds `device.toml` there), never
rebuilt between the steps. `cargo run` resolves nothing anew with `--locked`; `rust-script` would.

1. `--stage folder-back`: the folder of the root on `userdata`, planned with `--put-back`. Run its command with `--dry-run`.
2. `--stage folder`: the folder of the proven root, made current, planned.
3. `--stage before`, then `--stage compare` once (surya in fastboot).
4. `image-install run now --plan DAY/install-write.toml --partition userdata --dry-run`, read line by line.
   For the way back's folder the plan is `install-write-put-back.toml`: it asks the battery like the other, and goes on
   where the floor is not passed (a half-written `userdata` is worse off refused).
5. Hold the lab machine awake and see the hold (below, "The app must be able to die"). Then, in a second shell, `--stage after`.
6. The command of 4 without `--dry-run`. `after` compares, proves `userdata`, reads in `install.log` that it was written
   since it started (the discard, the zeroes over it and the new first block, each ended with status 0), and only then
   restarts surya into the root. image-install, when done, leaves surya in W, which lapses within 115 s; D starts from storage and
   waits, and `after` answers it.
7. `--stage health`, then `--stage reboot` twice.
8. When all passed: `[own_system]`, `[procedures.surya-on-userdata]` and `write.toml`'s way-back file move to the new
   root in one commit, prepared beforehand.

## The app must be able to die

A run of the day outlives the app that started it, in a scope of its own, and keeps the pipes of a session that is
gone. The day's program then falls at its next printed line (a panic), so `after` would compare and prove nothing.
`image-install` (from 0.7.1) and the day's program (lpoco-attended from 0.48.1) each hold their own output and are
made to go on when their caller dies. No real write has run without the bridge, so it stays: **every command of the
day**, both alike, is started in a scope of its own with its time limit inside it, and run over a bridge: its words
into a file, read from a second call. `RUN` is a folder of the day on disk, one
name a command:

```sh
systemd-run --user --scope --quiet -- timeout 9000 CMD > "$RUN/NAME.out" 2>&1 < /dev/null   # the first call
tail -f "$RUN/NAME.out"                                                                     # the second
```

- **The limit goes inside the scope.** A `timeout` in front of the programs' own step stays in the app's scope, and it
  passes a TERM on to its child: a stop of the app's scope would cut the write after all. It is there against a hang
  only, 9000 s being longer than any command of the day: a limit that runs out in a write is a cut write.
- **It holds** where `ls -l /proc/PID/fd/0 /proc/PID/fd/1 /proc/PID/fd/2` shows `/dev/null` and the file, no `pipe:`
  or `socket:`, for the day's program and for `image-install`, seen while each runs.
- **It has left the app** where `cat /proc/PID/cgroup` shows a scope that is not the app's, for `timeout` and for both
  programs. A program held to the agents' CPUs also steps on into a scope named for it, seen before block 0 matters:
  `systemctl --user list-units 'image-install-run-*' 'lpoco-attended-run-*'`.
- **Tried with a harmless command** (`sh -c "echo began; sleep 40; echo ended"` for `CMD`, 2026-12-29), the calling shell
  in a scope standing in for the app's: `timeout` and its child were in a `run-*.scope` of their own with `/dev/null`
  and the file on 0, 1 and 2; a TERM to the calling shell ended the shell and the child ran to its end; so it did when
  the stand-in's whole scope was killed. A TERM to `timeout` itself ended the child (status 143). Not tried: the day's
  programs started this way; on write 1, with `timeout` in front, each was seen in a scope of its own.
- **The lab machine is held awake by the keeper for the whole write, `after` included.** The day's program holds it only
  while a stage runs, and in `after` only once D has been answered; `image-install` takes no hold of its own. So while
  `userdata` is written nothing else holds it. Taken before step 5 (`--stage after`), in a unit that outlives the app:

  ```sh
  systemd-run --user --unit=surya-write-awake --collect \
    systemd-inhibit --what=sleep:idle --who="surya write day" --why="userdata is written" sleep 8h
  ```

  Seen, before step 6, or there is no write:

  ```sh
  systemd-inhibit --list --no-pager | grep 'surya write day'
  # surya write day 1000 USER PID systemd-inhibit sleep:idle userdata is written block
  ```

  Ended after step 7, or after a way back: `systemctl --user stop surya-write-awake`. A line gone before then (the 8 h
  over, the unit stopped) is taken anew before anything else is run.
- **What happened is read from files**, not from a session, and a command's exit status is lost with the app: `NAME.out`
  (a stage that went through ends in `steps passed`), the stage's `--log`, `record.txt` and `install.log` in the day's
  folder. `PANIC` in the `--log` after `terminal : what the run says is not read any more` is a program that fell at a
  printed line: it says nothing of the write. Whether `userdata` was written is read in `install.log`, and whether it is
  right by `--stage prove`.

`day-before app-dies` shows this with the writer virtual. Its control `app-dies-no-bridge` expected `after` to fall
without the bridge. With lpoco-attended 0.48.0 it fell (2026-12-29); with 0.48.2 it went on past its printed lines and
asked for the writer's start, where the case ends it, so that it came to its end is not shown, and the case fails
until its expectation is changed. Not shown either: what the app's death does to a real session.

**D never answered** (nothing alive says `bootloader` at its wait of 45 s): with a whole root on `userdata`, proven or
not, D enters it, and falls back to fastboot at 300 s only where that root writes no lease. With no root of ours
(cleared, or half written) D goes to fastboot by itself.

**Why the log is read.** When the root written is the one that was there already, every sum is equal whether anything
was written or not.

## The way back

The new root is not well, or a write is to be taken back: `--stage home` (from the written system) or nothing (surya is
already in fastboot), `--stage back`, then the command of 4 for that folder, `--stage after` beside it, and 7. Its
folder is made and planned before the write, so that nothing is built while the phone waits.

## When a run is cut

- image-install ended by itself or was stopped: what it says is read first. It restarts by the word after a failed check
  before anything changed. A W left holding: `--stage leave`.
- `userdata`, at any point: `--stage after` is beside it. **Stop the tool and do not run `leave`**: W lapses (115 s, or
  180 s from its start), D starts, `after` answers its wait and reads the partition. Not equal: the same run again, or
  the way back.
- `after` itself ended once image-install's run has written: go on with `--stage prove`, never `after` again. A new
  `after` marks the log at its end, and then neither it nor `prove` can show the write; it fails to the safe side, and
  costs a second write.
- **The battery under the floor** (`[health] battery_floor_mv`). The plan of a write refuses in fastboot with nothing
  written; `after` beside it waits for a D that will not come (`word_wait`), so it is stopped, and a half-written
  `userdata` is not written again on that plan. The way back's plan goes on whatever the battery answers, but `after`
  and `prove` start W only above the floor: what it wrote is unproven until the battery is up again (D is told the word
  first, so surya stays in fastboot). Whether surya charges there is not known.
- **The way back's plan is for a `userdata` that is not whole.** Where it is whole (the same root over itself, or a root
  that is only unwell) the keeper reads `getvar battery-voltage` first and charges where it is under the floor.
- A phone that shows neither fastboot nor a system: hold Volume Down and Power until the screen says FASTBOOT.

## What the phone has shown, and what not

Write 1 by this page, the root on `userdata` over itself (2026-12-29): discarded UFS blocks read as zeroes (six places of
16 MiB between 600 MiB and 107 GiB, never written since); `after` beside the write told D the word, found `userdata`
and 74 partitions equal and the write in `install.log`, and restarted into the root; two more restarts came back by
themselves, healthy.

Not shown on the phone: a new root found on storage and started, D's fall back from it, a cut, a lost write cache. The
virtual cases (`tests/write-on-virtual-disks`, `day-before`) run the day's program and the pinned `image-install` over a
machine laid out as the phone.
