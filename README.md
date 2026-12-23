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
| `device.toml` | the phone as facts: transports, partitions, kernel, health |
| `procedures/` | what a keeper runs on the phone, as one command |
| `kernel/` | the kernel the phone runs: its topics (`topics.toml`) and its config |
| `patches/` | patches waiting for their home (kernel ones move to topic branches); nothing new goes here |
| `dt/` | device-tree audits, no phone needed |
| `parts/` | osfact's parts of the Debian root (schema: the `#:schema` line of each); `device.toml` `[[composition]]` says which the root takes |
| `rootfs/` | our own files for the phone, one folder a part, at the path they have on it |
| `debian/` | the two packages Debian lacks (firmware, sensor daemon), and the check in an arm64 root |
| `adsp/`, `sleep/`, `ui/` | trials on the phone: the ADSP, suspend and standby, switching shells (`ui/` goes when the shells do) |
| `provision/` | what a freshly flashed phone is given |
| `tests/` | checks by where they run: CI, the lab machine, the phone; and the phone's reports |
| `research/` | the material behind research rows, `research/ABOUT/DATE/` |
| `data/`, `queries/`, `records/`, `tables.toml`, `idealkb.toml`, `devicebase.toml` | the base: its rows, named queries and records, schema and pins |
| `docs/` | pages rendered from data/, for people |
| `LICENSES/` | the licence texts of others' work kept here |
| `bin/` | the base's small install and check scripts |

Never at the top: run logs, worktrees, copies of other repositories. Each folder's README says what belongs in it.

## Where surya stands

Speakers, both microphones, the earpiece, Wi-Fi, touch, the sensors, calls, SMS and mobile data have been measured
working. That was on the image the phone still runs: Nura v26.06 with the Sxmo shell, changed in place by
provisioning. Cameras, fingerprint and deep sleep do not work here, and GPS has not been tried. Each part with its
run and date: `tad q phone-stands`, and `data/`'s `parts` and `steps`.

That system is replaced, not kept beside a new one, by one
organized the way [google-walleye-lab](https://github.com/linux-phone-oco/google-walleye-lab) is: a bare Debian without
a shell, made by lab-tools' `osfact` from `device.toml` and declared parts, and a kernel assembled from topics. **Of
it, only a trial root is here** (core, way-back, the lab's way in over the cable; no health check, never on the phone): `parts/`,
`[[composition]]`, `procedures/pack-root.rs`. What is carried,
replaced and dropped, and the steps in order: research row `surya-on-debian` in [linux-phone-oco/docs](https://github.com/linux-phone-oco/docs); the queue:
`tad q next`.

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
watch` brings every report into `tests/results/DATE-TIME.jsonl` - one line per check, with its
linux-phone-oco/docs component, pass / fail / skip, a detail, and the run (device, time, kernel,
shell) - and files it into this base's `test_results`, the evidence that `parts` and `steps` cite.
`lpoco lab suite run` runs it now. A pass proves a part is there and set up; whether a person hears or
sees it is a witnessed test (a question with buttons on the desktop and the board).

## Provisioning

After a flash, `lpoco lab provision now` installs the packages in `provision/packages.txt` (
i2c-tools) over the PC's internet connection: the PC shares it only for the install - forwarding and
a masquerade rule in an nftables table of its own, all undone on exit - so a phone without Wi-Fi
set up still gets them.

## Licence

[0BSD](LICENSE). Patches to others' files and the UCM profiles keep their own licences, whose texts are in [`LICENSES/`](LICENSES).
