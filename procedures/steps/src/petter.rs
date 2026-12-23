//! The petter's own word on the kernel log: whether a watchdog guards the start. The two lines are a contract of
//! `lpoco-lease-petter` (linux-phone-oco/lab-tools, lease-petter/README.md "Kernel-log lines", read at a9110915;
//! not released yet). One is written at every change and again once a minute; the last of the two is the truth.

/// Searched from the program's name: a bare `GUARDED` is inside `UNGUARDED` too.
pub(crate) const GUARDED: &str = "lpoco-lease-petter: GUARDED: ";
const UNGUARDED: &str = "lpoco-lease-petter: UNGUARDED: ";
/// What follows the reason in the unguarded line.
const UNGUARDED_TAIL: &str = " - no watchdog guards the boot and the lease is not read";

#[derive(Debug, Clone, PartialEq)]
pub enum Word {
    /// the petter holds this watchdog and pets it: the `--watchdog` path, its driver and its device node
    Guarded {
        device: String,
        driver: String,
        node: String,
    },
    /// none is held, and the petter's why, as it said it
    Unguarded { why: String },
}

/// The last of the two lines in a kernel log: none when it holds neither, an error when the last one is not as
/// the contract has it.
pub fn last_word(log: &str) -> Option<Result<Word, String>> {
    log.lines().rev().map(str::trim_end).find_map(read)
}

fn read(line: &str) -> Option<Result<Word, String>> {
    if let Some((_, why)) = line.split_once(UNGUARDED) {
        let why = why.rsplit_once(UNGUARDED_TAIL).map_or(why, |(why, _)| why);
        return Some(Ok(Word::Unguarded { why: why.into() }));
    }
    let (_, fields) = line.split_once(GUARDED)?;
    Some(match fields.split(' ').collect::<Vec<_>>().as_slice() {
        [device, driver, node] if !fields.split(' ').any(str::is_empty) => Ok(Word::Guarded {
            device: (*device).into(),
            driver: (*driver).into(),
            node: (*node).into(),
        }),
        _ => Err(format!(
            "the petter's last line is not the three fields its contract has: {line:?}"
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // the two records word for word from lab-tools lease-petter/tests/klog.rs at a9110915, as `dmesg` shows them:
    // the kernel takes the `<4>` off the text and puts its time stamp before it
    const GUARDED_LINE: &str =
        "[    4.100000] lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt 17c10000.watchdog";
    const UNGUARDED_LINE: &str = "[    4.000000] lpoco-lease-petter: UNGUARDED: no watchdog at /dev/watchdog0: there is no such device - no watchdog guards the boot and the lease is not read: it ends at the window unless a watchdog is taken first; asked again every beat";

    fn guarded() -> Word {
        Word::Guarded {
            device: "/dev/watchdog0".into(),
            driver: "qcom_wdt".into(),
            node: "17c10000.watchdog".into(),
        }
    }

    #[test]
    fn the_two_lines_are_read_and_the_last_is_the_truth() {
        let unguarded = Word::Unguarded {
            why: "no watchdog at /dev/watchdog0: there is no such device".into(),
        };
        assert_eq!(last_word(GUARDED_LINE), Some(Ok(guarded())));
        assert_eq!(last_word(UNGUARDED_LINE), Some(Ok(unguarded.clone())));
        let later = format!("{UNGUARDED_LINE}\r\nsomething else\r\n{GUARDED_LINE}\r\n");
        assert_eq!(last_word(&later), Some(Ok(guarded())));
        let sooner = format!("{GUARDED_LINE}\n{UNGUARDED_LINE}\n");
        assert_eq!(last_word(&sooner), Some(Ok(unguarded)));
    }

    #[test]
    fn other_lines_holding_the_word_are_not_the_petters() {
        let others = "[ 1.0] foo: GUARDED: /dev/watchdog0 qcom_wdt x\n\
                      [ 2.0] mm: UNGUARDED access\n\
                      [ 3.0] lpoco-lease-petter: found the watchdog /dev/watchdog0: watchdog0, driver qcom_wdt - opening it\n\
                      [ 4.0] lpoco-lease-petter: holding the watchdog /dev/watchdog0\n";
        assert_eq!(last_word(others), None);
        assert_eq!(last_word(""), None);
        // the lines between them change nothing
        let among = format!("{GUARDED_LINE}\n{others}");
        assert_eq!(last_word(&among), Some(Ok(guarded())));
    }

    #[test]
    fn a_line_that_is_not_as_the_contract_has_it_is_not_guessed_from() {
        let cut = "[ 4.1] lpoco-lease-petter: GUARDED: /dev/watchdog0 qcom_wdt";
        assert!(matches!(last_word(cut), Some(Err(_))));
        let more = format!("{GUARDED_LINE} and more");
        assert!(matches!(last_word(&more), Some(Err(_))));
    }
}
