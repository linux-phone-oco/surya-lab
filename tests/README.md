# tests - checks of this lab, by where they run

`ci/` in CI on every PR; `host/` on the lab machine against the phone; `health/` on the phone, this phone's own
health checks. The reports the phone writes are kept on the lab machine, `~/.local/state/devlab/xiaomi-surya/reports/`, not here
(research `surya-health-reports-on-the-lab-machine`).
