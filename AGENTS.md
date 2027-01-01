# surya-lab - notes for agents

**Owner**: `lane-coordinator--surya--owner` - the lane coordinator of the POCO X3 NFC. It queues the lane (`tad q
phone-next`, `lane-next`), starts the keeper, builder and research sessions and decides what needs no hands. The keeper
holds the phone; builder and research sessions never touch it.

Principles of linux-phone-oco, cited and never restated ([`tad q principles`](https://github.com/linux-phone-oco/docs) in docs): [as-good-as-android](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#as-good-as-android), [measured-not-claimed](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#measured-not-claimed), [mainline-first](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#mainline-first), [no-manual-steps](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#no-manual-steps), [rust-with-argenv](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#rust-with-argenv).

The lab of the Xiaomi POCO X3 NFC (surya, Huaxing panel). Everything runs on the lab machine, never in an agent's
own sandbox.

## Where the lab stands

How it stands now, each claim with its record: [docs/composed/stands.md](docs/composed/stands.md), written from the
summary `debian-on-surya` (renewed when a candidate becomes the proven root; a test holds it). The old system
is gone from the phone (2026-12-28, research `surya-first-write-done`); what is still true of it is at the end of
`procedures/way-back-to-the-kept-image.md`. The queue: `tad q next`. Map: README.md.

## How work is done

- **Text taken off a phone or the lab machine is committed with stand-ins**, gathered health reports too: `make mask`
  puts them in (this lab machine keeps the map), `make tidy` and CI refuse the rest without printing it.
- **Kernel**: topic branches of linux-phone-oco/linux, listed in `kernel/topics.toml` and assembled by rhizoid; the
  config is `kernel/surya.config`. A change is a commit on a topic, never a patch file here.
- **Root**: osfact parts (`parts/`, a file's text in its part; `rootfs/PART/` holds only what is not yet a part), taken by `device.toml` `[[composition]]`. A part
  is proven only by a run on the phone, which it then names. What Debian lacks: `debian/`.
- **Packers**, on the lab machine, no phone: `procedures/pack-root.rs` (the root), `procedures/pack-small-image.rs`
  (the small image), `debian/pack-kernel.sh` and `debian/build-packages.sh`.
- **The small image and its start**: `procedures/small-image.md`, `procedures/first-start-from-memory.md`;
  `procedures/start-from-memory.rs` starts it from memory, with a petter that restarts the phone when the lab machine
  goes quiet. Nothing is written to the phone.
- **Releases are pinned** in `device.toml` and `procedures/steps/Cargo.toml`; the osfact pin of the root moves by
  rhizoid, asked of orchestration for one named release.
- **A procedure is one command**, its steps in `procedures/steps` (Rust), tested without the phone; run with
  `rust-script --force`. A script that changes state takes an argument or a verb it cannot run without.

## Gates

- **The phone** is the keeper's: it runs a phone step under the phone's lease and a go that names the image by sha256,
  with measured conditions and lettered outcomes (decision `2026-12-23-surya-runs-its-own-phone-steps`). Builder and
  research sessions never touch it. The author gives the go for writes, and his hands, eyes and ears.
- **Which phone**: surya answers `product: surya` and `serialno: fcbd04b4` in its bootloader. Another phone (walleye)
  may be on the lab machine: ask the product before anything is started or written. Nothing is written over fastboot
  by the lab's tools but by the way back's two writing stages, to `boot` and `userdata`, once our own write has begun and on
  the coordinator's go (decision `2026-12-24-surya-fastboot-writes-by-the-way-back`).
- **The running system** is reached only through `lpoco lab` (`lpoco lab phone sh` / `root` with the commands on
  standard input, `put`, `reboot`), which reads `device.toml`; its hooks refuse a hand-written ssh. Paths that hang
  this phone when read are `[[hazard]]`.

## Kept outside git, on the lab machine

`~/.local/share/devlab/xiaomi-surya/`: `way-back/` (the kept images), `kernel/`, `packages/`, `root/`, `small-image/`,
`tools/` (lab-tools' released programs), `read-off/` (private). A clone or worktree reaches two of them by links it makes
itself, `build/images` and `build/packages` (`ln -s`, the lines in `device.toml`); `tools/` is named whole. Secrets: `~/.config/devlab/xiaomi-surya/`, mode 600, never in this repository. `~/Projects/surya-audio` is the
old build area with the first copies of the way back (item `surya-audio-cleanup`).

## Recording and landing

Record in this device's own base (data/, kept by tad): `ikb --help`, then `ikb help RECORD` - decisions with what was
rejected, research, the backlog (`ikb backlog-needs` for the phone's queue), the log, and the parts (`ikb part`: what
is claimed of each, its evidence and date - docs pulls them and derives the device's support status). What helps every
phone goes to linux-phone-oco/docs. Land with `land`, from a worktree of your own.

<!-- idealkb:begin - kept by grenudi/ideal-knowledge-base at the release idealkb.toml names: change it there -->
## Finding what is known
Ask a query; never read `data/` or `docs/` to answer - they are the database's files and the pages for people.

| To know | Ask |
|---|---|
| how a subject stands, then all that is known of it | `tad q about --subject S` (`--whole true` for every record in full; `tad q about` lists the subjects, and where a summary is due) |
| the work ahead (an item closed without doing is `--status dropped`, with its note: why, and whose word) | `tad q next` (`--about S` for one subject) |
| what you may take now, and why the rest may not | `tad q ready --for keeper\|builder\|research` (`--show ready` for the picks only) - the one picking query; a brief names it and carries no picking SQL. An item `--witness person` is skipped ("needs a witness") until a person's go is open: `ikb backlog-go --id ID --until "$(date -Is -d +1hour)" --outcomes "if X then it proves Y"` (a go lists its outcomes; they go into the item's note; `--image-sha256` names the image the go covers, exactly 64 lowercase hex, kept as the item's own field `image_sha256` for a gate to read). An item with no rank shows `finding: unranked` and comes first, not last |
| the author's turn as said, with the moment, tied to what it led to | `ikb turn --at "$(date -Is)" --text "his words verbatim" --about ID [--after TURN_ID]` - the base of the question's owner keeps it; `tad q about ID` and `tad q recent` show it |
| a thing, its kind, and its answers to the eleven questions (which are left) | `ikb thing --title T --kind K [--level kind\|variant\|one]`, `ikb answer --thing ID --question q-which --says "..."` (or `--to ROW`; not known yet is said: `--says "not known yet"`), then `tad q unanswered [--thing ID]`; the kinds and the questions are rows (`tad q row --id q-why`), never copied into a skill |
| how far what we send has got, per target and stage | `tad q upstreaming` (`--upstream U`); `tad q upstreaming-counts` for the totals |
| where something is said | `tad q find --text WORDS` |
| one record whole | `tad q row --id ID` |
| what was recorded lately | `tad q recent` (`--days N`) |
| anything else | `tad statements`: every query and record, with its parameters |

At a task's start ask only about its subject (`about --subject S`, or `next --about S`) and act. Every
answer gives each record by its brief, its one line. Read deeper - `row --id`, `--whole true`, a file past
its first paragraph, another subject, `tad statements` - only when a step needs more. Long answers read best
with `--format csv`.

## Recording
Record with `ikb` (`sh bin/install-ikb.sh` once installs it): `ikb --help` lists the records of this base, one line each; `ikb help RECORD` gives the one you need, its options written from `records/*.sql`. Then `ikb RECORD --option value`: long text from a file or stdin (`--found @-`), the id made from the brief, canon done after - never SQL, never by hand. A .sql file of queries/ or records/ is laid out by `tad fmt` (sql-formatter under the folder's `.sql-formatter.json`, the same every time); the ones ikb lays are laid out already, so a base's `tad fmt` leaves them as they are. Each record names what it is about (`--about`) and, for a decision or a research, its brief (the record in one line; the title is the brief of the rest), then land. A change to a row no record covers (a status, a wait, a field of a decision, a source taken away): `ikb set TABLE --key K --field NAME=VALUE`, `ikb remove TABLE --key K` - checked, never `tad sql`. Where `tad q about` says a summary is due for a subject you recorded into, renew it: `ikb summary --about S --says ...` - how it stands now, naming the records that carry it.
A purpose's name is its record's id: made without a date it is cut at 24 characters and said on a line `name ID`; an agent working on it is called ABBR--ROLE--DOMAIN--PURPOSE, which `ikb name --role R --purpose ID [--domain D]` prints (DOMAIN is this repository, or a lane by `--domain`; ABBR is one part per name part: initials, a thing's `--abbr` kept whole - ideal-knowledge-base is ikb).
A thing there are many of with one shape is a row; prose read once in order is a file (README, this entry,
a brief), and a file opens with its own brief: its first paragraph says what it holds. Research is both: its finding a row, its own material - notes, excerpts, measurements - a dated
folder the row names (`--material auto` makes `research/ABOUT/DATE/`); redone, a new row `--supersedes` the old.
Work headed to others (a patch, finding, correction or question for a project, list, wiki, standard, person or another base) is an upstream item: `tad q upstream` shows where each stands; record with `ikb upstream-item --from-work ID`. A prepared series, its cover letter and send notes go in `upstream/DESTINATION/ITEM/` (`--file auto` makes it), or the base's own place for them - any path in the repository, a file or a folder (a contributing base keeps a round's drafts in `actions-taken/N-NAME.md`); never `research/`, which keeps only the material behind it. A patch carried in a fork until its upstream has it names the fork (`--carried-in FORK-ID/BRANCH`; the fork is an upstream of its own: `ikb upstream --fork-of ORIGINAL`); `tad q carried` says which to keep and which to drop at the next rebase. Its tag column - UPSTREAM, FROMGIT, FROMLIST, OURS - is how far the patch has travelled, read off the item's state; the fork's commit subjects carry it as `FROMLIST(item-id): subject` (`bin/check-fork-tags.sh BASE REPO RANGE` finds one that disagrees). A workaround standing in for an upstream fault is marked `WORKAROUND(item-id)` in place and its place goes in the item's `--local-ref`; it ends when the item lands. Move an item on as the replies come (`ikb upstream-state --state accepted --reviewed-by "Name"`), never leave it as it was sent.
A page for people written whole by one query (its `md` column) is a composed page: `ikb composed-page --page docs/composed/NAME.md --query Q --about S --brief "..." [--param V]` records it, `ikb compose` writes every page from its query, and `ikb compose --check` (run it in CI after `tad engine` and `tad canon`; it needs tad's engine installed) fails when a page is not what its query writes or a page under docs/composed/ or one the base's `.composed-pages` lists (every page compose wrote, a path a line; commit it) is named by no row (compose takes that one out, whether it stands in docs/composed/ or in docs/) - never a hand-kept loop; a base lists its pages in docs/composed/README.md, itself a composed page (query page-index); `ikb record`, `ikb set` and `ikb remove` rewrite the pages after canon, so none stands behind its rows. A base that keeps its own tables.toml declares the composed_pages table itself (the release lays none of it). A conflict in a composed page is never merged by hand (a base marks the pages it generates in its own `.gitattributes` lines: `docs/composed/** merge=binary linguist-generated=true`, only where it has such pages): where the base declares `make land-regen`, land takes main's side and writes the page again, so that target runs `ikb compose`.
What docs/ holds: pages for people and never an answer for an agent, which asks a query. They are composed pages only (`docs/composed/`), written by `ikb compose`; tad has had no render since 2026-12-11, so a page headed "Generated from data/ by tad" is old and `sh bin/drop-rendered.sh` takes it out (one a README names stays until it is a composed page). A base's docs/README.md says this and no more.
A value that comes from observing something - a version, a count, a state - is a field with the day it was observed and what it was observed from, or it is not stored and the query asks; a row never carries one without its age.
A decision never edited when it changes: a new one `--supersedes` it whole or `--amends` it in part, says who it binds (`--scope`) and the backlog item that carries it out (`--tracked-by`); `tad q decided` reads where each stands - superseded, in work, carried out, untracked - from that work.
<!-- idealkb:end -->
