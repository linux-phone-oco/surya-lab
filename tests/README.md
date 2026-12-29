# tests - checks of this lab, by where they run

`ci/` in CI on every PR; `host/` on the lab machine against the phone; `health/` on the phone, this phone's own
health checks; `write-on-virtual-disks/` on the lab machine in a virtual machine, no phone: the write of `boot` and
`userdata` on disks laid out as the phone's (a crate of its own).
`reserved-ranges/` in CI, no phone: the RAM ranges our two dtbs reserve against Android's, with the known gaps named (a crate of its own;
`cargo test` there, `KERNEL_SOURCE=` a local kernel clone instead of the fetch). The reports the phone writes are kept on the lab
machine, `~/.local/state/devlab/xiaomi-surya/reports/`, not here (research `surya-health-reports-on-the-lab-machine`).
