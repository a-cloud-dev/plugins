use std::path::PathBuf;

use acloud_pdf::{INPUT, Request, Step, run_job};
use serde_json::json;

const MINIMAL: &str = "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 200 100]>>endobj\ntrailer<</Root 1 0 R/Size 4>>\n%%EOF\n";

fn worker() -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let found = ["ACLOUD_PDF_WORKER"]
        .iter()
        .filter_map(|name| std::env::var_os(name).map(PathBuf::from))
        .chain([root.join("../../target/debug/acloud-pdf")])
        .find(|path| path.is_file());
    assert!(
        found.is_some() || std::env::var_os("CI").is_none(),
        "the worker must be built: cargo build --manifest-path crates/pdf/worker/Cargo.toml --target-dir target"
    );
    found
}

fn request(steps: Vec<Step>, collect: &[&str]) -> Request {
    Request {
        password: None,
        steps,
        collect: collect.iter().map(|name| (*name).to_owned()).collect(),
        collect_new: false,
    }
}

#[tokio::test]
async fn the_worker_reads_and_edits_a_pdf_in_its_sandbox() {
    let Some(program) = worker() else {
        eprintln!("skipped: the pdf worker is not built");
        return;
    };
    let files = vec![(INPUT.to_owned(), MINIMAL.as_bytes().to_vec())];
    let steps = vec![
        Step::new("page_rotate", json!({ "degrees": 90 })),
        Step::new("doc_save", json!({ "path": "out.pdf", "full": true })),
        Step::new("doc_info", json!({})),
    ];
    let done = run_job(&program, &request(steps, &["out.pdf"]), &files)
        .await
        .expect("job");
    let saved = done.file("out.pdf").expect("saved file");
    assert!(saved.starts_with(b"%PDF"));
    assert_eq!(done.reply.results[2]["pages"][0]["rotation"], 90);
}

#[tokio::test]
async fn the_worker_refuses_tools_that_are_not_allowed_and_garbage_files() {
    let Some(program) = worker() else {
        eprintln!("skipped: the pdf worker is not built");
        return;
    };
    let files = vec![(INPUT.to_owned(), MINIMAL.as_bytes().to_vec())];
    let denied = vec![Step::new("doc_print", json!({}))];
    assert!(
        run_job(&program, &request(denied, &[]), &files)
            .await
            .is_err()
    );
    let garbage = vec![(INPUT.to_owned(), b"not a pdf at all".to_vec())];
    let info = vec![Step::new("doc_info", json!({}))];
    assert!(
        run_job(&program, &request(info, &[]), &garbage)
            .await
            .is_err()
    );
}
