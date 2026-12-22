use acloud_editor::{CommittedOp, DocumentEditor, Editor, EditorError, PendingOp};
use serde_json::{Value, json};

type Check = Result<(), EditorError>;

const FILE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../office/tests/corpus/docx/blk-paras-and-tables.docx"
);

fn bytes() -> Result<Vec<u8>, EditorError> {
    std::fs::read(FILE).map_err(|e| EditorError::Open(e.to_string()))
}

fn replica(author: &str) -> Result<DocumentEditor, EditorError> {
    let mut editor = DocumentEditor::open("blk-paras-and-tables.docx", &bytes()?)?;
    editor.set_author(author);
    Ok(editor)
}

fn pos(path: &[u32], off: usize) -> Value {
    json!({"story": "body", "path": path, "off": off})
}

fn select(editor: &mut DocumentEditor, from: Value, to: Value) -> Check {
    editor.run("caret.set", json!({"pos": from}))?;
    editor.run("caret.set", json!({"pos": to, "extend": true}))?;
    Ok(())
}

fn authored(
    editor: &mut DocumentEditor,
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
        params: editor.anchored_params(params),
    }
}

fn converge(log: &[CommittedOp]) -> Result<(Vec<String>, Vec<u8>), EditorError> {
    let mut results = Vec::new();
    for name in ["replica-one", "replica-two"] {
        let mut editor = replica(name)?;
        for op in log {
            editor.apply_committed(op)?;
        }
        results.push((editor.outline(), editor.save("docx")?));
    }
    assert_eq!(results[0].0, results[1].0);
    assert_eq!(results[0].1, results[1].1, "replicas hold the same bytes");
    Ok(results.remove(0))
}

fn paragraph_one() -> Result<String, EditorError> {
    replica("x")?
        .outline()
        .get(1)
        .cloned()
        .ok_or(EditorError::Query("no paragraph".into()))
}

#[test]
fn two_inserts_at_the_same_offset_keep_commit_order() -> Check {
    let original = paragraph_one()?;
    let (mut a, mut b) = (replica("a")?, replica("b")?);
    a.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    b.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    let x = authored(&mut a, 1, 0, "a", "text.insert", json!({"text": "X"}));
    let y = authored(&mut b, 2, 0, "b", "text.insert", json!({"text": "Y"}));
    let (outline, _) = converge(&[x.clone(), y.clone()])?;
    assert_eq!(
        outline[1],
        format!("{}XY{}", &original[..5], &original[5..])
    );
    let y_first = CommittedOp { seq: 1, ..y };
    let x_second = CommittedOp { seq: 2, ..x };
    let (swapped, _) = converge(&[y_first, x_second])?;
    assert_eq!(
        swapped[1],
        format!("{}YX{}", &original[..5], &original[5..])
    );
    Ok(())
}

#[test]
fn a_range_delete_and_typing_inside_it_converge_in_both_orders() -> Check {
    let original = paragraph_one()?;
    let (mut a, mut b) = (replica("a")?, replica("b")?);
    select(&mut a, pos(&[1], 3), pos(&[1], 10))?;
    b.run("caret.set", json!({"pos": pos(&[1], 6)}))?;
    let delete = authored(&mut a, 1, 0, "a", "text.backspace", json!({}));
    let typed = authored(&mut b, 2, 0, "b", "text.insert", json!({"text": "Q"}));
    let (delete_first, _) = converge(&[delete.clone(), typed.clone()])?;
    assert_eq!(
        delete_first[1],
        format!("{}Q{}", &original[..3], &original[10..])
    );
    let (typed_first, _) = converge(&[
        CommittedOp { seq: 1, ..typed },
        CommittedOp { seq: 2, ..delete },
    ])?;
    assert_eq!(
        typed_first[1],
        format!("{}{}", &original[..3], &original[10..])
    );
    Ok(())
}

#[test]
fn a_row_insert_and_an_edit_in_a_cell_below_converge_and_the_edit_follows_its_row() -> Check {
    let (mut a, mut b) = (replica("a")?, replica("b")?);
    a.run("caret.set", json!({"pos": pos(&[0, 0, 0, 0], 0)}))?;
    b.run("caret.set", json!({"pos": pos(&[0, 1, 0, 0], 0)}))?;
    let row = authored(&mut a, 1, 0, "a", "table.insertRowBelow", json!({}));
    let typed = authored(&mut b, 2, 0, "b", "text.insert", json!({"text": "ZZ"}));
    for order in [
        [row.clone(), typed.clone()],
        [
            CommittedOp { seq: 1, ..typed },
            CommittedOp { seq: 2, ..row },
        ],
    ] {
        let mut checked = replica("check")?;
        for op in &order {
            checked.apply_committed(op)?;
        }
        assert_eq!(checked.outline()[0], "<table 3 rows>");
        let moved = checked.text_at(&[0, 2, 0, 0]).unwrap_or_default();
        assert!(
            moved.starts_with("ZZ"),
            "the edit follows its row: {moved:?}"
        );
        converge(&order)?;
    }
    Ok(())
}

#[test]
fn a_new_paragraph_before_an_edit_shifts_the_edit_with_its_paragraph() -> Check {
    let (mut a, mut b) = (replica("a")?, replica("b")?);
    a.run("caret.set", json!({"pos": pos(&[1], 4)}))?;
    b.run("caret.set", json!({"pos": pos(&[3], 2)}))?;
    let enter = authored(&mut a, 1, 0, "a", "text.newParagraph", json!({}));
    let typed = authored(&mut b, 2, 0, "b", "text.insert", json!({"text": "!!"}));
    let before = replica("x")?.outline();
    let (outline, _) = converge(&[enter, typed])?;
    assert_eq!(outline.len(), before.len() + 1);
    assert_eq!(
        outline[4],
        format!("{}!!{}", &before[3][..2], &before[3][2..])
    );
    Ok(())
}

fn open_corpus(file: &str, author: &str) -> Result<DocumentEditor, EditorError> {
    let root = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../office/tests/corpus/docx/"
    );
    let bytes =
        std::fs::read(format!("{root}{file}")).map_err(|e| EditorError::Open(e.to_string()))?;
    let mut editor = DocumentEditor::open(file, &bytes)?;
    editor.set_author(author);
    Ok(editor)
}

#[test]
fn autocorrect_never_changes_a_replay_but_does_change_local_typing() -> Check {
    let mut local = replica("local")?;
    local.run("caret.set", json!({"pos": pos(&[1], 0)}))?;
    local.set_autocorrect(true);
    for text in ["Q", "P", "a", " "] {
        local.run("text.insert", json!({"text": text}))?;
    }
    assert!(
        local.outline()[1].starts_with("Qpa "),
        "local typing is autocorrected: {:?}",
        local.outline()[1]
    );

    let mut author = replica("author")?;
    author.set_autocorrect(false);
    author.run("caret.set", json!({"pos": pos(&[1], 0)}))?;
    let mut log = Vec::new();
    for (seq, text) in ["Q", "P", "a", " "].into_iter().enumerate() {
        let op = authored(
            &mut author,
            seq as i64 + 1,
            0,
            "author",
            "text.insert",
            json!({"text": text}),
        );
        author.run("text.insert", json!({"text": text}))?;
        log.push(op);
    }
    let mut on = replica("one")?;
    on.set_autocorrect(true);
    let mut off = replica("two")?;
    off.set_autocorrect(false);
    for op in &log {
        on.apply_committed(op)?;
        off.apply_committed(op)?;
    }
    assert!(
        on.outline()[1].starts_with("QPa "),
        "a replay is never autocorrected: {:?}",
        on.outline()[1]
    );
    assert_eq!(on.outline(), off.outline());
    assert_eq!(on.save("docx")?, off.save("docx")?);
    Ok(())
}

#[test]
fn tracked_changes_replay_to_identical_bytes_and_select_all_delete_is_measured() -> Check {
    let (mut a, mut b) = (
        open_corpus("lo-report.docx", "a")?,
        open_corpus("lo-report.docx", "b")?,
    );
    select(&mut a, pos(&[1], 3), pos(&[1], 10))?;
    b.run("caret.set", json!({"pos": pos(&[1], 20)}))?;
    let delete = authored(&mut a, 1, 0, "a", "text.backspace", json!({}));
    let typed = authored(&mut b, 2, 0, "b", "text.insert", json!({"text": "Q"}));
    let mut texts = Vec::new();
    for _ in 0..2 {
        let mut replay = open_corpus("lo-report.docx", "r")?;
        for op in [&delete, &typed] {
            replay.apply_committed(op)?;
        }
        texts.push((replay.outline(), replay.save("docx")?));
    }
    assert_eq!(
        texts[0], texts[1],
        "tracked edits replay to identical bytes"
    );
    assert_eq!(
        texts[0].0[1].len(),
        open_corpus("lo-report.docx", "x")?.outline()[1].len() + 1,
        "the deletion is only marked, the typed text is added"
    );

    let mut all = open_corpus("lo-report.docx", "all")?;
    let before = all.outline();
    all.run("select.all", json!({}))?;
    let outcome = all.run("text.backspace", json!({}))?;
    eprintln!(
        "select-all delete under tracking: changed={} outline_equal={}",
        outcome.changed,
        all.outline() == before
    );
    Ok(())
}

fn pending_of(op: &CommittedOp) -> PendingOp {
    PendingOp {
        base_seq: op.base_seq,
        author: op.author.clone(),
        name: op.name.clone(),
        command: op.command.clone(),
        params: op.params.clone(),
    }
}

fn typed(editor: &mut DocumentEditor, seq: i64, text: &str) -> Result<CommittedOp, EditorError> {
    let op = authored(editor, seq, 0, "a", "text.insert", json!({"text": text}));
    editor.apply_pending(&pending_of(&op))?;
    Ok(op)
}

#[test]
fn a_pending_edit_is_rewound_for_a_concurrent_commit_and_ends_identical_to_the_committed_replica()
-> Check {
    let mut a = replica("a")?;
    let mut b = replica("b")?;
    a.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    b.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    let x = typed(&mut a, 2, "X")?;
    let y = authored(&mut b, 1, 0, "b", "text.insert", json!({"text": "Y"}));
    assert!(a.outline()[1].contains('X'));

    a.rewind_pending()?;
    a.apply_committed(&y)?;
    a.apply_pending(&pending_of(&x))?;
    assert!(a.outline()[1].contains('X') && a.outline()[1].contains('Y'));

    a.rewind_pending()?;
    a.apply_committed(&x)?;
    let (outline, bytes) = converge(&[y, x])?;
    assert_eq!(a.outline(), outline);
    assert_eq!(a.save("docx")?, bytes);
    Ok(())
}

#[test]
fn three_pending_edits_survive_repeated_rewinds_and_match_the_committed_replica() -> Check {
    let mut a = replica("a")?;
    let mut b = replica("b")?;
    a.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    b.run("caret.set", json!({"pos": pos(&[3], 2)}))?;
    let pending = [
        typed(&mut a, 2, "1")?,
        typed(&mut a, 3, "2")?,
        typed(&mut a, 4, "3")?,
    ];
    let y = authored(&mut b, 1, 0, "b", "text.insert", json!({"text": "Y"}));
    let held = (a.outline(), a.save("docx")?);

    for _ in 0..2 {
        a.rewind_pending()?;
        for op in &pending {
            a.apply_pending(&pending_of(op))?;
        }
        assert_eq!(a.outline(), held.0);
    }

    a.rewind_pending()?;
    a.apply_committed(&y)?;
    for op in &pending {
        a.apply_pending(&pending_of(op))?;
    }
    a.rewind_pending()?;
    a.apply_committed(&pending[0])?;
    a.apply_committed(&pending[1])?;
    a.apply_committed(&pending[2])?;
    let (outline, bytes) = converge(&[
        y,
        pending[0].clone(),
        pending[1].clone(),
        pending[2].clone(),
    ])?;
    assert_eq!(a.outline(), outline);
    assert_eq!(a.save("docx")?, bytes);
    Ok(())
}

#[test]
fn rewinding_with_nothing_pending_changes_nothing() -> Check {
    let mut a = replica("a")?;
    a.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    let before = (a.outline(), a.revision());
    let outcome = a.rewind_pending()?;
    assert!(!outcome.changed);
    assert_eq!(outcome.dirty_from_page, None);
    assert_eq!((a.outline(), a.revision()), before);

    typed(&mut a, 1, "X")?;
    let rewound = a.rewind_pending()?;
    assert!(rewound.changed);
    assert_eq!(rewound.dirty_from_page, Some(0));
    assert_eq!(a.outline()[1], before.0[1]);
    assert!(!a.rewind_pending()?.changed);
    Ok(())
}

#[test]
fn two_tabs_of_one_user_typing_at_the_same_offset_converge_when_each_connection_is_an_author()
-> Check {
    let original = paragraph_one()?;
    let (mut a, mut b) = (replica("conn-a")?, replica("conn-b")?);
    a.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    b.run("caret.set", json!({"pos": pos(&[1], 5)}))?;
    let x = authored(&mut a, 1, 0, "conn-a", "text.insert", json!({"text": "X"}));
    let y = authored(&mut b, 2, 0, "conn-b", "text.insert", json!({"text": "Y"}));
    let (outline, _) = converge(&[x, y])?;
    assert_eq!(
        outline[1],
        format!("{}XY{}", &original[..5], &original[5..])
    );
    Ok(())
}
