# sound - ALSA use-case configuration for surya, and what makes the card come up

`Xiaomi/surya/HiFi.conf` makes the speaker stereo: two amplifiers share one I2S line, the TAS2564 at
0x4d (top, labelled Left in the device tree) takes the left channel, the TAS2562 at 0x4c (bottom,
Right) the right one, and the speaker device has two channels. It also sets both amplifiers' digital volume to 0 dB:
images that restore a saved mixer state (Plasma Mobile's does) otherwise leave it at -110 dB.

It needs the kernel topic `topic/tas2562-i2s-slot-and-volume`: without
it the amplifiers expect 32-bit slots on a link that sends 16-bit ones, and the right channel is
silent. (postmarketOS and Mobian package a mono profile: only the bottom speaker plays.)

Verified 2026-11-09: a left-only tone from the top speaker, a
right-only tone from the bottom one, through PipeWire. Meant for upstream alsa-ucm-conf.
