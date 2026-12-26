use acloud::serde_json::Value;

use super::read::{Pushed, first, flag, moment, number, push, text};
use super::{Happened, Repository};

pub fn repository(report: &Value) -> Repository<'_> {
    Repository {
        name: text(report, "/project/path_with_namespace"),
        page: text(report, "/project/web_url"),
    }
}

fn merge_request(report: &Value) -> Happened {
    let title = text(report, "/object_attributes/title");
    let state = match text(report, "/object_attributes/state") {
        "merged" => "merged",
        "closed" => "closed",
        _ if flag(report, "/object_attributes/draft") => "draft",
        _ => "open",
    };
    Happened {
        kind: "pull",
        reference: format!(
            "{}!{}",
            repository(report).name,
            number(report, "/object_attributes/iid")
        ),
        title: title.to_owned(),
        url: text(report, "/object_attributes/url").to_owned(),
        state,
        author: text(report, "/user/name").to_owned(),
        at: moment(text(report, "/object_attributes/updated_at")),
        names: format!(
            "{title}\n{}",
            text(report, "/object_attributes/source_branch")
        ),
        commit: String::new(),
    }
}

fn pipeline(report: &Value) -> Happened {
    let branch = text(report, "/object_attributes/ref");
    let state = match text(report, "/object_attributes/status") {
        "success" => "passed",
        "failed" => "failed",
        "canceled" | "skipped" => "stopped",
        _ => "running",
    };
    let id = number(report, "/object_attributes/id");
    Happened {
        kind: "build",
        reference: format!("{}#{branch}", repository(report).name),
        title: format!("Pipeline {id} · {branch}"),
        url: format!("{}/-/pipelines/{id}", text(report, "/project/web_url")),
        state,
        author: text(report, "/user/name").to_owned(),
        at: moment(text(report, "/object_attributes/finished_at"))
            .or_else(|| moment(text(report, "/object_attributes/created_at"))),
        names: format!("{branch}\n{}", text(report, "/commit/message")),
        commit: text(report, "/object_attributes/sha").to_owned(),
    }
}

fn deployment(report: &Value) -> Happened {
    let place = text(report, "/environment");
    let state = match text(report, "/status") {
        "success" => "passed",
        "failed" => "failed",
        "canceled" => "stopped",
        _ => "running",
    };
    Happened {
        kind: "deploy",
        reference: format!("{}#{place}", repository(report).name),
        title: place.to_owned(),
        url: first(report, &["/environment_external_url", "/deployable_url"]).to_owned(),
        state,
        author: text(report, "/user/name").to_owned(),
        at: None,
        names: format!(
            "{}\n{}",
            text(report, "/ref"),
            text(report, "/commit_title")
        ),
        commit: text(report, "/commit_url")
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_owned(),
    }
}

pub fn read(report: &Value) -> Vec<Happened> {
    match text(report, "/object_kind") {
        "merge_request" => vec![merge_request(report)],
        "deployment" => vec![deployment(report)],
        "pipeline" => vec![pipeline(report)],
        _ => push(
            report,
            &Pushed {
                repository: repository(report).name,
                branches: format!("{}/-/tree/", text(report, "/project/web_url")),
                author: text(report, "/user_name"),
            },
        ),
    }
}
