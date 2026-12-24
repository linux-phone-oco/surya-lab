//! Whether the lab machine kept the started phone's address on the cable, read from its own journal (NetworkManager's
//! lines). The ramdisk gives the lease and the root must renew it (part lab/usb-access, `dhcp-authoritative`): a root
//! that refuses lets it run out, and the address is gone for some seconds when the ramdisk's hour is over (docs item
//! cable-lease-outlives-the-handover).

/// The seconds of the lease lab-tools' ramdisk gives (bringup/src/files/udhcpd.conf, `option lease`).
const RAMDISK_LEASE_S: u64 = 3600;

/// One thing NetworkManager said of a DHCP transaction: when (the lab machine's seconds), on which interface, what.
struct Word<'a> {
    at: u64,
    interface: &'a str,
    state: &'a str,
}

/// `... NetworkManager[PID]: <info>  [EPOCH.FRAC] dhcp4 (IFACE): state changed STATE`
fn word(line: &str) -> Option<Word<'_>> {
    let (before, after) = line.split_once("] dhcp4 (")?;
    let (interface, state) = after.split_once("): state changed ")?;
    let at = before.rsplit_once('[')?.1.split('.').next()?.parse().ok()?;
    Some(Word {
        at,
        interface,
        state,
    })
}

/// What the journal says of the cable from the first lease of the started phone's net (that of `server`, its address)
/// to `now`: how long the address was kept, or the loss, named.
pub fn kept(journal: &str, server: &str, now: u64) -> Result<String, String> {
    let net = server
        .rsplit_once('.')
        .map(|(net, _)| format!("new lease, address={net}."))
        .ok_or_else(|| format!("{server} is no address"))?;
    let mut words = journal.lines().filter_map(word);
    let first = words
        // a lease still `acd pending` is not held yet: a second carrier report restarts it, with a `no lease` of its own
        .find(|w| w.state.starts_with(&net) && !w.state.ends_with(", acd pending"))
        .ok_or("the journal shows no lease of the cable's net: nothing is proven of it")?;
    if let Some(lost) = words.find(|w| w.interface == first.interface && w.state == "no lease") {
        return Err(format!(
            "the cable's address was lost {} s after the lab machine was first given it: \"no lease\" on {}",
            lost.at.saturating_sub(first.at),
            first.interface
        ));
    }
    let kept = now.saturating_sub(first.at);
    Ok(if kept > RAMDISK_LEASE_S {
        format!("the cable's address was kept for {kept} s, past the ramdisk's lease of {RAMDISK_LEASE_S} s")
    } else {
        format!(
            "the cable's address was kept for {kept} s; NOT proven past the ramdisk's lease of {RAMDISK_LEASE_S} s"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lab machine's journal of 2026-12-24, surya's hour with the console font: the lease from the ramdisk at
    /// 08:25:01, lost 3600 s later, given again 3 s after that (`journalctl -u NetworkManager -o short-precise`, the
    /// cable's lines; the host's name replaced).
    const LOST: &str = include_str!("../tests/fixtures/nm-cable.cap");
    const SERVER: &str = "172.16.44.1";
    /// The first lease's second.
    const FIRST: u64 = 1_798_097_101;

    /// The same journal up to the last line before the loss: every transaction NetworkManager begins says `no lease`
    /// once before its first one, which is no loss.
    fn before_the_loss() -> String {
        LOST.lines()
            .take_while(|l| !l.contains("09:25:"))
            .map(|l| format!("{l}\n"))
            .collect()
    }

    #[test]
    fn the_loss_after_an_hour_is_said_by_name() {
        let why = kept(LOST, SERVER, FIRST + 3740).unwrap_err();
        assert!(why.contains("lost 3600 s after"), "{why}");
        assert!(why.contains("enp10s0f3u2i2"), "{why}");
    }

    #[test]
    fn an_address_kept_past_the_ramdisks_lease_is_proven_and_a_shorter_look_says_it_is_not() {
        let journal = before_the_loss();
        let past = kept(&journal, SERVER, FIRST + 3740).unwrap();
        assert!(past.contains("3740 s, past the ramdisk's"), "{past}");
        let short = kept(&journal, SERVER, FIRST + 200).unwrap();
        assert!(short.contains("NOT proven"), "{short}");
    }

    #[test]
    fn a_transaction_restarted_before_the_lease_is_held_is_no_loss() {
        // the same day, 08:20:35: NetworkManager restarted DHCP straight after a pending lease
        let journal = include_str!("../tests/fixtures/nm-cable-restart.cap");
        let said = kept(journal, SERVER, 1_798_096_836 + 3740).unwrap();
        assert!(said.contains("3740 s, past"), "{said}");
    }

    #[test]
    fn a_journal_without_the_cables_lease_proves_nothing() {
        for journal in ["", "-- No entries --\n"] {
            assert!(kept(journal, SERVER, FIRST).is_err());
        }
        // another phone's net is not the cable's
        assert!(kept(LOST, "172.16.43.1", FIRST).is_err());
    }
}
