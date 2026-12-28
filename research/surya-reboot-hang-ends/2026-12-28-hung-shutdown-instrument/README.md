The instrument of `--stage hung-reboot`, `hung-poweroff` and `hung-poweroff-a-person-by` of
procedures/start-root-from-memory.rs, tried in QEMU before any phone (2026-12-28, QEMU 11.1.2, `-M virt`, surya's own
proven/3 Image). No phone was touched. Item surya-hung-poweroff.

## What was run

- **The module alone** (`vm-module-*.sh`, `vm-module.txt`): a busybox initramfs, the module built for proven/3, an
  i6300esb watchdog and a petter killed without the magic close. The i6300esb driver was built for the VM with
  `watchdog_stop_on_reboot` taken out: qcom-wdt does not ask for it.
- **surya's proven root** (`vm-root-*.sh`, `vm-root.txt`; 37a3f5289ced `root.tar.gz` as the initramfs, its own systemd),
  with the scripts the stage wrote then (arm, send, the hook, the driver bound), once with no petter and once with a
  stand-in petter holding `/dev/watchdog0`.
- **The unbind in the same root** (`vm-keys-*.sh`, `vm-keys.txt`): the arm and send scripts `--stage hung-poweroff`
  writes, against the power key QEMU's board has (gpio-keys, `KEY_POWER`, which the root's logind watches). Stood in by
  `sed`: the driver (gpio-keys for pm8941-pwrkey), its one device for surya's two, and the PMIC's registers (a file).

## What it showed (VM seconds, from the module's "shutdown entered" line)

| Case | Verb | What ended it |
|---|---|---|
| A, B, I, J: module loaded, not armed | reboot, poweroff | the verb worked at once |
| C: not armed, redirect on | poweroff | power-off reached, restarted instead |
| D, E: armed, petter's watchdog armed | reboot, poweroff | watchdog, after the 29th second's line |
| F, G: armed, no watchdog, backstop 40 s | reboot, poweroff | the backstop, 40 s |
| H: armed, no watchdog, no backstop | poweroff | nothing: hung until the run was stopped at 90 s |
| root, petter | reboot, poweroff | watchdog, after the 29th second's line |
| root, no petter | reboot | watchdog systemd armed itself (`RebootWatchdogSec=30s` of the root) |
| root, no petter | poweroff | **not the watchdog**: the module's backstop, 90 s |
| root, petter, the key's driver unbound | poweroff | watchdog, after the 28th second's line |

So a hung poweroff of this root is ended by a watchdog only while a petter has the device open; systemd arms none at a
poweroff (as research surya-poweroff-source read it).

The power key taken away from under logind: it had said "Watching system buttons on /dev/input/event0 (gpio-keys)";
20 s after the unbind `/dev/input` was empty, the system `running`, logind `active`, no job queued, no unit failed, and
nothing shut down until the send script asked it.

## What the VM does not show

- **pm8941-pwrkey's own unbind, and the PMIC.** READ, not measured (proven/3, 6c1e8d7a62fd,
  `drivers/input/misc/pm8941-pwrkey.c`): the driver registers a reboot notifier for both devices of surya's power key
  block (power key and volume down) that, before `device_shutdown`, sets the PMIC's PS_HOLD control (0x85a) to
  *shutdown* for a power-off and to *hard reset* for a restart; its `remove` unregisters it; the probe writes neither
  register; no other driver in surya's device tree writes them. That the unbind leaves them as they were is what the
  stage itself reads and refuses on.
- What a SoC watchdog bite does at PS_HOLD as the bootloader left it, at a poweroff. Measured before on a running surya
  (research way-back-measured: restarted about 31 s after arming); not with a shutdown hung.
- The RTC alarm starting an off phone, a charger start, USB during the hang, surya's petter.
