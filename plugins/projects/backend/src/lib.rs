use acloud_plugin_sdk::{collections, files, links, users};
use serde_json::{Value, json};

fn log_activity(project_id: i64, issue_code: &str, summary: &str) {
    let me = users::me().unwrap_or(Value::Null);
    let actor = me
        .get("displayName")
        .or_else(|| me.get("username"))
        .and_then(Value::as_str)
        .unwrap_or("Member");
    let _ = collections::insert(
        "activity",
        &json!({ "projectId": project_id, "code": issue_code, "actor": actor, "summary": summary }),
    );
}

fn bootstrap() -> Result<Value, String> {
    let mut projects = collections::list("projects", 100)?;
    let mut issues = collections::list("issues", 500)?;
    let mut releases = collections::list("releases", 100)?;
    if projects.is_empty() {
        let seeded = collections::insert(
            "projects",
            &json!({ "name": "Product Roadmap", "key": "PROD", "description": "Core milestones, sprints, and deliverables" }),
        )?;
        if let Some(project_id) = seeded.get("id").and_then(Value::as_i64) {
            let _ = collections::insert(
                "releases",
                &json!({ "projectId": project_id, "name": "v1.0 Launch", "status": "in_progress", "targetDate": "2026-06-30" }),
            );
            let defaults = [
                ("PROD-1", "Set up 1-Click Plugin Store", "done", "high", "Sprint 1", "v1.0 Launch", 4.0),
                ("PROD-2", "Ship modular WASM Office engines", "in_progress", "high", "Sprint 1", "v1.0 Launch", 6.5),
                ("PROD-3", "Full Wiki & Projects suite parity", "review", "medium", "Sprint 1", "v1.0 Launch", 3.0),
                ("PROD-4", "Connect Drive files & Wiki specs", "backlog", "medium", "Sprint 2", "v1.0 Launch", 0.0),
            ];
            for (code, title, status, priority, sprint, release, hours) in defaults {
                let _ = collections::insert(
                    "issues",
                    &json!({
                        "projectId": project_id,
                        "code": code,
                        "title": title,
                        "description": "",
                        "status": status,
                        "priority": priority,
                        "sprint": sprint,
                        "release": release,
                        "assignee": "",
                        "labels": [],
                        "loggedHours": hours
                    }),
                );
            }
            projects = collections::list("projects", 100)?;
            issues = collections::list("issues", 500)?;
            releases = collections::list("releases", 100)?;
        }
    }
    let comments = collections::list("comments", 500).unwrap_or_default();
    let activity = collections::list("activity", 200).unwrap_or_default();
    let me = users::me().unwrap_or(Value::Null);
    let team = users::list().unwrap_or_default();
    let drive_files = files::list(None).unwrap_or_default();
    Ok(json!({
        "ok": true,
        "me": me,
        "users": team,
        "projects": projects,
        "issues": issues,
        "releases": releases,
        "comments": comments,
        "activity": activity,
        "files": drive_files
    }))
}

fn handle(action: &str, payload: Value) -> Result<Value, String> {
    match action {
        "bootstrap" => bootstrap(),
        "project.create" => {
            let name = payload.get("name").and_then(Value::as_str).unwrap_or("New Project").trim();
            let key = payload.get("key").and_then(Value::as_str).unwrap_or("PRJ").trim().to_uppercase();
            let desc = payload.get("description").and_then(Value::as_str).unwrap_or("");
            collections::insert("projects", &json!({ "name": name, "key": key, "description": desc }))
        }
        "issue.create" => {
            let project_id = payload.get("projectId").and_then(Value::as_i64).ok_or("missing projectId")?;
            let existing = collections::list("issues", 500)?;
            let count = existing
                .iter()
                .filter(|item| item.pointer("/data/projectId").and_then(Value::as_i64) == Some(project_id))
                .count()
                + 1;
            let key = payload.get("projectKey").and_then(Value::as_str).unwrap_or("TSK");
            let code = format!("{key}-{count}");
            let title = payload.get("title").and_then(Value::as_str).unwrap_or("New issue");
            let created = collections::insert(
                "issues",
                &json!({
                    "projectId": project_id,
                    "code": code,
                    "title": title,
                    "description": payload.get("description").and_then(Value::as_str).unwrap_or(""),
                    "status": payload.get("status").and_then(Value::as_str).unwrap_or("backlog"),
                    "priority": payload.get("priority").and_then(Value::as_str).unwrap_or("medium"),
                    "sprint": payload.get("sprint").and_then(Value::as_str).unwrap_or("Sprint 1"),
                    "release": payload.get("release").and_then(Value::as_str).unwrap_or(""),
                    "assignee": payload.get("assignee").and_then(Value::as_str).unwrap_or(""),
                    "labels": payload.get("labels").cloned().unwrap_or_else(|| json!([])),
                    "loggedHours": 0.0
                }),
            )?;
            log_activity(project_id, &code, &format!("Created issue \"{title}\""));
            Ok(created)
        }
        "issue.update" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            let existing = collections::get("issues", id)?.ok_or("issue not found")?;
            let mut data = existing.get("data").cloned().unwrap_or_else(|| json!({}));
            let project_id = data.get("projectId").and_then(Value::as_i64).unwrap_or(0);
            let code = data.get("code").and_then(Value::as_str).unwrap_or("ISSUE").to_owned();
            if let Some(obj) = data.as_object_mut() {
                for field in [
                    "title",
                    "description",
                    "status",
                    "priority",
                    "sprint",
                    "release",
                    "assignee",
                    "labels",
                    "loggedHours",
                ] {
                    if let Some(val) = payload.get(field) {
                        obj.insert(field.to_owned(), val.clone());
                    }
                }
            }
            if let Some(status) = payload.get("status").and_then(Value::as_str) {
                log_activity(project_id, &code, &format!("Moved {code} to {status}"));
            }
            collections::update("issues", id, &data)
        }
        "issue.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("issues", id)?;
            Ok(json!({ "ok": true }))
        }
        "comment.create" => {
            let issue_id = payload.get("issueId").and_then(Value::as_i64).ok_or("missing issueId")?;
            let body = payload.get("body").and_then(Value::as_str).unwrap_or("").trim();
            if body.is_empty() {
                return Err("empty comment".to_owned());
            }
            let me = users::me().unwrap_or(Value::Null);
            let author = me
                .get("displayName")
                .or_else(|| me.get("username"))
                .and_then(Value::as_str)
                .unwrap_or("Member");
            collections::insert("comments", &json!({ "issueId": issue_id, "author": author, "body": body }))
        }
        "worklog.add" => {
            let issue_id = payload.get("issueId").and_then(Value::as_i64).ok_or("missing issueId")?;
            let hours = payload.get("hours").and_then(Value::as_f64).unwrap_or(0.0);
            let note = payload.get("note").and_then(Value::as_str).unwrap_or("");
            let existing = collections::get("issues", issue_id)?.ok_or("issue not found")?;
            let mut data = existing.get("data").cloned().unwrap_or_else(|| json!({}));
            let project_id = data.get("projectId").and_then(Value::as_i64).unwrap_or(0);
            let code = data.get("code").and_then(Value::as_str).unwrap_or("ISSUE").to_owned();
            let prev = data.get("loggedHours").and_then(Value::as_f64).unwrap_or(0.0);
            if let Some(obj) = data.as_object_mut() {
                obj.insert("loggedHours".to_owned(), json!(prev + hours));
            }
            log_activity(project_id, &code, &format!("Logged {hours}h on {code}: {note}"));
            collections::update("issues", issue_id, &data)
        }
        "release.create" => {
            let project_id = payload.get("projectId").and_then(Value::as_i64).ok_or("missing projectId")?;
            let name = payload.get("name").and_then(Value::as_str).unwrap_or("Release").trim();
            let target = payload.get("targetDate").and_then(Value::as_str).unwrap_or("");
            collections::insert(
                "releases",
                &json!({ "projectId": project_id, "name": name, "status": "planned", "targetDate": target }),
            )
        }
        "release.update" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            let existing = collections::get("releases", id)?.ok_or("release not found")?;
            let mut data = existing.get("data").cloned().unwrap_or_else(|| json!({}));
            if let Some(obj) = data.as_object_mut() {
                for field in ["name", "status", "targetDate"] {
                    if let Some(val) = payload.get(field) {
                        obj.insert(field.to_owned(), val.clone());
                    }
                }
            }
            collections::update("releases", id, &data)
        }
        "issue.link_file" => {
            let issue_id = payload.get("issueId").and_then(Value::as_i64).ok_or("missing issueId")?;
            let file_id = payload.get("fileId").and_then(Value::as_i64).ok_or("missing fileId")?;
            let title = payload.get("title").and_then(Value::as_str).unwrap_or("Linked issue");
            links::upsert(&json!({
                "targetKind": "file",
                "targetId": file_id.to_string(),
                "externalKind": "project_issue",
                "externalId": issue_id.to_string(),
                "title": title,
                "status": "linked",
                "tone": "neutral",
                "url": format!("/apps/projects?issue={issue_id}")
            }))
        }
        _ => Err(format!("unknown action `{action}`")),
    }
}

acloud_plugin_sdk::export_plugin!(handle);
