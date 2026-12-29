//! Whether the cable to the started phone held: the link stayed up and the lab machine's address on it stayed, read
//! from the lab machine's own journal (NetworkManager's lines). That the phone answered over it the caller asks the
//! phone itself. Two worlds are judged alike: the lab machine's address given by DHCP (the ramdisk gives the lease
//! and the root must renew it, part lab/usb-access, `dhcp-authoritative`; docs item
//! cable-lease-outlives-the-handover), and one fixed on the lab machine, of which the journal has no lease line.

use crate::reach::run;
use std::process::Command;

/// The seconds of the lease lab-tools' ramdisk gives (bringup/src/files/udhcpd.conf, `option lease`).
const RAMDISK_LEASE_S: u64 = 3600;

/// The cable at the time it is judged.
pub struct Cable {
    /// NetworkManager's journal since the run began.
    pub journal: String,
    /// The started phone's address.
    pub phone: String,
    /// The USB interface the lab machine reaches the phone over.
    pub interface: String,
    /// The lab machine's own address on it.
    pub own: String,
}

/// The lab machine's way to an address over a USB network interface.
pub struct Route {
    pub interface: String,
    /// The lab machine's own address on it.
    pub own: String,
}

/// `ip -o route get ADDRESS`: `ADDRESS dev NAME src OWN uid ...`
fn route(said: &str) -> Option<Route> {
    let after = |key: &str| {
        let mut words = said.split_whitespace();
        words.find(|w| *w == key)?;
        words.next().map(String::from)
    };
    Some(Route {
        interface: after("dev")?,
        own: after("src")?,
    })
}

/// The way to `address`, only where it goes over USB: the same address routed to the LAN is no phone.
pub fn over_usb(address: &str) -> Option<Route> {
    let mut command = Command::new("ip");
    command.args(["-o", "route", "get", address]);
    let route = route(&run(command, "").ok()?.out)?;
    let device = std::fs::canonicalize(format!("/sys/class/net/{}/device", route.interface));
    device
        .is_ok_and(|d| d.to_string_lossy().contains("/usb"))
        .then_some(route)
}

/// What a line of NetworkManager says of one interface.
#[derive(Debug, PartialEq)]
enum Said<'a> {
    /// `device (IFACE): state change: disconnected -> prepare`: a connection begins.
    Begins,
    /// `device (IFACE): state change: secondaries -> activated`
    Up,
    /// `device (IFACE): state change: activated -> X`: what it says from `activated` on.
    Down(&'a str),
    /// `dhcp4 (IFACE): state changed new lease, address=A`, not one still `acd pending`: a second carrier report
    /// restarts such a transaction, with a `no lease` of its own.
    Lease(&'a str),
    /// `dhcp4 (IFACE): state changed no lease`
    NoLease,
    /// `device (IFACE): carrier: link connected`. NetworkManager says it while a connection is set up; said again on a
    /// link that is up, the carrier had been away (a drop too short to leave `activated`; its own line is not logged).
    Carrier,
}

struct Word<'a> {
    at: u64,
    said: Said<'a>,
}

/// `... NetworkManager[PID]: <info>  [EPOCH.FRAC] KIND (IFACE): TEXT`, where it is one of [`Said`] about `interface`.
fn word<'a>(line: &'a str, interface: &str) -> Option<Word<'a>> {
    let (before, after) = line.split_once("] ")?;
    let at = before.rsplit_once('[')?.1.split('.').next()?.parse().ok()?;
    let (kind, after) = after.split_once(" (")?;
    let (named, text) = after.split_once("): ")?;
    if named != interface {
        return None;
    }
    let said = match kind {
        "device" => {
            if text == "carrier: link connected" {
                return Some(Word {
                    at,
                    said: Said::Carrier,
                });
            }
            let change = text.strip_prefix("state change: ")?;
            if change.starts_with("activated -> ") {
                Said::Down(change)
            } else if change.starts_with("disconnected -> prepare") {
                Said::Begins
            } else if change.contains("-> activated") {
                Said::Up
            } else {
                return None;
            }
        }
        "dhcp4" => match text.strip_prefix("state changed ")? {
            "no lease" => Said::NoLease,
            state => {
                let address = state.strip_prefix("new lease, address=")?;
                if address.ends_with(", acd pending") {
                    return None;
                }
                Said::Lease(address)
            }
        },
        _ => return None,
    };
    Some(Word { at, said })
}

/// The cable as it was when the hold began: the lab machine's time of day, and its own address on the interface.
#[derive(Debug)]
pub struct Start {
    pub at: u64,
    pub own: String,
}

/// What the journal says of the cable over the connection that was up when the hold began, from its first moment up to
/// `now`: how long link and address were kept, or the loss, named. Where the journal does not show the link coming
/// up, or a new connection with no end of the old one, the cable is not judged kept.
pub fn kept(cable: &Cable, start: &Start, now: u64) -> Result<String, String> {
    let interface = &cable.interface;
    if cable.own != start.own {
        return Err(format!(
            "the cable's address changed over the hold: {}, not {}, on {interface}",
            cable.own, start.own
        ));
    }
    let words: Vec<Word> = cable
        .journal
        .lines()
        .filter_map(|line| word(line, interface))
        .collect();
    // a confirmed lease says the link is up as much as NetworkManager's `activated` does
    let is_up = |w: &Word| matches!(w.said, Said::Up | Said::Lease(_));
    let at_start = words
        .iter()
        .rposition(|w| w.at <= start.at && is_up(w))
        .ok_or_else(|| {
            format!(
                "it cannot be told whether the cable was kept: the journal does not show {interface} coming up before \
                 the hold began"
            )
        })?;
    let begins = words[..at_start]
        .iter()
        .rposition(|w| w.said == Said::Begins)
        .unwrap_or(0);
    // the connection's first moment up: what was lost between that and the hold is lost too
    let first = (begins..at_start)
        .find(|&i| is_up(&words[i]))
        .unwrap_or(at_start);
    let since = words[first].at;
    let lost = words[first + 1..].iter().find_map(|w| {
        let after = w.at.saturating_sub(since);
        match w.said {
            Said::Down(change) => Some(format!(
                "the cable's link went down {after} s after it came up: \"{change}\" on {interface}"
            )),
            Said::Carrier => Some(format!(
                "the cable's link had dropped: its carrier came back {after} s after it came up, on {interface}"
            )),
            Said::NoLease => Some(format!(
                "the cable's address was lost {after} s after the link came up: \"no lease\" on {interface}"
            )),
            Said::Lease(address) if address != start.own => Some(format!(
                "the cable's address changed {after} s after the link came up: {address}, not {}, on {interface}",
                start.own
            )),
            Said::Begins => Some(format!(
                "it cannot be told whether the cable was kept: {interface} began a new connection {after} s after it \
                 came up, and the journal shows no end of the old one"
            )),
            _ => None,
        }
    });
    if let Some(lost) = lost {
        return Err(lost);
    }
    let kept = now.saturating_sub(since);
    let how = if !words[begins..]
        .iter()
        .any(|w| matches!(w.said, Said::Lease(_) | Said::NoLease))
    {
        "the journal shows no lease on it, so none can run out".to_string()
    } else if kept > RAMDISK_LEASE_S {
        format!("by lease, past the ramdisk's lease of {RAMDISK_LEASE_S} s")
    } else {
        format!("by lease, NOT proven past the ramdisk's lease of {RAMDISK_LEASE_S} s")
    };
    Ok(format!(
        "the cable was kept for {kept} s: {interface} stayed up with {}; {how}",
        start.own
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lab machine's journal of 2026-12-24, surya's hour with the console font: the lease from the ramdisk at
    /// 08:25:01, lost 3600 s later, given again 3 s after that (`journalctl -u NetworkManager -o short-precise`, the
    /// cable's lines; the host's name replaced).
    const LOST: &str = include_str!("../tests/fixtures/nm-cable.cap");
    /// The first lease's second.
    const LOST_FIRST: u64 = 1_798_097_101;
    /// The same journal of 2026-12-29, surya started from its storage: the link before it removed at 16:09:27, this
    /// one up at 16:09:41, its lease renewed at 16:39:41, up past 17:28.
    const HELD: &str = include_str!("../tests/fixtures/nm-cable-held.cap");
    /// The second the link came up.
    const FIRST: u64 = 1_798_556_981;

    fn cable(journal: impl Into<String>, interface: &str) -> Cable {
        Cable {
            journal: journal.into(),
            phone: "172.16.44.1".into(),
            interface: interface.into(),
            own: "172.16.44.2".into(),
        }
    }

    /// The captured journal of a link with a fixed address is not to be had yet (no phone here has one): the held
    /// capture without its DHCP lines stands for it.
    fn fixed() -> String {
        HELD.lines()
            .filter(|l| !l.contains("dhcp4"))
            .map(|l| format!("{l}\n"))
            .collect()
    }

    /// A captured line of this interface said again, at `at`.
    fn again(line_with: &str, at: u64) -> String {
        let line = HELD.lines().find(|l| l.contains(line_with)).unwrap();
        let (before, rest) = line.split_once("<info>  [").unwrap();
        let (_, rest) = rest.split_once('.').unwrap();
        format!("{before}<info>  [{at}.{rest}\n")
    }

    const IFACE: &str = "enp10s0f3u2i2";

    #[test]
    fn the_route_says_the_interface_and_the_lab_machines_own_address() {
        // the lab machine's own answer of 2026-12-29 with surya on the cable
        let said = route("172.16.44.1 dev enp10s0f3u2i2 src 172.16.44.2 uid 1000 \\    cache ");
        let said = said.unwrap();
        assert_eq!(
            (said.interface.as_str(), said.own.as_str()),
            (IFACE, "172.16.44.2")
        );
        assert!(route("RTNETLINK answers: Network is unreachable").is_none());
    }

    /// The hold begun at `at`, the lab machine's address then as it is now.
    fn began(at: u64) -> Start {
        Start {
            at,
            own: "172.16.44.2".into(),
        }
    }

    #[test]
    fn a_kept_link_is_kept_with_a_lease_and_with_a_fixed_address() {
        let start = began(FIRST + 20);
        let leased = kept(&cable(HELD, IFACE), &start, FIRST + 3740).unwrap();
        assert!(
            leased.contains("3740 s") && leased.contains("by lease, past"),
            "{leased}"
        );
        let short = kept(&cable(HELD, IFACE), &start, FIRST + 200).unwrap();
        assert!(short.contains("NOT proven past"), "{short}");
        let fixed = kept(&cable(fixed(), IFACE), &start, FIRST + 3740).unwrap();
        assert!(
            fixed.contains("3740 s") && fixed.contains("no lease on it"),
            "{fixed}"
        );
    }

    #[test]
    fn a_link_that_goes_down_or_drops_is_lost_in_both_worlds() {
        let start = began(FIRST + 20);
        for journal in [HELD.to_string(), fixed()] {
            let gone = journal.clone() + &again("activated -> unmanaged", FIRST + 900);
            // back up again since, which does not make up for it
            let back = gone.clone() + &again("secondaries -> activated", FIRST + 915);
            for journal in [gone, back] {
                let why = kept(&cable(journal, IFACE), &start, FIRST + 1000).unwrap_err();
                assert!(why.contains("link went down 900 s after"), "{why}");
            }
            // too short to leave `activated`: only the carrier is said again
            let dropped = journal + &again("carrier: link connected", FIRST + 900);
            let why = kept(&cable(dropped, IFACE), &start, FIRST + 1000).unwrap_err();
            assert!(why.contains("carrier came back 900 s after"), "{why}");
        }
    }

    #[test]
    fn a_lease_lost_or_another_address_is_a_loss() {
        // whether the hold began before the loss or after the address was given again
        for at in [LOST_FIRST + 20, LOST_FIRST + 3700] {
            let why = kept(&cable(LOST, IFACE), &began(at), LOST_FIRST + 7400).unwrap_err();
            assert!(why.contains("lost 3600 s after"), "{why}");
            assert!(why.contains("\"no lease\""), "{why}");
        }
        let start = began(FIRST + 20);
        let moved = HELD.to_string()
            + &again("16:39:41", FIRST + 1800).replace("172.16.44.2", "172.16.44.7");
        let why = kept(&cable(moved, IFACE), &start, FIRST + 1900).unwrap_err();
        assert!(why.contains("changed 1800 s after"), "{why}");
        // a fixed address given anew has no line in the journal
        let mut now = cable(fixed(), IFACE);
        now.own = "172.16.44.7".into();
        let why = kept(&now, &start, FIRST + 1900).unwrap_err();
        assert!(why.contains("changed over the hold"), "{why}");
    }

    #[test]
    fn a_new_connection_with_no_end_of_the_old_one_cannot_be_told() {
        let journal = HELD.to_string() + &again("disconnected -> prepare", FIRST + 900);
        let why = kept(&cable(journal, IFACE), &began(FIRST + 20), FIRST + 1000).unwrap_err();
        assert!(why.contains("cannot be told"), "{why}");
    }

    #[test]
    fn a_transaction_restarted_before_the_lease_is_held_is_no_loss() {
        // 2026-12-24 08:20:35: NetworkManager restarted DHCP straight after a pending lease
        let journal = include_str!("../tests/fixtures/nm-cable-restart.cap");
        let first = 1_798_096_836;
        let said = kept(&cable(journal, IFACE), &began(first + 20), first + 3740).unwrap();
        assert!(said.contains("3740 s"), "{said}");
    }

    #[test]
    fn a_journal_that_does_not_show_the_link_coming_up_is_never_kept() {
        for (journal, interface) in [
            (String::new(), IFACE),
            ("-- No entries --\n".into(), IFACE),
            // another phone's interface is not this cable
            (HELD.into(), "enp10s0f3u1i2"),
        ] {
            let now = cable(journal, interface);
            let why = kept(&now, &began(FIRST + 20), FIRST + 3740).unwrap_err();
            assert!(why.contains("cannot be told"), "{why}");
        }
        // it came up only after the hold had begun
        let why = kept(&cable(fixed(), IFACE), &began(FIRST - 60), FIRST + 3740).unwrap_err();
        assert!(why.contains("cannot be told"), "{why}");
    }
}
