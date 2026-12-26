use acloud::serde_json::Value;

use super::read::{Pushed, first, flag, moment, number, push, text};
use super::{Happened, Repository};

pub fn repository(report: &Value) -> Repository<'_> {
    Repository {
        name: text(report, "/repository/full_name"),
        page: text(report, "/repository/html_url"),
    }
}

fn pull(report: &Value) -> Happened {
    let number = number(report, "/pull_request/number");
    let title = text(report, "/pull_request/title");
    let state = if flag(report, "/pull_request/merged") {
        "merged"
    } else if text(report, "/pull_request/state") == "closed" {
        "closed"
    } else if flag(report, "/pull_request/draft") {
        "draft"
    } else {
        "open"
    };
    Happened {
        kind: "pull",
        reference: format!("{}#{number}", repository(report).name),
        title: title.to_owned(),
        url: text(report, "/pull_request/html_url").to_owned(),
        state,
        author: first(
            report,
            &["/pull_request/user/full_name", "/pull_request/user/login"],
        )
        .to_owned(),
        at: moment(text(report, "/pull_request/updated_at")),
        names: format!("{title}\n{}", text(report, "/pull_request/head/ref")),
        commit: String::new(),
    }
}

fn build(report: &Value) -> Happened {
    let name = first(
        report,
        &["/workflow_run/name", "/workflow_run/display_title"],
    );
    let branch = text(report, "/workflow_run/head_branch");
    let state = match text(report, "/workflow_run/conclusion") {
        "" => "running",
        "success" | "neutral" => "passed",
        "cancelled" | "skipped" | "stale" => "stopped",
        _ => "failed",
    };
    let message = text(report, "/workflow_run/head_commit/message");
    Happened {
        kind: "build",
        reference: format!("{}#{name}#{branch}", repository(report).name),
        title: format!("{name} · {branch}"),
        url: text(report, "/workflow_run/html_url").to_owned(),
        state,
        author: text(report, "/workflow_run/actor/login").to_owned(),
        at: moment(text(report, "/workflow_run/updated_at")),
        names: format!("{branch}\n{message}"),
        commit: text(report, "/workflow_run/head_sha").to_owned(),
    }
}

fn deployment(report: &Value) -> Happened {
    let place = text(report, "/deployment/environment");
    let state = match text(report, "/deployment_status/state") {
        "success" => "passed",
        "failure" | "error" => "failed",
        "inactive" => "stopped",
        _ => "running",
    };
    let reference = text(report, "/deployment/ref");
    let addresses = [
        "/deployment_status/environment_url",
        "/deployment_status/log_url",
        "/deployment_status/target_url",
    ];
    Happened {
        kind: "deploy",
        reference: format!("{}#{place}", repository(report).name),
        title: place.to_owned(),
        url: first(report, &addresses).to_owned(),
        state,
        author: text(report, "/deployment_status/creator/login").to_owned(),
        at: moment(text(report, "/deployment_status/updated_at")),
        names: format!("{reference}\n{}", text(report, "/deployment/description")),
        commit: text(report, "/deployment/sha").to_owned(),
    }
}

pub fn read(report: &Value) -> Vec<Happened> {
    if report.get("pull_request").is_some() {
        return vec![pull(report)];
    }
    if report.get("deployment_status").is_some() {
        return vec![deployment(report)];
    }
    if report.get("workflow_run").is_some() {
        return vec![build(report)];
    }
    let place = match report.get("compare_url").is_some() {
        true => "src/branch",
        false => "tree",
    };
    let pushed = Pushed {
        repository: repository(report).name,
        branches: format!("{}/{place}/", text(report, "/repository/html_url")),
        author: first(
            report,
            &["/pusher/full_name", "/pusher/name", "/pusher/login"],
        ),
    };
    push(report, &pushed)
}
