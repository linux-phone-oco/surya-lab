# rootfs - surya's own files, each at the path it has on the phone

One folder per part, and in it the tree laid over a bare Debian trixie root: `rootfs/sound/usr/lib/...` becomes `/usr/lib/...`.
osfact's part of the same name will carry them (item surya-osfact-parts). `debian/check.sh` lays them in a real arm64
trixie root and checks each unit and file there. None of them has run on the phone in this form yet.

| part | what it brings | units to enable | Debian packages it stands on |
|---|---|---|---|
| `sound` | the card's profile (stereo speakers, both microphones, earpiece, calls), the PD mapper's order, the audio heal | `surya-audio-heal` | `alsa-ucm-conf`, `alsa-utils` |
| `calls` | the capture the other side needs to hear us; `q6voiced` on sound device 6 | `surya-call-uplink` | `qcom-phone-utils`, `modemmanager`, `alsa-utils` |
| `modem` | the mobile data connection (mode 600) | none of ours | `network-manager`, `modemmanager`, `qrtr-tools`; `rmtfs` 1.3 and `tqftpserv` 1.3 from testing |
| `sensors` | the daemon's unit, its writable copy of the sensor files, its return after sleep, accelerometer and proximity switched on | `hexagonrpcd-adsp-sensorspd` | our `hexagonrpcd-sns` and `firmware-xiaomi-surya`; `iio-sensor-proxy` 3.9 and `libssc2` 0.4.4 from testing |
| `way-back` | a stalled resume ends in a restart; no line of it is surya's | none | none: systemd reads it |

Executable (755): `usr/libexec/*` and `usr/lib/systemd/system-sleep/*`.

`qcom-phone-utils` also brings two things that must stay off here: `qbootctl.service` (surya has no slots; Debian enables it), and
`/etc/kernel/postinst.d/zz-qcom-bootimg`, which writes the `boot` partition when a kernel package is installed and the kernel
command line holds `mobile.model=`. Surya's command line must never hold that.
