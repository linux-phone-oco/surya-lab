# dt - device-tree audits, no phone needed

Build a board's DTB at a commit and its parent, and compare: interrupts added and colliding (`irq-audit.py`),
MMIO windows overlapping (`reg-audit.py`), one node disabled for a hardware bisect (`disable-node.py`).

| tool | question it answers |
|---|---|
| `build-dtbs.sh` | build the board DTB at a commit and at its parent, to compare |
| `irq-audit.py` | which GIC interrupts does the patch add, and does any collide? |
| `reg-audit.py` | which MMIO windows does it add, do any overlap, what else is nearby? |
| `disable-node.py` | a DTB with one node disabled: one variable for a hardware bisect |

```sh
dt/build-dtbs.sh ~/Projects/linux-phone-oco/linux . && DTC=/tmp/o-patch/scripts/dtc/dtc
python3 dt/irq-audit.py /tmp/o-patch/scripts/dtc/dtc base.dtb patch.dtb
python3 dt/reg-audit.py /tmp/o-patch/scripts/dtc/dtc base.dtb patch.dtb
DTC=/tmp/o-patch/scripts/dtc/dtc python3 dt/disable-node.py patch.dtb clock-controller@3380000 a1.dtb
```
