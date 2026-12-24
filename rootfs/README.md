# rootfs - surya's files of the parts not yet osfact parts, each at the path it has on the phone

One folder per part, and in it the tree laid over a bare Debian trixie root: `rootfs/sound/usr/lib/...` becomes `/usr/lib/...`.
`way-back`, `kernel` and `no-storage` are parts in `parts/` and have no folder here: a part holds its files' text, and what
it places is checked on the packed root (`procedures/pack-root.rs`). A folder here leaves when its part is written. A part
that `device.toml` takes and that still has a folder here places the same text and mode, held by `pack-root.rs`.
`debian/check.sh` lays these folders in a real arm64 trixie root and checks each unit and file there. None of them has run
on the phone in this form yet.

| part | what it brings | units to enable | Debian packages it stands on |
|---|---|---|---|
| `sound` | the card's profile (stereo speakers, both microphones, earpiece, calls), the PD mapper's order, the audio heal | `surya-audio-heal` | `alsa-ucm-conf`, `alsa-utils` |
| `calls` | the capture the other side needs to hear us; `q6voiced` on sound device 6 | `surya-call-uplink` | `qcom-phone-utils`, `modemmanager`, `alsa-utils` |
| `modem` | the mobile data connection (mode 600); NetworkManager keeps off `usb0` | none of ours | `network-manager`, `modemmanager`; `rmtfs` 1.3 and `tqftpserv` 1.3 from testing |
| `sensors` | the daemon's unit, its writable copy of the sensor files, its return after sleep, accelerometer and proximity switched on | `hexagonrpcd-adsp-sensorspd` | our `hexagonrpcd-sns` and `firmware-xiaomi-surya-adsp`; `iio-sensor-proxy` 3.9 and `libssc2` 0.4.4 from testing |

Executable (755): `usr/libexec/*` and `usr/lib/systemd/system-sleep/*`.

`qcom-phone-utils` also brings two things that must stay off here:

- `qbootctl.service`: surya has no slots; Debian enables it. In osfact: `services_off = ["qbootctl"]`.
- `/etc/kernel/postinst.d/zz-qcom-bootimg` writes the `boot` partition when a kernel package is installed and the kernel command line
  holds `mobile.model=`. The part `kernel` lays an empty hook in its place, so it is in every root with a kernel package, and surya's command
  line must never hold that word. `procedures/pack-root.rs` checks both on the built root, and that our kernel package runs nothing when installed.

Also off, or left out:

- `NetworkManager-wait-online`: `dnsmasq` waits for it, so the cable's address would wait for Wi-Fi. Nothing else asks for it.
- the package `qrtr-tools`: its `qrtr-ns` is a name service our kernel has built in (`CONFIG_QRTR=y`). Beside it the program goes to sleep and does
  nothing; its authors have since removed it. The old system, with a working modem, had only the library, and nothing depends on the package.

`tqftpserv-populate-readwrite` mounts `persist` once, read-only, and copies the modem's files from it. `rmtfs` runs with `-r`: it writes nothing to
the modem's partitions.

The cable: `usb0` is 172.16.44.1/24, set by systemd-networkd from the part's `[[network]]`; the lab machine gets its address from the shared
`lab/usb-access` (dnsmasq), its lease kept in `/run/dnsmasq.leases`: on disk, a lab machine with a new MAC address gets none for 12 hours. Not 172.16.42.1, where the old system answers.
