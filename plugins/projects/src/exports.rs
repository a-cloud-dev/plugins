#[acloud::export(version = "1.0.0")]
pub mod api {
    use acloud::prelude::*;

    pub struct Issue {
        pub key: String,
        pub project_key: String,
        pub title: String,
        pub status: String,
        pub done: bool,
        pub priority: u32,
        pub due: Option<String>,
        pub assignee: Option<String>,
        pub href: String,
        pub version: u64,
    }

    pub struct Page {
        pub items: Vec<Issue>,
        pub next: Option<String>,
    }

    pub struct NewIssue {
        pub project_key: String,
        pub title: String,
        pub text: Option<String>,
        pub file: Option<String>,
    }

    pub fn get_many(keys: Vec<String>) -> Result<Vec<Issue>> {
        crate::offered::get_many(&keys)
    }

    pub fn assigned(cursor: Option<String>, limit: u32) -> Result<Page> {
        crate::offered::assigned(cursor.as_deref(), limit)
    }

    pub fn search(text: String, cursor: Option<String>, limit: u32) -> Result<Page> {
        crate::offered::search(&text, cursor.as_deref(), limit)
    }

    pub fn create(issue: NewIssue) -> Result<Issue> {
        crate::offered::create(issue)
    }
}
