//! The battery question of the way to fastboot, run by the lab machine's own `sh` on files made here. The tool's
//! script has its test beside the way out of the root (root_way_out.rs).

use super::*;
use crate::reach::run;
use std::process::Command;

#[test]
fn the_kept_debians_battery_is_read_and_held_to_the_floor() {
    let at = std::env::temp_dir().join(format!("surya-battery-{}", std::process::id()));
    std::fs::create_dir_all(at.join("fg")).unwrap();
    std::fs::create_dir_all(at.join("usb")).unwrap();
    // no capture of surya's own exists: the kernel's power_supply files, voltage_now in microvolts
    for (file, holds) in [
        ("type", "Battery"),
        ("voltage_now", "3812000"),
        ("capacity", "41"),
    ] {
        std::fs::write(at.join("fg").join(file), format!("{holds}\n")).unwrap();
    }
    std::fs::write(at.join("usb/type"), "USB\n").unwrap();
    let mut sh = Command::new("sh");
    sh.arg("-s");
    let said = run(sh, &battery_script(&at.display().to_string()))
        .unwrap()
        .out;
    let _ = std::fs::remove_dir_all(&at);
    assert_eq!(said, "@battery=fg 3812000 capacity 41\n");
    let read = kept_battery_allows(&said, 3700).unwrap();
    assert!(read.contains("lowest 3812 mV"), "{read}");
    assert!(kept_battery_allows(&said, 3813)
        .unwrap_err()
        .contains("too low"));
    for silent in ["", "@battery=fg  capacity \n"] {
        assert!(kept_battery_allows(silent, 3700)
            .unwrap()
            .contains("not measured"));
    }
    // of two, the lower is judged
    let two = "@battery=a 4100000 capacity 90\n@battery=b 3600000 capacity 5\n";
    assert!(kept_battery_allows(two, 3700).is_err());
}
