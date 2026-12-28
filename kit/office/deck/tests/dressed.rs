use office_deck::Editor;
use serde_json::{Value, json};

type Done = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.pptx");
const FOUR: &[u8] = include_bytes!("../../word/tests/four.png");

struct Drawn {
    editor: Editor,
    id: u64,
}

impl Drawn {
    fn new(kind: &str) -> Result<Self, String> {
        let mut editor = Editor::open("a.pptx", BLANK, None)?;
        let params = json!({ "kind": kind, "items": ["Eins", "Zwei", "Drei"] });
        let made = editor.run("insert.smartArt", &params)?;
        let id = made["value"]["id"].as_u64().ok_or("no diagram")?;
        Ok(Self { editor, id })
    }

    fn again(self) -> Result<Self, String> {
        let mut editor = Editor::open("a.pptx", &self.editor.save("a.pptx")?, None)?;
        let all = editor.run("edit.selectAll", &json!({}))?;
        let ids = all["value"]["ids"].as_array().ok_or("nothing there")?;
        let id = ids.last().and_then(Value::as_u64).ok_or("no diagram")?;
        Ok(Self { editor, id })
    }

    fn change(&mut self, id: &str, params: &Value) -> Done {
        let mut params = params.clone();
        params["id"] = json!(self.id);
        self.editor.run(id, &params).map(|_| ())
    }

    fn shape(&mut self, words: &str) -> Result<Value, String> {
        let found = self
            .editor
            .run("text.find", &json!({ "text": words, "wholeWords": true }))?;
        let id = found["value"][0]["shape"].clone();
        self.editor.run("selection.select", &json!({ "id": id }))?;
        Ok(self.editor.status()["shape"].clone())
    }

    fn dress(&mut self, words: &str) -> Done {
        self.shape(words)?;
        self.editor
            .run("shape.fill", &json!({ "color": "#00ff00" }))?;
        self.editor.run("format.bold", &json!({}))?;
        self.editor
            .run("format.color", &json!({ "color": "#ff0000" }))?;
        Ok(())
    }

    fn look(&mut self, words: &str) -> Result<[bool; 3], String> {
        let data = self.shape(words)?["data"].clone();
        let rgb = &data["fill"]["color"]["base"]["rgb"];
        let fill = rgb["g"] == json!(255) && rgb["r"] == json!(0);
        let run = self.editor.run("format.state", &json!({}))?["value"].take();
        let picture = self.editor.small(0, 1920).unwrap_or_default();
        let red = picture.chunks(4).any(|dot| dot.starts_with(&[255, 0, 0]));
        Ok([fill, red, run["bold"] == json!(true)])
    }

    fn picture(&self) -> Vec<u8> {
        self.editor.small(0, 480).unwrap_or_default()
    }

    fn nodes(&mut self) -> Result<Value, String> {
        let told = self
            .editor
            .run("smartArt.nodes", &json!({ "id": self.id }))?;
        Ok(told["value"]["nodes"].clone())
    }
}

const KINDS: [&str; 45] = [
    "list",
    "blockList",
    "hBulletList",
    "verticalBoxList",
    "trapezoidList",
    "tableList",
    "process",
    "chevron",
    "verticalProcess",
    "stepUp",
    "timeline",
    "accentProcess",
    "continuousBlockProcess",
    "bendingProcess",
    "funnel",
    "gear",
    "cycle",
    "blockCycle",
    "textCycle",
    "continuousCycle",
    "segmentedCycle",
    "multidirectionalCycle",
    "radial",
    "pie",
    "hierarchy",
    "orgChart",
    "nameTitleOrgChart",
    "halfCircleOrgChart",
    "horizontalHierarchy",
    "pyramid",
    "invertedPyramid",
    "segmentedPyramid",
    "venn",
    "linearVenn",
    "stackedVenn",
    "target",
    "nestedTarget",
    "matrix",
    "titledMatrix",
    "gridMatrix",
    "cycleMatrix",
    "pictureList",
    "pictureCaption",
    "pictureProcess",
    "pictureHList",
];
const ALL: [bool; 3] = [true; 3];
const NONE: [bool; 3] = [false; 3];

#[test]
fn a_shape_dressed_by_hand_stays_so_when_the_diagram_changes() -> Done {
    let changes = [
        (
            "smartArt.addNode",
            json!({ "index": 0, "position": "before", "text": "Neu" }),
        ),
        ("smartArt.removeNode", json!({ "index": 0 })),
        ("smartArt.setNodes", json!({ "index": 2, "text": "Ende" })),
        ("smartArt.demote", json!({ "index": 2 })),
        ("smartArt.colors", json!({ "colors": "accent3" })),
        ("smartArt.style", json!({ "style": "intense" })),
        ("smartArt.layout", json!({ "kind": "chevron" })),
    ];
    for is_opened in [false, true] {
        for (id, params) in &changes {
            let mut drawn = Drawn::new("process")?;
            drawn.dress("Zwei")?;
            if is_opened {
                drawn = drawn.again()?;
            }
            drawn.change(id, params)?;
            assert_eq!(drawn.look("Zwei")?, ALL, "{id} {is_opened}");
            if *id == "smartArt.colors" {
                let [fill, _, bold] = drawn.look("Eins")?;
                assert!(!fill && !bold, "{id} {is_opened}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_dressed_shape_goes_with_its_point_and_can_be_reset() -> Done {
    let mut drawn = Drawn::new("process")?;
    drawn.dress("Eins")?;
    let mut nodes = drawn.nodes()?;
    let list = nodes.as_array_mut().ok_or("no points")?;
    list.swap(0, 1);
    drawn.change("smartArt.setNodes", &json!({ "nodes": nodes }))?;
    assert_eq!(drawn.look("Eins")?, ALL);
    assert!(!drawn.look("Zwei")?[0]);
    drawn.change("smartArt.setNodes", &json!({ "reset": true }))?;
    assert_eq!(drawn.look("Eins")?, NONE);
    Ok(())
}

#[test]
fn a_moved_shape_keeps_its_distance() -> Done {
    let mut drawn = Drawn::new("process")?;
    let place = |shape: &Value| shape["place"]["y"].as_f64().unwrap_or_default();
    let before = place(&drawn.shape("Zwei")?);
    drawn
        .editor
        .run("shape.setBounds", &json!({ "y": before - 60.0 }))?;
    drawn.change(
        "smartArt.setNodes",
        &json!({ "index": 0, "text": "Anfang" }),
    )?;
    let after = place(&drawn.shape("Zwei")?);
    assert!((before - 60.0 - after).abs() < 0.5, "{before} {after}");
    Ok(())
}

#[test]
fn an_untouched_diagram_looks_after_a_change_as_if_never_saved() -> Done {
    for kind in KINDS {
        let (mut fresh, opened) = (Drawn::new(kind)?, Drawn::new(kind)?);
        let mut opened = opened.again()?;
        for drawn in [&mut fresh, &mut opened] {
            let long = json!({ "index": 0, "text": "Donaudampfschifffahrtsgesellschaft" });
            drawn.change("smartArt.setNodes", &long)?;
            drawn.change("smartArt.setNodes", &json!({ "index": 0, "text": "Kurz" }))?;
            drawn.change("smartArt.colors", &json!({ "colors": "accent2" }))?;
            drawn.change("smartArt.addNode", &json!({ "index": 1, "text": "Neu" }))?;
        }
        let (a, b) = (fresh.picture(), opened.picture());
        let most = a.iter().zip(&b).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(!a.is_empty() && a.len() == b.len(), "{kind}");
        assert!(most.is_some_and(|by| by <= 8), "{kind} {most:?}");
    }
    Ok(())
}

#[test]
fn the_text_pane_keeps_pictures_and_titles() -> Done {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(FOUR);
    let mut drawn = Drawn::new("pictureList")?;
    let picture = json!({ "index": 1, "data": data, "name": "four.png" });
    drawn.change("smartArt.picture", &picture)?;
    drawn.change(
        "smartArt.setNodes",
        &json!({ "index": 2, "title": "Leitung" }),
    )?;
    let lines = ["Neu", "Eins", "Zwei", "Dritter"];
    let nodes: Value = lines
        .iter()
        .map(|text| json!({ "text": text, "level": 0 }))
        .collect();
    drawn.change("smartArt.setNodes", &json!({ "nodes": nodes }))?;
    let nodes = drawn.nodes()?;
    assert!(!nodes[2]["picture"].is_null(), "{nodes}");
    assert_eq!(nodes[3]["title"], json!("Leitung"));
    assert!(nodes[0]["picture"].is_null());
    Ok(())
}
