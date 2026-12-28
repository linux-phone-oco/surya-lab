//! How the root's health check is judged, by every run that asks for it: its own exit, held to the report it left.
//! lpoco-health writes a test that fails in a declared gap as `fail` like any other, and only its exit and its summary
//! know it for a gap (lab-tools health/src/main.rs, `verdict`): so do the lines here, by the same declaration.

use serde::Deserialize;

/// One test as lpoco-health reports it, one JSON line each; the fields the judgement reads.
#[derive(Deserialize)]
struct Finding {
    component: String,
    test: String,
    outcome: String,
    #[serde(default)]
    detail: String,
}

/// The tests of a report, among the service's own words. None at all, or a line cut off, is no report.
fn findings(report: &str) -> Result<Vec<Finding>, String> {
    let found = report
        .lines()
        .filter(|l| l.starts_with('{'))
        .map(|l| serde_json::from_str(l).map_err(|_| "its report has a line that is not whole"))
        .collect::<Result<Vec<Finding>, _>>()?;
    if found.is_empty() {
        return Err("it left no report".into());
    }
    Ok(found)
}

/// Passes where the check ended with status 0 and its report, there and whole, has no test failed but in `gaps`. A
/// `skip` is a test not measured, and stops nothing. Else each reason on a line of its own.
pub fn well(status: &str, report: &str, gaps: &[String]) -> Result<(), String> {
    let mut wrong = Vec::new();
    if status != "0" {
        wrong.push(format!("the health check ended with status {status}"));
    }
    match findings(report) {
        Err(why) => wrong.push(format!("the health check: {why}")),
        Ok(found) => wrong.extend(
            found
                .iter()
                .filter(|f| f.outcome == "fail" && !gaps.contains(&f.component))
                .map(|f| format!("{} {}: {}", f.component, f.test, f.detail)),
        ),
    }
    wrong
        .is_empty()
        .then_some(())
        .ok_or_else(|| wrong.join("\n"))
}

/// The components `[health] gaps` of device.toml declares, read by the type that owns the format.
pub(crate) fn declared_gaps() -> Result<Vec<String>, String> {
    let file = crate::reach::base().join("device.toml");
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    lpoco_manifest::Manifest::parse(&text)
        .map(|m| m.health.gaps.components())
        .map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
#[path = "health_tests.rs"]
pub(crate) mod tests;
