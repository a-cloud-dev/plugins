mod common_deck;

use acloud_editor::{CommittedOp, Editor, EditorError, PendingOp, PresentationEditor};
use common_deck::{editor, slide_count, texts};
use serde_json::{Value, json};

type Check = Result<(), EditorError>;

fn replica(author: &str) -> Result<PresentationEditor, EditorError> {
    let mut e = editor()?;
    e.set_author(author);
    Ok(e)
}

fn authored(
    e: &PresentationEditor,
    seq: i64,
    base: i64,
    author: &str,
    command: &str,
    params: Value,
) -> CommittedOp {
    CommittedOp {
        seq,
        base_seq: base,
        author: author.into(),
        name: String::new(),
        command: command.into(),
        params: e.anchored_params(params),
    }
}

fn converge(log: &[CommittedOp]) -> Result<PresentationEditor, EditorError> {
    let mut results = Vec::new();
    for name in ["replica-one", "replica-two"] {
        let mut e = replica(name)?;
        for op in log {
            e.apply_committed(op)?;
        }
        let bytes = e.save("pptx")?;
        results.push((e, bytes));
    }
    let (first, second) = (results.remove(0), results.remove(0));
    assert_eq!(first.1, second.1, "replicas hold the same bytes");
    Ok(first.0)
}

fn notes_of(e: &mut PresentationEditor, slide: usize) -> Result<String, EditorError> {
    Ok(e.view(&json!({"slide": slide}))?["notes"]
        .as_str()
        .unwrap_or_default()
        .to_string())
}

#[test]
fn two_replicas_replaying_the_same_ops_save_identical_bytes() -> Check {
    let mut a = replica("a")?;
    let mut b = replica("b")?;
    a.run("slide.go", json!({"index": 1}))?;
    b.run("slide.go", json!({"index": 2}))?;
    let log = vec![
        authored(&a, 1, 0, "a", "slide.notes", json!({"text": "from a"})),
        authored(&b, 2, 0, "b", "slide.notes", json!({"text": "from b"})),
        authored(&a, 3, 1, "a", "slide.new", json!({})),
    ];
    let mut done = converge(&log)?;
    assert_eq!(notes_of(&mut done, 1)?, "from a");
    assert_eq!(notes_of(&mut done, 3)?, "from b");
    Ok(())
}

#[test]
fn an_edit_follows_its_slide_when_another_author_inserts_or_moves_slides_before_it() -> Check {
    let a = replica("a")?;
    let mut b = replica("b")?;
    let last = slide_count(&mut b)? - 1;
    b.run("slide.go", json!({"index": last}))?;
    let insert = authored(&a, 1, 0, "a", "slide.new", json!({}));
    let note = authored(
        &b,
        2,
        0,
        "b",
        "slide.notes",
        json!({"text": "stays on the third"}),
    );
    let mut done = converge(&[insert, note])?;
    let moved = slide_count(&mut done)? - 1;
    assert_eq!(notes_of(&mut done, moved)?, "stays on the third");
    let first = texts(&mut done, moved)?;
    assert!(first.iter().any(|t| t == "Third"), "{first:?}");
    Ok(())
}

#[test]
fn an_op_on_a_slide_another_author_deleted_is_dropped_on_every_replica() -> Check {
    let mut a = replica("a")?;
    let mut b = replica("b")?;
    a.run("slide.go", json!({"index": 1}))?;
    b.run("slide.go", json!({"index": 1}))?;
    let remove = authored(&a, 1, 0, "a", "slide.delete", json!({}));
    let note = authored(&b, 2, 0, "b", "slide.notes", json!({"text": "lost"}));
    let mut done = converge(&[remove, note])?;
    for index in 0..slide_count(&mut done)? {
        assert_ne!(notes_of(&mut done, index)?, "lost");
    }
    Ok(())
}

#[test]
fn the_local_edit_acknowledged_through_the_log_matches_a_remote_replica() -> Check {
    let mut local = replica("a")?;
    local.run("slide.go", json!({"index": 2}))?;
    let op = authored(&local, 1, 0, "a", "slide.notes", json!({"text": "typed"}));
    local.run(&op.command, op.params.clone())?;
    let mut remote = replica("b")?;
    remote.apply_committed(&op)?;
    assert_eq!(notes_of(&mut local, 2)?, notes_of(&mut remote, 2)?);
    Ok(())
}

#[test]
fn the_table_of_collaboration_classes_in_the_docs_matches_the_registry() -> Check {
    let e = editor()?;
    let commands = e.commands();
    for c in &commands {
        match c.collab.as_str() {
            "local" => assert!(c.local_only && !c.replayable, "{}", c.id),
            "anchored" | "exclusive" => assert!(c.replayable && !c.local_only, "{}", c.id),
            other => return Err(EditorError::Command(format!("{} has class {other}", c.id))),
        }
    }
    let class = |id: &str| {
        commands
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.collab.as_str())
    };
    for (id, expected) in [
        ("slide.new", "anchored"),
        ("slide.notes", "anchored"),
        ("slide.delete", "exclusive"),
        ("slide.move", "exclusive"),
        ("slide.go", "local"),
        ("edit.undo", "local"),
    ] {
        assert_eq!(class(id), Some(expected), "{id}");
    }
    let mut rows: Vec<String> = commands
        .iter()
        .map(|c| {
            format!(
                "{}\t{}\t{}",
                c.id,
                c.collab,
                if c.replayable { "edits" } else { "no edit" }
            )
        })
        .collect();
    rows.sort();
    let table = rows.join("\n") + "\n";
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../docs/editor-collab-classes-presentation.tsv"
    );
    if std::env::var("UPDATE_COLLAB_TABLE").is_ok() {
        std::fs::write(path, &table).map_err(|e| EditorError::Open(e.to_string()))?;
    }
    let recorded = std::fs::read_to_string(path).map_err(|e| EditorError::Open(e.to_string()))?;
    assert_eq!(
        recorded, table,
        "a command was added or reclassified: review it, then regenerate with UPDATE_COLLAB_TABLE=1"
    );
    Ok(())
}

#[test]
fn a_pending_edit_is_rewound_for_a_concurrent_commit_and_ends_identical_to_the_committed_replica()
-> Check {
    let mut mine = replica("a")?;
    let mut theirs = replica("b")?;
    mine.run("slide.go", json!({"index": 1}))?;
    theirs.run("slide.go", json!({"index": 1}))?;
    let remote = authored(&theirs, 1, 0, "b", "slide.notes", json!({"text": "from b"}));
    let local = authored(&mine, 0, 0, "a", "slide.new", json!({}));
    let start = slide_count(&mut mine)?;
    mine.apply_pending(&PendingOp {
        base_seq: 0,
        author: "a".into(),
        name: String::new(),
        command: "slide.new".into(),
        params: local.params.clone(),
    })?;
    assert_eq!(slide_count(&mut mine)?, start + 1);
    mine.rewind_pending()?;
    assert_eq!(slide_count(&mut mine)?, start);
    mine.apply_committed(&remote)?;
    mine.apply_committed(&CommittedOp {
        seq: 2,
        base_seq: 0,
        author: "a".into(),
        name: String::new(),
        command: "slide.new".into(),
        params: local.params,
    })?;
    let mut replica = replica("c")?;
    replica.apply_committed(&remote)?;
    replica.apply_committed(&CommittedOp {
        seq: 2,
        base_seq: 0,
        author: "a".into(),
        name: String::new(),
        command: "slide.new".into(),
        params: json!({}),
    })?;
    assert_eq!(mine.save("pptx")?, replica.save("pptx")?);
    assert_eq!(notes_of(&mut mine, 1)?, "from b");
    Ok(())
}
