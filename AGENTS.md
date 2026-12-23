# surya-lab - notes for agents

**Owner**: `surya-coordinator` - the lane coordinator of the POCO X3 NFC. It queues the lane (tad q phone-next, lane-next), starts the keeper, builder and research launchers and decides what needs no hands; the keeper (`surya-keeper`) holds the phone, the builder and research sessions never touch it.

Principles of linux-phone-oco, cited and never restated ([`tad q principles`](https://github.com/linux-phone-oco/docs) in docs): [as-good-as-android](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#as-good-as-android), [measured-not-claimed](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#measured-not-claimed), [mainline-first](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#mainline-first), [no-manual-steps](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#no-manual-steps), [rust-with-argenv](https://github.com/linux-phone-oco/docs/blob/main/docs/concepts.md#rust-with-argenv).

The device lab for the Xiaomi POCO X3 NFC (surya, Huaxing panel): flashing, provisioning, test kernels, tests.
Everything runs on the lab machine, never in an agent's own sandbox. **The phone is not in use and runs the old
system** (Nura v26.06 with Sxmo); what is below about flashing and provisioning is that system's. What replaces it is a bare
Debian from osfact, without a shell: docs' research `surya-on-debian`, and `tad q next` here.

- **Talking to the phone**: always through lpoco lab (linux-phone-oco/lab-tools), which reads this lab's
  `device.toml` - `lpoco lab phone sh` / `lpoco lab phone root` with the commands as a script on standard
  input (no nested quoting), `lpoco lab phone put`, `lpoco lab phone reboot`, or the MCP door `lpoco lab mcp`. It
  holds the phone for each change; the lab's hooks refuse a hand-written ssh to it (`lpoco lab guard`).
- **Secrets** stay on the lab machine, mode 600, never in this repository: `~/.config/surya-lab/`
  (`wifi-ssid`, `wifi-password`).
- **Images**: the stock Sxmo reference is `~/Projects/surya-audio/image-fresh-stock/...img` (a checked copy and the reflash: `procedures/way-back-to-the-kept-image.md`) and its
  device tree's sha256 starts `a43d069d0a49adcd`. Check a device tree's fingerprint before trusting a
  flash: a "reference" image once carried an old WCD test device tree (no sound card).
- **Flashing**: `lpoco lab flash now IMAGE BOOTLOADER`, with the manifest's fixes baked in; no depmod from the PC (it made Plasma
  boot-loop). The first boot of a fresh image is slow (it resizes the storage) - not a hang.
- **After a flash**: `lpoco lab provision now` (packages over the PC's connection, then Wi-Fi), then
  `lpoco lab suite put now --runner ...` (lab-tools' README): from then on the phone checks its own health
  120 s after every boot, by the manifest's `[health]` and its own checks in `tests/health/`, and
  `lpoco lab watch` gathers every report into `tests/results/` and the picture by itself.
- **Hardware testing** has run under Sxmo so far, so a result may lean on the shell's own services; a run says which shell it had.
- **A script that changes state needs explicit intent**: an argument it cannot run without
  (build-dtbs.sh KERNEL_DIR) or a verb (lpoco lab provision now). Run by accident, it must
  print its usage and change nothing. CI checks every script (syntax, shellcheck errors) on each PR.
- **Test kernels**: `lpoco lab kernel install NAME ...` then `lpoco lab kernel try NAME` (linux-phone-oco/lab-tools,
  reading device.toml) - proven live. One try by boot counting
  (proven on surya: the try is counted down on the ESP, and the next boot is stock by itself); a
  stalled initramfs saves its log to the ESP after 5 minutes and reboots (`log NAME` reads it).
  Never `pmos.debug-shell` on an unattended try: it halts the boot until someone continues it.
  WORKAROUND(kept-kernel-with-pmic-wdt): after any PMIC bite, boot only a kernel with pm8916_wdt - stands in for the kept kernel carrying the driver.
  WORKAROUND(surya-adsp-audio-boot-race): restarts the ADSP when the card is missing - stands in for the unread boot race (rootfs/sound/usr/libexec/surya-audio-heal); if the race is upstream's (the ADSP or the audio services) it goes through the fork-first path.

- **Record as you go** in this device's own base (data/, kept by tad): `ikb --help`, then `ikb help RECORD` - decisions with
  what was rejected, research, the backlog (`ikb backlog`; `ikb backlog-needs` for the phone's queue), the log, and
  the parts (`ikb part`: what is claimed of each part, its evidence and date - docs pulls them and derives the
  device's support status, so type nothing of it there). What helps every device goes to linux-phone-oco/docs. The
  record of the work itself is the commits and pull requests; land with `land` (or `landit`).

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
A page for people written whole by one query (its `md` column) is a composed page: `ikb composed-page --page docs/composed/NAME.md --query Q --about S --brief "..." [--param V]` records it, `ikb compose` writes every page from its query, and `ikb compose --check` (run it in CI after `tad canon`) fails when a page is not what its query writes - never a hand-kept loop; a base lists its pages in docs/composed/README.md, itself a composed page.
A value that comes from observing something - a version, a count, a state - is a field with the day it was observed and what it was observed from, or it is not stored and the query asks; a row never carries one without its age.
A decision never edited when it changes: a new one `--supersedes` it whole or `--amends` it in part, says who it binds (`--scope`) and the backlog item that carries it out (`--tracked-by`); `tad q decided` reads where each stands - superseded, in work, carried out, untracked - from that work.
<!-- idealkb:end -->
