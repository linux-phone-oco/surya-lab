//! A world with no way to a phone, for one case: a network of its own with one card towards the virtual machine,
//! and no USB device to be seen. No root is needed. A phone plugged into the lab machine cannot be reached from it
//! by `fastboot`, `adb` or an address, whatever the tool under test tries.

use std::path::Path;
use std::process::Command;

const CARD: &str = "tap0";

fn done(program: &str, args: &[&str]) -> Result<String, String> {
    let said = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !said.status.success() {
        return Err(format!(
            "{program} {args:?}: {}",
            String::from_utf8_lossy(&said.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&said.stdout).into_owned())
}

/// The command that runs `program` in such a world.
pub fn command(program: &Path) -> Command {
    let mut command = Command::new("unshare");
    command.args(["-Urnm", "--kill-child", "--"]).arg(program);
    command
}

/// Hide the USB devices and lay the network: refused outside a world of `command`'s.
pub fn prepare(address: &str) -> Result<(), String> {
    let cards = done("ip", &["-o", "link", "show"])?;
    if cards.lines().count() != 1 {
        return Err("not in a network of its own: refused".into());
    }
    let usb = Path::new("/dev/bus/usb");
    if usb.exists() {
        done("mount", &["-t", "tmpfs", "none", "/dev/bus/usb"])?;
        let left = std::fs::read_dir(usb)
            .map_err(|e| format!("/dev/bus/usb: {e}"))?
            .count();
        if left != 0 {
            return Err("USB devices are still to be seen: refused".into());
        }
    }
    let (net, _) = address
        .rsplit_once('.')
        .ok_or_else(|| format!("{address} is no address"))?;
    done("ip", &["link", "set", "lo", "up"])?;
    done("ip", &["tuntap", "add", CARD, "mode", "tap"])?;
    done("ip", &["addr", "add", &format!("{net}.2/24"), "dev", CARD])?;
    cable(true)
}

/// Plug or pull the cable to the virtual machine.
pub fn cable(plugged: bool) -> Result<(), String> {
    let way = if plugged { "up" } else { "down" };
    done("ip", &["link", "set", CARD, way]).map(|_| ())
}
