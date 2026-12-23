# What surya's userdata holds that exists nowhere else, read before the wipe (2026-12-24)

Read under the keeper's lease from the old system, by reading only: nothing written, installed, started
or stopped on the phone. No private content was opened: names of folders and kinds, counts, sizes, dates.

## userdata

sda16 holds a GPT of its own with two partitions and nothing else: pmOS_boot (480 MiB, vfat) and
pmOS_root (104.3 GiB, ext4, 3.4 GB used, lost+found empty), reached through /dev/loop0. Sectors 6 to 2047,
before the first partition, are zero. No Android leftovers and no other image as a file or partition.

## By kind

| kind | count, size | newest | elsewhere | copy |
|---|---|---|---|---|
| SMS (Sxmo's files) | 2 threads, 4 messages, 758 B: 3 are the lab's loopback test, 1 is from another number | 2026-11-17 | only here | sms.tar |
| call log | 1 file, 9 lines (5 missed calls, 4 texts received), 502 B | 2026-11-17 | only here | call-log.tar |
| notifications | 6 files | 2026-11-17 | only here | notifications.tar |
| MMS, visual voicemail | 2 settings files, no messages; no message held by the modem | 2026-12-23 | only here | mms-voicemail.tar |
| browser profile (Firefox) | 280 files, 59 MB: 39 visits, 4 bookmarks (all the distribution's or Mozilla's), 6 cookie hosts, 1 form entry, 0 saved logins; made 2026-11-10 | 2026-12-23 | only here | browser-profile.tar |
| shell history, session logs | 39 files | 2026-12-23 | only here | shell-history-logs.tar |
| app settings, Sxmo's migration backups | 28 files | 2026-12-23 | mostly the packages' defaults | app-settings.tar |
| Bluetooth scan cache (no pairing), NetworkManager state, mixer, battery history | 31 files | 2026-12-23 | only here | device-state.tar |
| the lab's own changes (/root, /usr/local/bin, unit links, a few /etc and /usr files) | 15 files | 2026-11-19 | made by the lab | lab-changes.tar |
| photos, videos, recordings, documents, downloads | 0 | | | |
| contacts | 1 file, empty | | | |
| keyrings, gpg, user ssh keys, tokens, VPN, calendars | 0 (/root/.ssh empty) | | | |
| connections (4: two Wi-Fi, mobile, USB), ssh host keys | | | in the read-off of 2026-12-23 | |
| health reports, journal (747 MB on the phone) | | 2026-12-23 | in the read-off; journal lines after it only here | |
| browser cache | 153 MB | | can be fetched again | not copied |

/srv, /opt and /media hold no file, /mnt no file. /etc's changes against the packages are the ones above,
the accounts, host name, fstab and keys of the image.

## The copy

On the lab machine: `~/.local/share/devlab/xiaomi-surya/old-userdata/2026-12-24/` (folder 700, files 600),
one tar per kind with its file list beside it, and SHA256SUMS. Each tar's sha256 was equal to the one the
phone computed over the same tar.

```
bcc80a9925b352083fa19291e7671cb84a15fc6b4299540aaa31bff1e73772f4  app-settings.tar
ca0567b716c6dbad7cd474bfd52cae8af3bbb742acff784f36eccf49f4b8398e  browser-profile.tar
ba2ab57afe6630e0a72546e85e17499f930eb7795440df1ab5371f5589c53ae3  call-log.tar
ef1b5b4faf86b8d6d2eb3d8c7579ef034050d254642555663796502eef4f8812  device-state.tar
7c830bf8669da34dd0a05fddb95cf266409b75a1949d044f17bc5a0b5b1670ab  lab-changes.tar
40ca141b191397dfabc52084a74bbc2399729ff7ea2ce6b1ca891d1336e56466  mms-voicemail.tar
21ccbe51b2e51b3582cecfae222a3ea642fdff892fbb99780f664b36e18e51af  notifications.tar
987218823a40dc9eadc7b671885b91879a7678ea81c7b108bdcae91016e67e42  shell-history-logs.tar
f07ae7c5a6495ae300ec2780e925e571648736b251868c6792a4d21905147f36  sms.tar
```

## Seen on the way

`lpoco lab phone root` does not pass bytes unchanged: what is not UTF-8 in the output is replaced (tried
with `printf "\0\1\r\n\377"`). A first set of tars came out broken; those above went through base64 on the
phone. The read-off of 2026-12-23 checks out against its SHA256SUMS and its archives pass `gzip -t`.
