use acloud_plugin_sdk::{collections, files, links, users};
use serde_json::{Value, json};

fn bootstrap() -> Result<Value, String> {
    let mut projects = collections::list("projects", 100)?;
    let mut issues = collections::list("issues", 500)?;
    if projects.is_empty() {
        let seeded = collections::insert(
            "projects",
            &json!({ "name": "Product Roadmap", "key": "PROD", "description": "Core milestones, sprints, and deliverables" }),
        )?;
        if let Some(project_id) = seeded.get("id").and_then(Value::as_i64) {
            let defaults = [
                ("PROD-1", "Set up 1-Click Plugin Store", "done", "high", "Sprint 1"),
                ("PROD-2", "Migrate Wiki & Projects to WASM plugins", "in_progress", "high", "Sprint 1"),
                ("PROD-3", "Ship DOCX, XLSX & PPTX editor plugins", "review", "medium", "Sprint 1"),
                ("PROD-4", "Connect Drive files & Wiki specs", "backlog", "medium", "Sprint 2"),
            ];
            for (code, title, status, priority, sprint) in defaults {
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
                        "assignee": ""
                    }),
                );
            }
            projects = collections::list("projects", 100)?;
            issues = collections::list("issues", 500)?;
        }
    }
    let me = users::me().unwrap_or(Value::Null);
    let team = users::list().unwrap_or_default();
    let drive_files = files::list(None).unwrap_or_default();
    Ok(json!({
        "ok": true,
        "me": me,
        "users": team,
        "projects": projects,
        "issues": issues,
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
        "project.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("projects", id)?;
            Ok(json!({ "ok": true }))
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
            collections::insert(
                "issues",
                &json!({
                    "projectId": project_id,
                    "code": code,
                    "title": payload.get("title").and_then(Value::as_str).unwrap_or("New issue"),
                    "description": payload.get("description").and_then(Value::as_str).unwrap_or(""),
                    "status": payload.get("status").and_then(Value::as_str).unwrap_or("backlog"),
                    "priority": payload.get("priority").and_then(Value::as_str).unwrap_or("medium"),
                    "sprint": payload.get("sprint").and_then(Value::as_str).unwrap_or("Sprint 1"),
                    "assignee": payload.get("assignee").and_then(Value::as_str).unwrap_or("")
                }),
            )
        }
        "issue.update" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            let existing = collections::get("issues", id)?.ok_or("issue not found")?;
            let mut data = existing.get("data").cloned().unwrap_or_else(|| json!({}));
            if let Some(obj) = data.as_object_mut() {
                for field in ["title", "description", "status", "priority", "sprint", "assignee"] {
                    if let Some(val) = payload.get(field) {
                        obj.insert(field.to_owned(), val.clone());
                    }
                }
            }
            collections::update("issues", id, &data)
        }
        "issue.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("issues", id)?;
            Ok(json!({ "ok": true }))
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
