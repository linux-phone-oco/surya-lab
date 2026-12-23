# procedures - what a keeper runs on the phone

`attended-session.rs`: an attended session as one command on lab-tools' attended runner; `steps/`: its steps.

`way-back-to-the-kept-image.md`: the reflash of the system surya had before Debian, by a person at the lab machine.

`read-off-before-the-wipe.rs`: by a person with the phone on USB, everything only the phone holds read off it, then
one start from memory of the U-Boot image in its boot partition: `rust-script --force procedures/read-off-before-the-wipe.rs`.
Entry files are run with `--force`: rust-script does not see a change in `steps/` and would run an older build.
