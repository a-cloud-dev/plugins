use acloud::Timestamp;
use acloud::serde_json::Value;

use super::Happened;

pub const NOTHING: &str = "0000000000000000000000000000000000000000";
const MOST_COMMITS: usize = 200;
pub const SHORT_HASH: usize = 10;

pub fn text<'a>(report: &'a Value, at: &str) -> &'a str {
    report
        .pointer(at)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

pub fn number(report: &Value, at: &str) -> i64 {
    report
        .pointer(at)
        .and_then(Value::as_i64)
        .unwrap_or_default()
}

pub fn flag(report: &Value, at: &str) -> bool {
    report
        .pointer(at)
        .and_then(Value::as_bool)
        .unwrap_or_default()
}

pub fn first<'a>(report: &'a Value, places: &[&str]) -> &'a str {
    places
        .iter()
        .map(|at| text(report, at))
        .find(|found| !found.is_empty())
        .unwrap_or_default()
}

pub fn moment(text: &str) -> Option<i64> {
    let read = |text: &str| text.parse().ok().map(Timestamp::unix_seconds);
    read(text).or_else(|| read(&text.replacen(" UTC", "Z", 1).replacen(' ', "T", 1)))
}

fn commit(sent: &Value) -> Happened {
    let message = text(sent, "/message");
    Happened {
        kind: "commit",
        reference: text(sent, "/id").to_owned(),
        title: message.lines().next().unwrap_or_default().to_owned(),
        url: text(sent, "/url").to_owned(),
        state: "",
        author: first(sent, &["/author/name", "/author/username"]).to_owned(),
        at: moment(text(sent, "/timestamp")),
        names: message.to_owned(),
        commit: String::new(),
    }
}

pub struct Pushed<'a> {
    pub repository: &'a str,
    pub branches: String,
    pub author: &'a str,
}

fn branch(report: &Value, pushed: &Pushed<'_>) -> Option<Happened> {
    let name = text(report, "/ref").strip_prefix("refs/heads/")?;
    let is_gone = text(report, "/after") == NOTHING;
    let is_new = text(report, "/before") == NOTHING;
    (is_new || is_gone).then(|| Happened {
        kind: "branch",
        reference: format!("{}#{name}", pushed.repository),
        title: name.to_owned(),
        url: format!("{}{name}", pushed.branches),
        state: if is_gone { "gone" } else { "open" },
        author: pushed.author.to_owned(),
        at: None,
        names: name.to_owned(),
        commit: String::new(),
    })
}

pub fn push(report: &Value, pushed: &Pushed<'_>) -> Vec<Happened> {
    let commits = report.pointer("/commits").and_then(Value::as_array);
    let commits = commits.into_iter().flatten();
    branch(report, pushed)
        .into_iter()
        .chain(
            commits
                .filter(|sent| text(sent, "/id").len() >= SHORT_HASH)
                .take(MOST_COMMITS)
                .map(commit),
        )
        .collect()
}
