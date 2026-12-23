# procedures - what a keeper runs on the phone

`attended-session.rs`: an attended session as one command on lab-tools' attended runner; `steps/`: its steps.

`first-start-from-memory.md`, `small-image.md`: the plan of the first start of our own, and what its image holds.

`pack-small-image.rs`: on the lab machine, no phone: the small image packed twice from the kept kernel:
`rust-script --force procedures/pack-small-image.rs`.

`start-from-memory.rs`: by a person with the phone at its fastboot screen: our small image started from memory twice,
the old system seen back each time; nothing is written: `rust-script --force procedures/start-from-memory.rs`.

`way-back-to-the-kept-image.md`: the reflash of the system surya had before Debian, by a person at the lab machine.

`read-off-before-the-wipe.rs`: by a person with the phone on USB, everything only the phone holds read off it; it only
reads: `rust-script --force procedures/read-off-before-the-wipe.rs`.
Entry files are run with `--force`: rust-script does not see a change in `steps/` and would run an older build.
