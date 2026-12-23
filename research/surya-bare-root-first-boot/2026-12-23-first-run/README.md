# What the old system gave of its pstore after surya's first start from memory

`first-last-words.txt` is the run's own file, byte for byte (surya-keeper's run of 2026-12-23, research
surya-first-from-ram): neither `/sys/fs/pstore` nor `/var/lib/systemd/pstore` held a file, so the only line is the
unmatched pattern. The tests of `procedures/steps` read it as the empty case. It holds nothing of the phone's own.
