---
what: the bring-up lab of the Xiaomi POCO X3 NFC (surya, SM7150) - mainline Linux on it as a daily-driver phone
kept by: surya coordinator (the lane); records by every role working on surya
records in: this repository's own base (data/, through ikb); what helps every phone in linux-phone-oco/docs
branches: ROLE/WHAT (keeper/, builder/, research/, coord/), one change each, deleted when landed
project map: linux-phone-oco/docs MAP.md
---

# surya-lab

## Map

| folder or file | what it is |
|---|---|
| `device.toml` | the phone as facts: transports, partitions, kernel, health, and the values the procedures read |
| `procedures/` | what is run for surya, each as one command; their steps in the one crate `procedures/steps` |
| `root-finder/` | the program an image runs before it enters a root: is there one of ours on the partition of this name; a copy of lab-tools' `lpoco-root-finder`, gone once that is released |
| `kernel/` | what surya's kernel is made of: its topics (`topics.toml`) and its config |
| `parts/` | osfact's parts of the Debian root (schema: the `#:schema` line of each); `device.toml` `[[composition]]` says which the root takes |
| `rootfs/` | our files of the parts not yet osfact parts (a part in `parts/` holds its own files' text), at the path they have on the phone |
| `debian/` | the packages Debian lacks (firmware, sensor daemon), the kernel's package, and the check in an arm64 root |
| `tests/` | checks by where they run: CI, the lab machine, the phone |
| `research/` | the material behind research rows, `research/ABOUT/DATE/` |
| `data/`, `queries/`, `records/`, `tables.toml`, `idealkb.toml`, `devicebase.toml` | the base: its rows, named queries and records, schema and pins |
| `docs/` | pages rendered from data/, for people |
| `LICENSES/` | the licence texts of others' work kept here |
| `bin/` | the base's small install and check scripts |

Never at the top: run logs, worktrees, copies of other repositories. Each folder's README says what belongs in it.
A kernel change is a topic branch of the kernel fork, never a patch file here.

## Where surya stands

The phone runs the old system (Nura v26.06 with the Sxmo shell, changed in place) and is not in use. There,
speakers, both microphones, the earpiece, Wi-Fi, touch, the sensors, calls, SMS and mobile data have been measured
working; cameras, fingerprint and deep sleep do not work, and GPS has not been tried. A result from that system may
lean on its shell's own services. Each part with its run and date: `tad q phone-stands`, and `data/`'s `parts` and `steps`.

Nothing more is tried on it (decision `2026-12-23-surya-old-system-gets-no-more-work`). It is replaced by a bare
Debian without a shell, made by lab-tools' `osfact` from `device.toml` and declared parts, with a kernel assembled
from topics. **Of it, the root and the small image are here**; the root has not run on the phone. What is carried,
replaced and dropped, and the steps in order: research row `surya-on-debian` in
[linux-phone-oco/docs](https://github.com/linux-phone-oco/docs); the queue: `tad q next`.

Kept of the old system until the wipe (item `surya-bare-root-default`): the way back ([procedures/way-back-to-the-kept-image.md](procedures/way-back-to-the-kept-image.md)),
the read-off (`procedures/read-off-before-the-wipe.rs`), and in `device.toml` `[connection]`, `[images]`,
`[procedures.surya-read-off]` and the pstore paths the start from memory reads it back by.

## Where surya differs from google-walleye-lab, on purpose

Both follow one way of work: facts in `device.toml`, parts for osfact, a kernel from topics, each try one program.

| surya | because |
|---|---|
| no second slot and no `boot-chain.toml`: the way back is a kept image on the lab machine | one `boot`, one `userdata`; nothing is written to the phone before the wipe (`[fastboot]` has no `writes`) |
| no reference system kept on the phone, no `[connections.*]` | the old system goes with the wipe; Android is not on it |
| a start from memory that fails lands on the old system | it is still what the storage holds; after the wipe the fall back goes to the bootloader (`procedures/first-start-from-memory.md`) |
| the kernel's base is sm7150-mainline's tree, not mainline | mainline does not have this chip's board (`kernel/README.md`) |
| `debian/` builds the packages here | firmware that may not be passed on and a patched sensor daemon, which Debian lacks |

## The base

This lab has its own open base (tad, `data/`): its queue, tries, measurements, decisions,
research and parts. `make setup` installs tad and `ikb`; `ikb --help` lists what can be recorded, `ikb help RECORD`
how. The standing tables follow [grenudi/ideal-knowledge-base](https://github.com/grenudi/ideal-knowledge-base)
(`idealkb.toml`); the device's own are in `tables.toml`. Fill the device (`ikb device ...`) and declare what is
claimed of each part (`ikb part`: status, evidence, date) - [linux-phone-oco/docs](https://github.com/linux-phone-oco/docs)
pulls `parts` (contract in `devicebase.toml`) and derives the device's support status from them; it types nothing of
its own. The phone's queue is `tad q phone-queue`, its keeper's next item `tad q phone-next`; `lpoco lab gather` files runs
with the `test-run` record.

## Rules

- A tool is not done until it has been run from a fresh clone: the first versions of these each had
  a bug that only running them found (a parser that stopped at the root node; `dtc` killed by
  `| head`).
- Never pipe a tool's output into something that can exit early when the tool must finish writing.

## Tests

The phone checks its own health 120 s after every boot (lpoco lab's suite: the generic checks of
linux-phone-oco/lab-tools, surya's own in `tests/health/`, and the manifest's `[health]`); `lpoco lab
watch` brings every report onto the lab machine, `~/.local/state/devlab/xiaomi-surya/reports/DATE-TIME.jsonl`, never into
git - one line per check, with its
linux-phone-oco/docs component, pass / fail / skip, a detail, and the run (device, time, kernel,
shell) - and files it into this base: a `test_runs` row for the run and a `test_results` row for each check, the
evidence that `parts` and `steps` cite.
`lpoco lab suite run` runs it now. A pass proves a part is there and set up; whether a person hears or
sees it is a witnessed test (a question with buttons on the desktop and the board). The checks were written on the
old system; making them Debian's is item `surya-health-checks-for-debian`. The new Debian root carries lpoco-health with
those of the checks that are true of it (`parts/lab/health.toml`), run over ssh by `lpoco-health`.

## Licence

[0BSD](LICENSE). Patches to others' files and the UCM profiles keep their own licences, whose texts are in [`LICENSES/`](LICENSES).
