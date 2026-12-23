# surya's old system as the reference, read 2026-12-23

Read from the running old system (postmarketOS v26.06, Sxmo, kernel 7.1.0-sm7150-calls+, systemd 261) under the
phone's lease, by reading only, about 11 to 25 minutes after a start. Written to the phone: nothing of ours, but for
the suite's own report and `bl_power` 4 (screen off). No SIM. The whole captures, with addresses and names, stay on
the lab machine: `~/.local/share/devlab/xiaomi-surya/old-as-reference/2026-12-23/` (SHA256SUMS there).

## Health suite

Run 20261223-202146: 89 pass, 3 known gaps (fingerprint, camera-rear, camera-front), 8 not measured, 0 fail. Test by
test the same outcomes as run 20261119-174310 (100 tests): no difference. The 8 not measured: sim-ready,
modem-registered, mobile-data, call-echo, sms-loopback (no SIM), soc-sleeps (not suspended this start),
suspend-irq-quiet (no threshold), test-layer-quiet (the shell layer is booted). The report of this start's own timer
(19:59:43) says the same.

## Remote processors (`/sys/class/remoteproc`, kernel log, seconds since start)

| processor | firmware (under `qcom/sm7150/xiaomi/surya/`) | started by | powering up | up | version string in the file |
|---|---|---|---|---|---|
| cdsp | cdsp.mbn, 2922004 B | kernel | 11.09 | 11.22 | none but the OEM's |
| adsp | adsp.mbn, 14934572 B | kernel | 11.12 | 11.32 | none but the OEM's |
| modem | modem.mbn, 60827184 B | `rmtfs -s` | 12.77 | 13.41 | MPSS.AT.4.4.c6-00071-RENNELL_GEN_PACK-3.30805.9 |
| wlan (in the modem) | wlanmdsp.mbn, served by tqftpserv | the modem | asked over tqftp at about 23.7 | qmi at 14.2 | WLAN.HL.3.2.2-00947-QCAHLSWMTPLZ-1.26445.2.29154.2 |

The times of tqftpserv's journal and of the kernel log do not agree on wlanmdsp (tqftp stamps 23.7 s, the kernel
reports the firmware's version at 14.2 s); the journal's stamps are batched. Not looked into.
Package: firmware-xiaomi-surya 5-r0. sha256 of the files: in the private capture (`radios-...txt`).
`venus.mbn` VIDEO.IR.1.2-00054-PROD-1 is on disk. The kernel's PD mapper (`qcom_pd_mapper`) is loaded before
`qcom_q6v5_pas` by `softdep` (`/etc/modprobe.d/devlab-pd-mapper.conf`); no userspace pd-mapper.

## The programs beside them, and what they hold open (`/proc/PID/fd`, `fdinfo`)

| program | command | holds |
|---|---|---|
| rmtfs 1.3-r0 | `/usr/bin/rmtfs -r -P -s` | `/dev/qcom_rmtfs_mem1` rw; `remoteproc2/state` write-only; no block device |
| tqftpserv 1.3-r0 | `/usr/bin/tqftpserv` | `/var/lib/tqftpserv/{lctoem,mcfg}.tmp` |
| hexagonrpcd 0.4.0-r3 (sensorspd) | `hexagonrpcd-sns -f /dev/fastrpc-adsp -d adsp -s -R /var/lib/hexagonrpcd-sensors` | `/dev/fastrpc-adsp`, two folders of the registry |

No process holds any block device open. None of persist, modemst1, modemst2, fsg, fsc is mounted. linux-msm/rmtfs
v1.3 `storage.c`: with `-r` a partition is opened `O_RDONLY`, read whole into memory and closed; the modem's writes go
to that copy, sync does nothing.

## Written sectors (`/sys/block/*/stat`, field 7)

Read at uptime 658 s, 1432 s and 1509 s (the last after the suite). persist (sda2), modemst1, modemst2, fsg, fsc
(sde2 to sde5): **0 sectors since the start, at all three**. Between the first two readings only userdata (and its
disk) of 81 disks and partitions moved: 234632 to 521616 sectors. sd letters change between starts (boot, dtbo,
vbmeta were sde45-47 in the read-off, sdf45-47 now): name partitions by label. Not covered: writes by SCSI
passthrough (research surya-firmware-radios).

## Wi-Fi, Bluetooth

| | Wi-Fi | Bluetooth |
|---|---|---|
| driver | ath10k_snoc (wcn3990 hw1.0, `18800000.wifi`) | hci_uart_qca (wcn399x, UART, `88c000.serial`) |
| firmware | wlanmdsp.mbn (above); `ath10k/WCN3990/hw1.0/{firmware-5,board-2}.bin.zst` (firmware-qcom-sm7150-ath10k 2-r0) | `qca/crbtfw01.tlv`, `qca/crnv01.bin` (firmware-google-sunfish 2-r0) |
| start (s) | qmi 14.21, driver's lines 20.53 to 20.65 | 11.30 to 12.53, then set up again 12.82 to 14.03 |
| state | wlan0 up, connected (NetworkManager, wpa_supplicant) | hci0 up, powered; nothing soft or hard blocked |

The MAC address is invalid in the hardware's data and the driver picks a random one (20.65 s). Units
`bootmac@wlan` and `bootmac@bluetooth` set addresses after.

## Touch

nt36xxx-spi on spi0.0 (built in), device tree `firmware-name` = `qcom/sm7150/xiaomi/surya/novatek_ts_huaxing_fw.bin`
(139264 B). The initramfs is unpacked at 8.84 to 8.87 s; the driver names the chip at 8.888 s and says
`Touch IC fw loaded ok` at 8.889 s: **the file is in `/boot/initramfs`** (`usr/lib/firmware/...`, both panels' files).

## Sound

Card `sm8250 - POCO X3` (xiaomi-XiaomiPOCOX3NFCHuaxing), and snd_aloop. PCMs: 00-00 MultiMedia1, 00-01
MultiMedia2, 00-02 MultiMedia3, 00-06 VoiceMMode1 (playback and capture each), all closed when idle. UCM
`Xiaomi/surya`: verb HiFi with Speaker, Earpiece (conflicting), Mic, TopMic (conflicting); verb Voice Call with
Earpiece, Speaker, Mic. Playback `hw:X3,0`, capture `hw:X3,1`; amplifiers tas2562 (0x4c) and tas2564 (0x4d), codec
wcd937x. Mixer idle: 1317 controls, 54 not at zero or off; the speaker route stays set (`TERT_MI2S_RX Audio Mixer
MultiMedia1` on, `MultiMedia2 Mixer TX_CODEC_DMA_TX_3` on, amp gain 16, digital volume 110 each side). All values:
private capture. Not read: the mixer while a sound plays (the UCM files in `rootfs` carry the sequences).

## Sensors

`iio` has only the two PMIC ADCs. Accelerometer, light, proximity and compass come from the sensor processor through
hexagonrpcd and iio-sensor-proxy (libssc). One reading each (`monitor-sensor`, 8 s): tilt face-down, light 0.6 to
5.5 lux (jumps between samples), proximity not near, heading 63.5 degrees. Chip names: not read.

## Modem (ModemManager)

QUALCOMM INCORPORATED, plugin qcom-soc, drivers qrtr and ipa, ports qrtr0 (QMI) and rmnet_ipa0 (down), h/w revision
10000, supported gsm-umts and lte, state failed (`sim-missing`), power off, two slots, none with a card.
`msm-modem-uim-selection` takes 6.6 s of the start and gives up after 4 s without a card. q6voiced runs on `hw:0,6`.

## Time, step by step

| when (s) | what | the date after |
|---|---|---|
| 8.84 | kernel `hctosys` from rtc-pm8xxx (no time can be set into it) | 1970-02-21 |
| 8.89 | systemd moves to the mtime of `/var/lib/systemd/timesync/clock` | 2026-12-23 19:56:07 |
| 8.89, 12.28 | `swclock-offset-boot.service` (swclock-offset 0.3.0): `date` = `/sys/class/rtc/rtc0/since_epoch` + `/var/cache/swclock-offset/offset-storage` | 19:56:49 |
| 47.09 | systemd-timesyncd, NTP over Wi-Fi (pool.ntp.org) | 19:58:25 |

The file is written by `swclock-offset-shutdown.service` at a clean shutdown, reboot or halt (last: 13:52). Its value
is 1793638974; date minus RTC measured at 20:08 is 1793639034: **the stored offset is 60 s short**. Why: not known.
chrony is installed and not running; no time from the modem (no SIM). Debian needs: RTC plus a kept offset before
any network (the offset holds only while the RTC keeps counting), then NTP.

## Power

31 samples in 300 s each, USB from the lab machine (input limit 500 mA), no SIM, Wi-Fi connected, idle but for the
reading itself. Battery current is `qcom_qg current_now`; positive goes into the battery (capacity rose).

| | screen on (`bl_power` 0, brightness 2048 of 4095) | screen off (`bl_power` 4) |
|---|---|---|
| into the battery, mean (min, max) | 33 mA (-88, 102) | 110 mA (29, 183) |
| from the charger (`pm8150b-charger current_now`) | 487 mA | 487 mA |
| battery voltage, mean | 3.969 V | 3.991 V |
| capacity | 57 % | 57 to 60 % |
| battery temperature | 28.2 to 28.6 C | 28.6 C |
| cpu0 / cpuss0 / pm6150l | 32.1 / 34.0 / 37.0 C | 32.0 / 33.8 / 37.0 C |

The screen costs about 77 mA at this brightness. No draw on battery alone: USB could not be taken away. The
capacity's rise is larger than the current explains (a voltage-based gauge, inferred). `charger voltage_now` reads
78 V and is wrong; the ADC's `usb_in_v` reads 4.9 V. `status` of the gauge is `Unknown`.

## Start

`systemd-analyze`: firmware 8.6 s, loader 0.2 s, kernel 6.6 s, userspace 40.5 s (graphical.target after 13.2 s of it).
Longest: systemd-time-wait-sync 38.3 s (waits for the network), lpoco-health 28.2 s, msm-modem-uim-selection 6.6 s.

| unit | active at (s) |
|---|---|
| dbus-broker | 12.5 |
| hexagonrpcd-adsp-sensorspd | 12.7 |
| q6voiced | 12.7 |
| rmtfs | 12.8 |
| tqftpserv | 12.8 |
| wpa_supplicant | 13.0 |
| NetworkManager | 13.2 |
| sshd | 13.2 |
| tinydm | 13.4 |
| ModemManager | 19.6 |
| devlab-call-uplink | 19.7 |
| bootmac@wlan | 21.0 |

Enabled services: 81voltd, alsa-restore, alsa-state, avahi-daemon, bluetooth, dbus-broker, devlab-audio-heal,
devlab-call-uplink, hexagonrpcd-adsp-sensorspd, hexagonrpcd-sdsp (no SDSP here), hkdm, lpoco-awake, modem-gnss,
ModemManager, msm-modem-uim-selection, NetworkManager, nftables, postmarketos-zram-swap, q6voiced, qbootctl, rmtfs,
rtkit-daemon, sleep-inhibitor, sshd, swclock-offset (boot, shutdown), systemd-timesyncd, tinydm, tqftpserv,
wpa_supplicant.

## Modules loaded

algif_hash algif_skcipher ath ath10k_core ath10k_snoc aw8695_haptics binfmt_misc bluetooth bnep btbcm btqca 
cfg80211 ecc ecdh_generic efivarfs evdev fastrpc ff_memless fuse hci_uart i2c_qcom_cci icc_bwmon ipa joydev 
led_class_multicolor leds_qcom_lpg libarc4 libcomposite mac80211 mc nci nf_conntrack nf_defrag_ipv4 nf_defrag_ipv6 
nf_reject_ipv4 nf_reject_ipv6 nf_tables nfc nft_ct nft_reject nft_reject_inet nvmem_qcom_spmi_sdam nxp_nci 
nxp_nci_i2c pwrseq_qcom_wcn q6adm q6afe q6afe_clocks q6afe_dai q6asm q6asm_dai q6core q6cvp q6cvs q6mvm q6routing 
q6voice q6voice_common q6voice_dai qcom_camss qcom_common qcom_glink_smem qcom_pbs qcom_pd_mapper qcom_pil_info 
qcom_q6v5 qcom_q6v5_pas qcom_qg qcom_rng qcom_smbx qcom_spmi_adc5 qcom_spmi_temp_alarm qcom_stats qcom_sysmon 
qcom_wdt qcomtee qrtr_smd regmap_sdw rfcomm rfkill rpmsg_char rpmsg_ctrl snd snd_aloop snd_compress snd_hwdep 
snd_pcm snd_q6dsp_common snd_rawmidi snd_soc_core snd_soc_lpass_macro_common snd_soc_lpass_rx_macro 
snd_soc_lpass_tx_macro snd_soc_lpass_va_macro snd_soc_qcom_common snd_soc_qcom_offload_utils snd_soc_qcom_sdw 
snd_soc_sm8250 snd_soc_tas2562 snd_soc_wcd937x snd_soc_wcd937x_sdw snd_soc_wcd_classh snd_soc_wcd_common 
snd_soc_wcd_mbhc snd_timer snd_ump snd_usb_audio snd_usbmidi_lib soc_usb soundcore soundwire_bus soundwire_qcom 
tun u_ether uhid usb_f_ncm v4l2_async v4l2_fwnode videobuf2_common videobuf2_dma_sg videobuf2_memops 
videobuf2_v4l2 videodev 
