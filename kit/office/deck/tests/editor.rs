use office_deck::{Editor, KEY, POINT, SIGN, TOGETHER, TOOL, TYPE};
use serde_json::{Value, json};

type Done = Result<(), String>;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn opened() -> Result<Editor, String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    editor.speak("de");
    Ok(editor)
}

fn run(editor: &mut Editor, id: &str, params: Value) -> Result<Value, String> {
    Ok(editor.run(id, &params)?["value"].take())
}

fn mouse(kind: &str, x: f64, y: f64) -> Value {
    json!({ "kind": kind, "x": x, "y": y, "mods": { "shift": false, "alt": false, "cmd": false }, "tol": 4.0 })
}

#[test]
fn a_drawn_shape_is_selected_saved_and_read_again() -> Done {
    let mut editor = opened()?;
    run(
        &mut editor,
        TOOL,
        json!({ "tool": { "kind": "shape", "preset": "ellipse" } }),
    )?;
    let drag = [
        mouse("down", 700.0, 100.0),
        mouse("drag", 800.0, 180.0),
        mouse("up", 800.0, 180.0),
    ];
    run(&mut editor, POINT, json!({ "events": drag }))?;
    let view = editor.view();
    assert_eq!(view["shapes"].as_array().map(Vec::len), Some(1));
    let mut again = Editor::open("pitch.pptx", &editor.save("pitch.pptx")?, None)?;
    let slide = run(&mut again, "slide.inspect", json!({ "index": 0 }))?;
    let found = slide["shapes"]
        .as_array()
        .is_some_and(|shapes| shapes.iter().any(|shape| shape["preset"] == "ellipse"));
    assert!(found);
    Ok(())
}

#[test]
fn typed_text_lands_in_the_title_and_is_undone() -> Done {
    let mut editor = opened()?;
    let events = [
        mouse("down", 200.0, 200.0),
        mouse("up", 200.0, 200.0),
        mouse("down", 200.0, 200.0),
        mouse("up", 200.0, 200.0),
    ];
    run(&mut editor, POINT, json!({ "events": events }))?;
    run(&mut editor, "text.selectAll", json!({}))?;
    run(&mut editor, TYPE, json!({ "text": "Neuer Titel" }))?;
    assert_eq!(editor.outline()["titles"][0], "Neuer Titel");
    run(&mut editor, "edit.undo", json!({}))?;
    assert_eq!(editor.outline()["titles"][0], "Ideen für morgen");
    Ok(())
}

#[test]
fn several_commands_are_one_step_back() -> Done {
    let mut editor = opened()?;
    let table = run(&mut editor, "insert.table", json!({ "rows": 2, "cols": 3 }))?;
    let steps = json!([
        ["shape.rename", { "id": table["id"], "name": "Zahlen" }],
        ["shape.setBounds", { "x": 10, "y": 20, "w": 300, "h": 90 }],
    ]);
    run(&mut editor, TOGETHER, json!({ "steps": steps }))?;
    assert_eq!(editor.view()["shapes"][0]["name"], "Zahlen");
    run(&mut editor, "edit.undo", json!({}))?;
    let slide = run(&mut editor, "slide.inspect", json!({}))?;
    let names = slide["shapes"].to_string();
    assert!(!names.contains("Zahlen") && names.contains("Table"));
    Ok(())
}

#[test]
fn a_refused_step_leaves_nothing_behind() -> Done {
    let mut editor = opened()?;
    let steps = json!([["slide.new", {}], ["design.theme", { "name": "No such theme" }]]);
    assert!(run(&mut editor, TOGETHER, json!({ "steps": steps })).is_err());
    assert_eq!(editor.view()["slides"].as_array().map(Vec::len), Some(6));
    assert_eq!(editor.view()["undo"], Value::Null);
    Ok(())
}

#[test]
fn trying_and_asking_change_nothing() -> Done {
    let mut editor = opened()?;
    let before = editor.view()["revision"].clone();
    let picture = editor.tried("design.theme", &json!({ "name": "Ember" }), [0.0; 4], 80);
    assert_eq!(picture.map(|pixels| pixels.len()), Some(80 * 45 * 4));
    editor.ask("slide.new", &json!({}))?;
    assert_eq!(editor.view()["revision"], before);
    assert_eq!(editor.view()["slides"].as_array().map(Vec::len), Some(6));
    Ok(())
}

#[test]
fn copying_keeps_what_was_copied_before() -> Done {
    let mut editor = opened()?;
    run(&mut editor, "edit.copy", json!({ "scope": "slides" }))?;
    run(&mut editor, "edit.selectAll", json!({}))?;
    assert!(editor.prepared(false)["text"].is_string());
    run(&mut editor, "edit.paste", json!({ "scope": "slides" }))?;
    assert_eq!(editor.view()["slides"].as_array().map(Vec::len), Some(7));
    Ok(())
}

#[test]
fn the_show_runs_through_every_slide_to_its_end() -> Done {
    let mut editor = opened()?;
    let mut told = editor.present(None, false);
    assert_eq!(told["slide"], 0);
    let mut now = 0.0;
    for _ in 0..80 {
        if told["ended"] == true {
            break;
        }
        now += 5000.0;
        told = editor.advance("next", 0.0, now);
    }
    assert_eq!(told["ended"], true);
    Ok(())
}

#[test]
fn comments_carry_the_name_of_who_wrote_them() -> Done {
    let mut editor = opened()?;
    run(&mut editor, SIGN, json!({ "name": "Mara Lindt" }))?;
    run(
        &mut editor,
        "comment.add",
        json!({ "text": "Bitte kürzen" }),
    )?;
    run(
        &mut editor,
        "comment.reply",
        json!({ "index": 0, "text": "Mache ich" }),
    )?;
    let mut again = Editor::open("pitch.pptx", &editor.save("pitch.pptx")?, None)?;
    let list = run(&mut again, "comment.list", json!({}))?;
    assert_eq!(list[0]["author"], "Mara Lindt");
    assert_eq!(list[0]["replies"][0]["text"], "Mache ich");
    Ok(())
}

#[test]
fn files_and_programs_stay_out_of_reach() -> Done {
    let mut editor = opened()?;
    for id in ["file.open", "file.save", "file.export"] {
        assert!(editor.run(id, &json!({ "path": "/etc/hosts" })).is_err());
    }
    assert!(Editor::open("broken.pptx", b"no presentation", None).is_err());
    Ok(())
}

#[test]
fn one_click_reaches_a_table_cell_and_dragging_picks_cells() -> Done {
    let mut editor = opened()?;
    run(
        &mut editor,
        "insert.table",
        json!({ "rows": 3, "cols": 3, "rect": [100, 100, 600, 240] }),
    )?;
    run(&mut editor, TYPE, json!({ "text": "Eins" }))?;
    run(&mut editor, "edit.select", json!({ "ids": [] }))?;
    let click = [mouse("down", 400.0, 220.0), mouse("up", 400.0, 220.0)];
    run(&mut editor, POINT, json!({ "events": click }))?;
    run(&mut editor, TYPE, json!({ "text": "Mitte" }))?;
    let plain = json!({ "shift": false, "alt": false, "cmd": false });
    run(
        &mut editor,
        KEY,
        json!({ "key": "ArrowDown", "mods": plain }),
    )?;
    run(&mut editor, TYPE, json!({ "text": "Darunter" }))?;
    let slide = run(&mut editor, "slide.inspect", json!({ "index": 0 }))?;
    let table = slide["shapes"]
        .as_array()
        .and_then(|shapes| shapes.iter().find(|shape| shape["kind"] == "table"))
        .ok_or("no table")?;
    assert_eq!(table["table"]["cells"][0][0], "Eins");
    assert_eq!(table["table"]["cells"][1][1], "Mitte");
    assert_eq!(table["table"]["cells"][2][1], "Darunter");
    run(&mut editor, "edit.select", json!({ "ids": [] }))?;
    let drag = [
        mouse("down", 200.0, 220.0),
        mouse("drag", 600.0, 220.0),
        mouse("up", 600.0, 220.0),
    ];
    run(&mut editor, POINT, json!({ "events": drag }))?;
    let told = run(&mut editor, "document.inspect", json!({}))?;
    let cells = &told["selection"]["cells"];
    assert_eq!((&cells[1], &cells[2]), (&json!([1, 0]), &json!([1, 2])));
    Ok(())
}

#[test]
fn choosing_a_shape_is_no_change_of_the_file() -> Done {
    let mut editor = opened()?;
    let before = editor.view()["edits"].clone();
    let click = [mouse("down", 200.0, 200.0), mouse("up", 200.0, 200.0)];
    run(&mut editor, POINT, json!({ "events": click }))?;
    assert_eq!(editor.view()["edits"], before);
    run(&mut editor, TYPE, json!({ "text": "Neu" }))?;
    assert_ne!(editor.view()["edits"], before);
    Ok(())
}

#[test]
fn a_rehearsal_waits_for_the_speaker_and_its_times_drive_the_next_show() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    let timing = json!(["transition.timing", { "index": 0, "after": 2000 }]);
    let steps = json!({ "steps": [timing, ["show.setup", { "useTimings": true }]] });
    editor.run(TOGETHER, &steps)?;
    editor.present(None, true);
    editor.advance("start", 0.0, 0.0);
    let told = editor.advance("tick", 0.0, 60.0);
    assert_eq!((&told["slide"], &told["timed"]), (&json!(0), &json!(false)));
    editor.present(None, false);
    editor.advance("start", 0.0, 100.0);
    let told = editor.advance("tick", 0.0, 101.0);
    assert_eq!((&told["slide"], &told["timed"]), (&json!(0), &json!(true)));
    assert_eq!(editor.advance("tick", 0.0, 110.0)["slide"], 1);
    editor.run("edit.undo", &json!({}))?;
    editor.present(None, false);
    editor.advance("start", 0.0, 200.0);
    assert_eq!(editor.advance("tick", 0.0, 300.0)["slide"], 0);
    Ok(())
}

#[test]
fn a_running_show_stays_on_its_slide_while_others_change_the_file() -> Done {
    let mut editor = opened()?;
    editor.present(Some(2), false);
    let told = editor.advance("start", 0.0, 0.0);
    let id = told["id"].clone();
    assert_eq!(told["slide"], 2);
    run(&mut editor, "slide.go", json!({ "index": 0 }))?;
    run(&mut editor, "slide.new", json!({}))?;
    let told = editor.advance("tick", 0.0, 60.0);
    assert_eq!((&told["slide"], &told["id"]), (&json!(3), &id));
    let before = editor.frame(60.0, [320, 180]);
    let text = json!({ "text": "Live", "x": 300, "y": 300 });
    run(&mut editor, "slide.go", json!({ "index": 3 }))?;
    run(&mut editor, "insert.textBox", text)?;
    assert_ne!(editor.frame(60.0, [320, 180]), before);
    run(&mut editor, "slide.delete", json!({ "ids": [id] }))?;
    let told = editor.advance("tick", 0.0, 61.0);
    assert_eq!((&told["slide"], &told["ended"]), (&json!(3), &json!(false)));
    assert_ne!(told["id"], id);
    Ok(())
}
