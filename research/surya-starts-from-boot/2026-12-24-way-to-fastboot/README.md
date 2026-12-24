# The image that shows the way to fastboot, rehearsed in a virtual machine (2026-12-24)

`boot-surya-word.img` ad7e58277035cb7a84faf5a2379984af97962ef483f05e82b3da36968d03e894: its packed ramdisk and the
kept proven/1 kernel on QEMU 11.1.2 `-M virt`, with `run.sh` (in a private network, no way to a phone). The disk has a
partition table with a partition named `userdata` whose first 2 KiB are those of the old system's image
(`root-finder/tests/fixtures/head-old-userdata.bin`), 4096-byte sectors over USB storage.

What differs from the phone, all the machine's: an e1000 card named `usb0` and given its address at once (with no USB
controller the init would set it only after its 60 s wait), a PCI serial port as the watchdog (`petter-wrapper`,
`overlay.spec`), and the `usb-storage` module for the disk.

Seen (`console-words.txt`, `line.txt`): the finder said `no-root`, `no-ext-filesystem`, no sector written or
discarded; the line was read over the network and the word answered; `restart2` restarted the machine with
`reboot: Restarting system with command 'bootloader'`.

Not shown: the bootloader, what it does with the word, the USB gadget, the real watchdog, surya's storage.
`init-as-generated.txt`: the init lab-tools' generator writes for this image's `[[boot.start]]` (a test reads it).
