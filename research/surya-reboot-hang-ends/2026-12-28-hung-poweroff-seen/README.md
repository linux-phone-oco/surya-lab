`--stage hung-reboot` and twice `--stage hung-poweroff` of procedures/start-root-from-memory.rs on surya, 2026-12-28,
main a8baec8, from memory: nothing written (written.txt empty in all three). Item surya-hung-poweroff.

Each file is its run's hung.txt, trimmed: the judged lines, and of the kernel log the hook, the module (four of its
"still in shutdown" lines), PS_HOLD, the petter and the watchdog's pretimeout.

| File | Run | Verb, keys | Ended by | Hung | Gone after the hook | Kept Debian's kernel began |
|---|---|---|---|---|---|---|
| hung-reboot.txt | 020 | reboot, bound | watchdog | 28 s | 29 s | 63 s after the verb |
| hung-poweroff-1.txt | 021 | poweroff, unbound | watchdog | 28 s | 29 s | 63 s after the verb |
| hung-poweroff-2.txt | 022 | poweroff, unbound | watchdog | 28 s | 29 s | 63 s after the verb |

In all three: PS_HOLD while hung `085a: 07 085b: 80` (in the poweroffs the same before and after the unbind), no
charger mode, the same pon line (0808: 03, 080a, 080c, 080e: 00), and surya came back by itself.
