mod docx_common;
use acloud_editor::{DocumentEditor, Editor};
use docx_common::*;
use serde_json::json;

#[test]
fn a_comment_a_reply_and_its_resolution_are_saved_in_the_comments_parts_and_read_back() -> Check {
    let bytes = corpus("doc-default.docx")?;
    let mut e = DocumentEditor::open("a.docx", &bytes)?;
    assert!(!parts(&bytes)?.contains_key("word/comments.xml"));
    caret(&mut e, &[0], 0)?;
    e.run("text.insert", json!({"text": "Check this paragraph"}))?;
    let pos = |off: usize| json!({"story": "body", "path": [0], "off": off});
    e.run("select.range", json!({"anchor": pos(0), "focus": pos(5)}))?;
    e.run("review.newComment", json!({"text": "Please check this"}))?;
    let listed = e.run("review.comments", json!({}))?;
    let id = listed.result[0]["id"].as_u64().unwrap_or(0);
    e.run("review.reply", json!({"id": id, "text": "Done"}))?;
    e.run("review.resolveComment", json!({"id": id, "value": true}))?;
    let saved = saved(&mut e, &bytes)?;
    let comments = &saved["word/comments.xml"];
    assert!(comments.contains("Please check this") && comments.contains("Done"));
    assert_eq!(comments.matches("<w:comment ").count(), 2);
    let extended = &saved["word/commentsExtended.xml"];
    assert!(extended.contains("w15:paraIdParent"), "{extended}");
    assert!(extended.contains(r#"w15:done="1""#), "{extended}");
    let body = inner(&saved["word/document.xml"]);
    assert!(body.contains("<w:commentRangeStart"));
    assert!(body.contains("<w:commentReference"));

    let packed = acloud_editor::merge_package(&bytes, &e.save("docx")?)?;
    let mut again = DocumentEditor::open("again.docx", &packed)?;
    let after = again.run("review.comments", json!({}))?;
    assert_eq!(after.result.as_array().map(Vec::len), Some(2));
    let root = after.result[0]["id"].as_u64().unwrap_or(0);
    again.run("review.deleteComment", json!({"id": root}))?;
    let gone = self::saved(&mut again, &packed)?;
    let left = gone
        .get("word/comments.xml")
        .map_or(0, |c| c.matches("<w:comment ").count());
    assert_eq!(left, 0, "deleting the root takes its reply with it");
    Ok(())
}

#[test]
fn existing_comments_stay_byte_for_byte_and_can_be_replied_to() -> Check {
    let bytes = corpus("comments-rich-para.docx")?;
    let before = parts(&bytes)?;
    let mut e = DocumentEditor::open("a.docx", &bytes)?;
    let existing = e.run("review.comments", json!({}))?.result;
    let first = existing[0]["id"].as_u64().unwrap_or(0);
    let count = existing.as_array().map_or(0, Vec::len);
    assert!(count > 0);
    let untouched = saved(&mut e, &bytes)?;
    let (author, text) = ("Steve Canny", "Text with hyperlink");
    assert!(before["word/comments.xml"].contains(author));
    assert!(untouched["word/comments.xml"].contains(author));
    assert!(untouched["word/comments.xml"].contains(text));
    assert_eq!(
        before["word/comments.xml"].matches("<w:comment ").count(),
        untouched["word/comments.xml"]
            .matches("<w:comment ")
            .count()
    );
    e.run("review.reply", json!({"id": first, "text": "Reply"}))?;
    let replied = self::saved(&mut e, &bytes)?;
    assert_eq!(
        replied["word/comments.xml"].matches("<w:comment ").count(),
        count + 1
    );
    assert!(replied["word/comments.xml"].contains("Reply"));
    assert!(replied["word/commentsExtended.xml"].contains("w15:paraIdParent"));
    Ok(())
}

#[test]
fn comment_anchors_of_a_file_are_listed_with_their_ids() -> Check {
    let bytes = corpus("comments-rich-para.docx")?;
    let mut e = DocumentEditor::open("a.docx", &bytes)?;
    let listed = e.run("review.comments", json!({}))?;
    let first = &listed.result[0];
    assert!(first["id"].is_u64(), "{first}");
    assert!(
        first["text"].as_str().is_some_and(|t| !t.is_empty()),
        "{first}"
    );
    Ok(())
}

fn committed(seq: i64, name: &str, text: &str) -> acloud_editor::CommittedOp {
    acloud_editor::CommittedOp {
        seq,
        base_seq: seq - 1,
        author: format!("connection-{name}"),
        name: name.to_owned(),
        command: "review.newComment".into(),
        params: json!({"text": text}),
    }
}

#[test]
fn comments_carry_the_display_name_of_the_user_who_made_them() -> Check {
    let bytes = corpus("doc-default.docx")?;
    let mut e = DocumentEditor::open("a.docx", &bytes)?;
    caret(&mut e, &[0], 0)?;
    e.run("text.insert", json!({"text": "Two people comment here"}))?;
    let pos = |off: usize| json!({"story": "body", "path": [0], "off": off});
    e.run("select.range", json!({"anchor": pos(0), "focus": pos(3)}))?;
    e.apply_committed(&committed(1, "Ada Admin", "From Ada"))?;
    e.run("select.range", json!({"anchor": pos(4), "focus": pos(7)}))?;
    e.apply_committed(&committed(2, "Bob Builder", "From Bob"))?;
    let saved = saved(&mut e, &bytes)?;
    let comments = &saved["word/comments.xml"];
    let by = |name: &str, text: &str| {
        comments
            .split("<w:comment ")
            .any(|c| c.contains(&format!(r#"w:author="{name}""#)) && c.contains(text))
    };
    assert!(by("Ada Admin", "From Ada"), "{comments}");
    assert!(by("Bob Builder", "From Bob"), "{comments}");
    Ok(())
}
