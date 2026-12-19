use acloud_plugin_sdk::{collections, files, links, users};
use serde_json::{Value, json};

fn bootstrap() -> Result<Value, String> {
    let mut spaces = collections::list("spaces", 100)?;
    let mut pages = collections::list("pages", 500)?;
    if spaces.is_empty() {
        let seeded = collections::insert(
            "spaces",
            &json!({ "name": "Team Handbook", "key": "TEAM", "icon": "book", "description": "Shared team knowledge base" }),
        )?;
        if let Some(space_id) = seeded.get("id").and_then(Value::as_i64) {
            let _ = collections::insert(
                "pages",
                &json!({
                    "spaceId": space_id,
                    "parentId": null,
                    "title": "Welcome to a.cloud Wiki",
                    "body": "# Welcome to Wiki\n\nThis Wiki runs as a blazing-fast **1-Click WebAssembly plugin** stored directly in your PostgreSQL database.\n\n- Create spaces for every team or product\n- Organize nested pages with live Markdown preview\n- Link files directly from **Drive**\n- Restore any revision with one click\n",
                    "starred": true,
                    "labels": ["onboarding"]
                }),
            );
            spaces = collections::list("spaces", 100)?;
            pages = collections::list("pages", 500)?;
        }
    }
    let me = users::me().unwrap_or(Value::Null);
    let drive_files = files::list(None).unwrap_or_default();
    Ok(json!({
        "ok": true,
        "me": me,
        "spaces": spaces,
        "pages": pages,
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
        "space.delete" => {
            let id = payload.get("id").and_then(Value::as_i64).ok_or("missing id")?;
            collections::delete("spaces", id)?;
            Ok(json!({ "ok": true }))
        }
        "page.create" => {
            let space_id = payload.get("spaceId").and_then(Value::as_i64).ok_or("missing spaceId")?;
            let parent_id = payload.get("parentId").and_then(Value::as_i64);
            let title = payload.get("title").and_then(Value::as_str).unwrap_or("Untitled page");
            let body = payload.get("body").and_then(Value::as_str).unwrap_or("");
            collections::insert(
                "pages",
                &json!({
                    "spaceId": space_id,
                    "parentId": parent_id,
                    "title": title,
                    "body": body,
                    "starred": false,
                    "labels": []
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
                if let Some(starred) = payload.get("starred").and_then(Value::as_bool) {
                    obj.insert("starred".to_owned(), json!(starred));
                }
                if let Some(labels) = payload.get("labels") {
                    obj.insert("labels".to_owned(), labels.clone());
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
