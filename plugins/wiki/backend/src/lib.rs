use acloud_plugin_sdk::{collections, files, links, users};
use serde_json::{Value, json};

fn bootstrap() -> Result<Value, String> {
    let mut spaces = collections::list("spaces", 100)?;
    let mut pages = collections::list("pages", 500)?;
    let mut templates = collections::list("templates", 50)?;
    if spaces.is_empty() {
        let seeded = collections::insert(
            "spaces",
            &json!({ "name": "Team Handbook", "key": "TEAM", "description": "Shared team knowledge base" }),
        )?;
        if let Some(space_id) = seeded.get("id").and_then(Value::as_i64) {
            let root = collections::insert(
                "pages",
                &json!({
                    "spaceId": space_id,
                    "parentId": null,
                    "title": "Welcome to a.cloud Wiki",
                    "body": "# Welcome to Wiki\n\nFull-featured **1-Click WebAssembly Wiki** backed by PostgreSQL.\n\n- Nested page trees & spaces\n- Templates, comments & reactions\n- Revision history, trash restore & Drive links\n",
                    "starred": true,
                    "trashed": false,
                    "labels": ["onboarding", "handbook"],
                    "reactions": { "👍": 1 }
                }),
            )?;
            if let Some(root_id) = root.get("id").and_then(Value::as_i64) {
                let _ = collections::insert(
                    "pages",
                    &json!({
                        "spaceId": space_id,
                        "parentId": root_id,
                        "title": "Architecture & Guidelines",
                        "body": "# Architecture\n\nDocument design decisions, RFCs, and runbooks in nested sub-pages.\n",
                        "starred": false,
                        "trashed": false,
                        "labels": ["engineering"],
                        "reactions": {}
                    }),
                );
            }
            spaces = collections::list("spaces", 100)?;
            pages = collections::list("pages", 500)?;
        }
    }
    if templates.is_empty() {
        let builtins = [
            ("Meeting Notes", "# Meeting Notes\n\n**Date:** \n**Attendees:** \n\n## Agenda\n- \n\n## Action Items\n- [ ] \n"),
            ("Technical RFC", "# RFC: Title\n\n## Problem\n\n## Proposal\n\n## Trade-offs\n\n## Rollout Plan\n"),
            ("Incident Runbook", "# Runbook: Service\n\n## Symptoms\n\n## Triage Steps\n1. \n\n## Mitigation\n"),
        ];
        for (name, body) in builtins {
            let _ = collections::insert("templates", &json!({ "name": name, "body": body }));
        }
        templates = collections::list("templates", 50)?;
    }
    let comments = collections::list("comments", 500).unwrap_or_default();
    let me = users::me().unwrap_or(Value::Null);
    let drive_files = files::list(None).unwrap_or_default();
    Ok(json!({
        "ok": true,
        "me": me,
        "spaces": spaces,
        "pages": pages,
        "comments": comments,
        "templates": templates,
        "files": drive_files
    }))
}

fn handle(action: &str, payload: Value) -> Result<Value, String> {
    match action {
        "bootstrap" => bootstrap(),
        "space.create" => {
            let name = payload.get("name").and_then(Value::as_str).unwrap_or("New Space").trim();
            let key = payload.get("key").and_then(Value::as_str).unwrap_or("DOC").trim().to_uppercase();
            let desc = payload.get("description").and_then(Value::as_str).unwrap_or("");
            collections::insert("spaces", &json!({ "name": name, "key": key, "description": desc }))
        }
        "page.create" => {
            let space_id = payload.get("spaceId").and_then(Value::as_i64).ok_or("missing spaceId")?;
            let parent_id = payload.get("parentId").and_then(Value::as_i64);
            let title = payload.get("title").and_then(Value::as_str).unwrap_or("Untitled page");
            let body = payload.get("body").and_then(Value::as_str).unwrap_or("");
            let labels = payload.get("labels").cloned().unwrap_or_else(|| json!([]));
            collections::insert(
                "pages",
                &json!({
                    "spaceId": space_id,
                    "parentId": parent_id,
                    "title": title,
                    "body": body,
                    "starred": false,
                    "trashed": false,
                    "labels": labels,
                    "reactions": {}
                }),
            )
        }
        "page.update" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            let existing = collections::get("pages", id)?.ok_or("page not found")?;
            let mut data = existing.get("data").cloned().unwrap_or_else(|| json!({}));
            if let Some(obj) = data.as_object_mut() {
                if let Some(title) = payload.get("title").and_then(Value::as_str) {
                    obj.insert("title".to_owned(), json!(title));
                }
                if let Some(body) = payload.get("body").and_then(Value::as_str) {
                    let prev_body = obj.get("body").and_then(Value::as_str).unwrap_or("").to_owned();
                    let prev_title = obj.get("title").and_then(Value::as_str).unwrap_or("").to_owned();
                    if prev_body != body {
                        let _ = collections::insert(
                            "revisions",
                            &json!({ "pageId": id, "title": prev_title, "body": prev_body }),
                        );
                    }
                    obj.insert("body".to_owned(), json!(body));
                }
                for key in ["starred", "trashed", "labels", "parentId", "spaceId", "reactions"] {
                    if let Some(val) = payload.get(key) {
                        obj.insert(key.to_owned(), val.clone());
                    }
                }
            }
            collections::update("pages", id, &data)
        }
        "page.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("pages", id)?;
            Ok(json!({ "ok": true }))
        }
        "page.revisions" => {
            let page_id = payload.get("pageId").and_then(Value::as_i64).ok_or("missing pageId")?;
            let all = collections::list("revisions", 200)?;
            let filtered: Vec<Value> = all
                .into_iter()
                .filter(|item| item.pointer("/data/pageId").and_then(Value::as_i64) == Some(page_id))
                .collect();
            Ok(json!({ "ok": true, "revisions": filtered }))
        }
        "comment.create" => {
            let page_id = payload.get("pageId").and_then(Value::as_i64).ok_or("missing pageId")?;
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
            collections::insert("comments", &json!({ "pageId": page_id, "author": author, "body": body }))
        }
        "comment.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("comments", id)?;
            Ok(json!({ "ok": true }))
        }
        "template.create" => {
            let name = payload.get("name").and_then(Value::as_str).unwrap_or("Template").trim();
            let body = payload.get("body").and_then(Value::as_str).unwrap_or("");
            collections::insert("templates", &json!({ "name": name, "body": body }))
        }
        "page.link_file" => {
            let page_id = payload.get("pageId").and_then(Value::as_i64).ok_or("missing pageId")?;
            let file_id = payload.get("fileId").and_then(Value::as_i64).ok_or("missing fileId")?;
            let title = payload.get("title").and_then(Value::as_str).unwrap_or("Drive file");
            links::upsert(&json!({
                "targetKind": "file",
                "targetId": file_id.to_string(),
                "externalKind": "wiki_page",
                "externalId": page_id.to_string(),
                "title": title,
                "status": "linked",
                "tone": "neutral",
                "url": format!("/apps/wiki?page={page_id}")
            }))
        }
        _ => Err(format!("unknown action `{action}`")),
    }
}

acloud_plugin_sdk::export_plugin!(handle);
