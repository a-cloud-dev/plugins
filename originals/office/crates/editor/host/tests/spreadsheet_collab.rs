mod common;

use acloud_editor::{CommittedOp, Editor, EditorError, SpreadsheetEditor};
use common::{editor, text_at};
use serde_json::{Value, json};

type Check = Result<(), EditorError>;

fn replica(author: &str) -> Result<SpreadsheetEditor, EditorError> {
    let mut editor = editor()?;
    editor.set_author(author);
    Ok(editor)
}

fn authored(
    editor: &SpreadsheetEditor,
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

fn converge(log: &[CommittedOp]) -> Result<(SpreadsheetEditor, Vec<u8>), EditorError> {
    let mut results = Vec::new();
    for name in ["replica-one", "replica-two"] {
        let mut editor = replica(name)?;
        for op in log {
            editor.apply_committed(op)?;
        }
        let bytes = editor.save("xlsx")?;
        results.push((editor, bytes));
    }
    let (first, second) = (results.remove(0), results.remove(0));
    assert_eq!(first.1, second.1, "replicas hold the same bytes");
    Ok(first)
}

#[test]
fn two_replicas_replaying_the_same_ops_save_identical_bytes() -> Check {
    let a = replica("a")?;
    let b = replica("b")?;
    let log = vec![
        authored(
            &a,
            1,
            0,
            "a",
            "cell.set",
            json!({"cell": "A5", "input": "from a"}),
        ),
        authored(
            &b,
            2,
            0,
            "b",
            "cell.set",
            json!({"cell": "B2", "input": "12"}),
        ),
        authored(&a, 3, 1, "a", "home.bold", json!({"range": "A5"})),
        authored(
            &b,
            4,
            2,
            "b",
            "home.numberFormat",
            json!({"range": "C2:C3", "format": "Currency"}),
        ),
    ];
    let (mut done, _) = converge(&log)?;
    assert_eq!(text_at(&mut done, 4, 0)?, "from a");
    assert_eq!(text_at(&mut done, 1, 3)?, "18");
    Ok(())
}

#[test]
fn an_edit_follows_its_row_when_another_author_inserts_a_row_above() -> Check {
    let a = replica("a")?;
    let mut b = replica("b")?;
    b.run("selection.set", json!({"range": "A2"}))?;
    let insert = authored(&a, 1, 0, "a", "home.insertRows", json!({"rows": "2:2"}));
    let edit = authored(
        &b,
        2,
        0,
        "b",
        "cell.set",
        json!({"cell": "B3", "input": "99"}),
    );
    let (mut done, _) = converge(&[insert, edit])?;
    assert_eq!(text_at(&mut done, 2, 0)?, "Pen");
    assert_eq!(text_at(&mut done, 2, 1)?, "4");
    assert_eq!(text_at(&mut done, 3, 1)?, "99");
    Ok(())
}

#[test]
fn a_selection_anchored_format_follows_a_column_insert_before_it() -> Check {
    let a = replica("a")?;
    let mut b = replica("b")?;
    b.run("selection.set", json!({"range": "C1:C3"}))?;
    let insert = authored(&a, 1, 0, "a", "home.insertColumns", json!({"cols": "A:A"}));
    let bold = authored(&b, 2, 0, "b", "home.bold", json!({"on": true}));
    let (mut done, _) = converge(&[insert, bold])?;
    let view = done.view(&json!({}))?;
    let bolds: Vec<(u64, u64)> = view["cells"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["b"] == true && c["r"].as_u64().unwrap_or(9) >= 1)
        .map(|c| (c["r"].as_u64().unwrap_or(0), c["c"].as_u64().unwrap_or(0)))
        .collect();
    assert_eq!(bolds, vec![(1, 3), (2, 3)]);
    Ok(())
}

#[test]
fn deleting_the_row_another_author_edits_makes_the_edit_land_where_the_row_was() -> Check {
    let a = replica("a")?;
    let mut b = replica("b")?;
    b.run("selection.set", json!({"range": "A3"}))?;
    let delete = authored(&a, 1, 0, "a", "home.deleteRows", json!({"rows": "2:2"}));
    let edit = authored(
        &b,
        2,
        0,
        "b",
        "cell.set",
        json!({"cell": "A3", "input": "Ink2"}),
    );
    let (mut done, _) = converge(&[delete, edit])?;
    assert_eq!(text_at(&mut done, 1, 0)?, "Ink2");
    Ok(())
}

#[test]
fn a_rename_by_another_author_redirects_later_ops_on_the_old_name() -> Check {
    let a = replica("a")?;
    let b = replica("b")?;
    let rename = authored(&a, 1, 0, "a", "sheet.rename", json!({"name": "Sales"}));
    let edit = authored(
        &b,
        2,
        0,
        "b",
        "cell.set",
        json!({"cell": "A9", "input": "late"}),
    );
    let (mut done, _) = converge(&[rename, edit])?;
    let view = done.view(&json!({}))?;
    assert_eq!(view["sheets"][0]["name"], "Sales");
    assert_eq!(text_at(&mut done, 8, 0)?, "late");
    Ok(())
}

#[test]
fn an_op_on_a_sheet_another_author_deleted_is_dropped_on_every_replica() -> Check {
    let mut a = replica("a")?;
    a.run("home.insertSheet", json!({"name": "Scratch"}))?;
    let mut b = replica("b")?;
    b.run("home.insertSheet", json!({"name": "Scratch"}))?;
    let drop = authored(
        &a,
        2,
        1,
        "a",
        "home.deleteSheet",
        json!({"sheet": "Scratch"}),
    );
    let edit = authored(
        &b,
        3,
        1,
        "b",
        "cell.set",
        json!({"cell": "A1", "input": "gone", "sheet": "Scratch"}),
    );
    let mut results = Vec::new();
    for name in ["x", "y"] {
        let mut e = replica(name)?;
        e.run("home.insertSheet", json!({"name": "Scratch"}))?;
        for op in [&drop, &edit] {
            e.apply_committed(op)?;
        }
        results.push(e.save("xlsx")?);
    }
    assert_eq!(results[0], results[1]);
    Ok(())
}

#[test]
fn the_local_edit_acknowledged_through_the_log_matches_a_remote_replica() -> Check {
    let mut local = replica("a")?;
    local.run("selection.set", json!({"range": "A5"}))?;
    let op = authored(
        &local,
        1,
        0,
        "a",
        "cell.set",
        json!({"cell": "A5", "input": "typed"}),
    );
    local.run(&op.command, op.params.clone())?;
    let mut remote = replica("b")?;
    remote.apply_committed(&op)?;
    assert_eq!(text_at(&mut local, 4, 0)?, text_at(&mut remote, 4, 0)?);
    Ok(())
}

#[test]
fn a_pending_edit_is_applied_rewound_and_replayed_after_a_remote_edit() -> Check {
    let mut me = replica("me")?;
    let other = replica("other")?;
    me.run("selection.set", json!({"range": "A6"}))?;
    let mine = acloud_editor::PendingOp {
        base_seq: 0,
        author: "me".into(),
        name: String::new(),
        command: "cell.set".into(),
        params: me.anchored_params(json!({"input": "pending"})),
    };
    me.apply_pending(&mine)?;
    assert_eq!(text_at(&mut me, 5, 0)?, "pending");
    me.rewind_pending()?;
    assert_eq!(text_at(&mut me, 5, 0)?, "");
    let theirs = authored(
        &other,
        1,
        0,
        "other",
        "cell.set",
        json!({"cell": "A9", "input": "remote"}),
    );
    me.apply_committed(&theirs)?;
    me.apply_pending(&mine)?;
    assert_eq!(text_at(&mut me, 8, 0)?, "remote");
    assert_eq!(text_at(&mut me, 5, 0)?, "pending");
    Ok(())
}
