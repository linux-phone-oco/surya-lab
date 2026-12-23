# surya's recovery partition and misc, read 2026-12-23

By reading only; the phone was not started into the recovery. Header and ramdisk from the read-off's copy
(`~/.local/share/devlab/xiaomi-surya/read-off/2026-12-23/recovery.img`), its sha256
1da4c2593b30331f5a391fbc47d2dabfa5a6d31e864af7c728afd8daffae9109 equal to the partition's at 20:21 UTC.

| partition (by label) | node at this start | size in bytes |
|---|---|---|
| recovery | sda8 | 134217728 |
| boot | sdf46 | 134217728 |
| misc | sda3 | 1048576 |
| vbmeta | sdf45 | 65536 |
| vbmeta_system | sda9 | 65536 |
| dtbo | sdf47 | 25165824 |

- **recovery**: an Android boot image, header version 2, page 4096, kernel 17777757 B at 0x8000, ramdisk 14344498 B
  (gzip) at 0x1000000, tags 0x100, its own dtb (345849 B) and recovery_dtbo (257091 B), OS version 15.0.0, patch
  2025-09, no name. Command line: `androidboot.hardware=qcom service_locator.enable=1 lpm_levels.sleep_disabled=1
  loop.max_part=7 androidboot.init_fatal_reboot_target=recovery`.
- **What it is** (its ramdisk): the /e/OS 3.1.4 recovery (LineageOS's), Android 15, `3.1.4-a15-20250915526767-community-surya`,
  userdebug, `ro.debuggable=1`, `ro.adb.secure=1`, with adbd and minadbd.
- **misc**: the first 2048 bytes are all zero: no command for the bootloader.
- **What this allows to say**: the partition is the size of boot and holds a whole image in the bootloader's format;
  that recovery has run on this phone before: in November 2026 the author started it by hand and its power-off ended a
  restart loop after a PMIC watchdog bite (item surya-pmic-wdt-proof), so that way out needs a replacement before the
  partition is written; the keys that start it are in none of our records. Whether the
  bootloader starts it by itself when boot fails: not known, not tried. `init_fatal_reboot_target` is Android init's
  choice, not the bootloader's.
