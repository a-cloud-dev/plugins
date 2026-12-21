wit_bindgen::generate!({
    path: ["../contracts", "wit"],
    world: "acloud:projects-provider-proof/provider@0.1.0",
    generate_all
});

use exports::acloud::projects_read::lookup::{Guest, IssueSummary, ReadError};

const FIXTURE: &str = include_str!(env!("ACLOUD_PROJECTS_PROOF_FIXTURE"));

struct ProjectsProvider;

fn issue_from_record(row: &str, requested_key: &str) -> Option<IssueSummary> {
    let (key, rest) = row.split_once('\t')?;
    if !key.eq_ignore_ascii_case(requested_key) {
        return None;
    }
    let (summary, resolved) = rest.split_once('\t')?;
    Some(IssueSummary {
        key: key.to_owned(),
        summary: summary.to_owned(),
        resolved: resolved.parse().ok()?,
    })
}

impl Guest for ProjectsProvider {
    fn read_issue(key: String) -> Result<IssueSummary, ReadError> {
        FIXTURE
            .lines()
            .find_map(|row| issue_from_record(row, &key))
            .ok_or(ReadError::NotFound)
    }
}

export!(ProjectsProvider);
