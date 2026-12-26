# D's init as the unreleased shared init writes it (2026-12-24, lab machine, no phone)

`init-as-packed.txt` is the `/init` taken from D's ramdisk, packed in a scratch copy of this repository by
`pack-small-image.rs --stage default` with `lpoco-bringup`, `lpoco-lease-petter` and `lpoco-root-finder` built from
lab-tools branch `builder/bringup-boot-root` at 794ac540, which is not released. The pins of that copy were filled with
the built files' sums; this repository's are not. The packer's checks passed: the ramdisk holds the three tools and the
overlay module, the header is `[boot]`'s, and two packings are the same bytes. Nothing of it was started anywhere, and
nothing was written to the lab's folders for this phone. The bytes D is written from are a later pack, with the
released tools.

What it shows that the released D still needs a look at: the init offers its shell (telnet on the gadget's address, and
the serial port) until it hands over, while the finder waits too. The design asks for none in a flashed image
(research `surya-default-boot-design`), and lab-tools 794ac540 has no key for that.
