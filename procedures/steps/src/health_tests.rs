use super::*;

/// What the root on surya's storage left on 2026-12-28 (the write day's step 11, its keeper's 10-health-report.txt), its
/// lines cut to the fields the judgement reads: it ended with status 0 and holds three `fail` lines, all declared gaps.
pub(crate) const WRITTEN_ROOT: &str =
    include_str!("../tests/fixtures/health-of-the-written-root.cap");

/// A line of that report, and the same test failed.
const PASSED: &str = r#""test":"gadget-enumerates","outcome":"pass""#;
const FAILED: &str = r#""test":"gadget-enumerates","outcome":"fail""#;

/// The same report with one test failed that is no declared gap.
pub(crate) fn one_more_fails() -> String {
    assert_eq!(WRITTEN_ROOT.matches(PASSED).count(), 1);
    WRITTEN_ROOT.replace(PASSED, FAILED)
}

fn gaps() -> Vec<String> {
    declared_gaps().unwrap()
}

#[test]
fn a_report_whose_only_fails_are_the_declared_gaps_is_well() {
    assert_eq!(WRITTEN_ROOT.matches(r#""outcome":"fail""#).count(), 3);
    assert_eq!(well("0", WRITTEN_ROOT, &gaps()), Ok(()));
}

/// Whatever the status says: a report beside a status that is not its own must not pass.
#[test]
fn one_fail_that_is_no_declared_gap_stops_and_is_the_only_one_named() {
    for status in ["0", "1"] {
        let why = well(status, &one_more_fails(), &gaps()).unwrap_err();
        assert!(why.contains("usb gadget-enumerates: "), "{why}");
        assert!(!why.contains("fingerprint"), "{why}");
    }
}

#[test]
fn a_fail_stops_where_its_gap_is_not_declared() {
    let why = well("0", WRITTEN_ROOT, &["fingerprint".into()]).unwrap_err();
    assert!(
        why.contains("camera-rear") && why.contains("camera-front"),
        "{why}"
    );
}

#[test]
fn a_status_other_than_0_stops_whatever_the_report_says() {
    let why = well("1", WRITTEN_ROOT, &gaps()).unwrap_err();
    assert!(why.contains("status 1"), "{why}");
}

/// The service's own words alone are no report, nor is one whose last line was cut off.
#[test]
fn a_report_that_is_missing_empty_or_cut_off_stops() {
    let words: String = WRITTEN_ROOT
        .lines()
        .filter(|l| !l.starts_with('{'))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(words.contains("healthy: 50 pass"));
    let cut = &WRITTEN_ROOT[..WRITTEN_ROOT.len() - 20];
    for report in ["", &words, cut] {
        assert!(well("0", report, &gaps()).is_err(), "{report}");
    }
}
