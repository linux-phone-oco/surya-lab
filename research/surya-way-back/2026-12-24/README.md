The kept image (202298d9...) started in a virtual machine on the lab machine, 2026-12-24, to see how far a machine that is
not the phone takes it. `vm-start-of-the-kept-image.txt`: the console's lines. `loader-entry-used.conf`: the one change
made to the copy, its loader entry's options (serial console instead of the splash).

    qemu-system-aarch64 11.1.2 -M virt,acpi=off -cpu cortex-a76 -smp 4 -m 4096 -bios edk2-aarch64-code.fd
    -device qemu-xhci -device usb-storage,logical_block_size=4096,physical_block_size=4096  (the image, padded to 6 GiB)

acpi=off: the image's kernel takes a device tree only.
