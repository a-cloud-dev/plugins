mod alike;
mod at_once;
mod crowd;
mod diagrams;
mod remarks;
mod steps;

use deckcraft_engine::cmd::file::open_checked;
use deckcraft_engine::model::{Shape, ShapeKind, TextBody};
use office_deck::Editor;
use serde_json::{Value, json};

pub const PITCH: &[u8] = include_bytes!("../../../../../plugins/office/templates/pitch-en.pptx");
pub const NAME: &str = "shared.pptx";

pub type Done = Result<(), String>;

pub struct Table {
    pub people: Vec<Editor>,
}

impl Table {
    pub fn with(bytes: &[u8], people: usize) -> Result<Self, String> {
        let mut table = Self { people: Vec::new() };
        for _ in 0..people {
            table.join(bytes)?;
        }
        Ok(table)
    }

    pub fn join(&mut self, bytes: &[u8]) -> Done {
        let mut editor = Editor::open(NAME, bytes, None)?;
        editor.run("room.start", &json!({}))?;
        self.people.push(editor);
        Ok(())
    }

    pub fn run(&mut self, who: usize, id: &str, params: Value) -> Result<Value, String> {
        let done = self.people[who].run(id, &params);
        Ok(done.map_err(|error| format!("{id} {params}: {error}"))?["value"].take())
    }

    pub fn write(&mut self, who: usize, shape: &Value, place: Value, text: &str) -> Done {
        let caret = json!({ "id": shape, "at": place });
        self.run(who, "text.edit", caret)?;
        self.run(who, "text.insert", json!({ "text": text }))?;
        Ok(())
    }

    pub fn tell(&mut self, who: usize) -> Result<bool, String> {
        let change = self.run(who, "room.mine", json!({}))?.to_string();
        let mut change: Value = serde_json::from_str(&change).map_err(|error| error.to_string())?;
        if change.is_null() {
            return Ok(false);
        }
        for other in 0..self.people.len() {
            change["own"] = json!(other == who);
            self.run(other, "room.take", change.clone())
                .map_err(|error| format!("{who} to {other}: {}", cut(&error)))?;
        }
        Ok(true)
    }

    pub fn settle(&mut self) -> Done {
        for _ in 0..4 {
            for who in 0..self.people.len() {
                self.tell(who)?;
            }
        }
        for who in 0..self.people.len() {
            let left = self.run(who, "room.mine", json!({}))?;
            assert!(left.is_null(), "{who} still says {left}");
        }
        Ok(())
    }

    pub fn agree(&mut self) -> Result<Vec<String>, String> {
        self.settle()?;
        let first = told(&self.people[0].save(NAME)?)?;
        for person in &mut self.people {
            assert_eq!(told(&person.save(NAME)?)?, first);
            assert_eq!(told(&person.agreed(NAME, false)?)?, first);
        }
        Ok(first)
    }
}

fn cut(text: &str) -> String {
    text.chars().take(300).collect()
}

fn words(body: &TextBody) -> String {
    let of = |run: &deckcraft_engine::model::Run| {
        let look = if run.props.bold == Some(true) {
            "*"
        } else {
            ""
        };
        format!("{look}{}{look}", run.text)
    };
    let lines = body.paragraphs.iter();
    let lines = lines.map(|one| one.runs.iter().map(of).collect::<String>());
    lines.collect::<Vec<_>>().join("/")
}

fn drawn(shapes: &[Shape], depth: usize, out: &mut Vec<String>) {
    for shape in shapes {
        let place = shape.xfrm.as_ref();
        let place = place.map(|at| [at.x, at.y, at.w, at.h].map(|side| (side * 10.0).round()));
        let text = shape.text.as_ref().map(words).unwrap_or_default();
        let cells = match &shape.kind {
            ShapeKind::Table(table) => {
                let row = |row: &deckcraft_engine::model::table::Row| {
                    let cells = row.cells.iter().map(|cell| words(&cell.text));
                    cells.collect::<Vec<_>>().join("|")
                };
                table.rows.iter().map(row).collect::<Vec<_>>().join(" ; ")
            }
            _ => String::new(),
        };
        let start = " ".repeat(depth + 1);
        out.push(format!("{start}{} {place:?} {text}{cells}", shape.id.0));
        drawn(shape.children(), depth + 1, out);
    }
}

fn told(bytes: &[u8]) -> Result<Vec<String>, String> {
    let (document, _) = open_checked(NAME, bytes).map_err(|error| error.to_string())?;
    let mut out = Vec::new();
    for slide in &document.slides {
        let layout = document.layout(slide.layout).map(|(_, one)| &one.name);
        let notes = words(&slide.notes);
        out.push(format!(
            "slide {layout:?} {} {} {notes} {:?} {:?}",
            slide.hidden,
            slide.animations.len(),
            slide
                .comments
                .iter()
                .map(|one| &one.text)
                .collect::<Vec<_>>(),
            slide.background,
        ));
        drawn(&slide.shapes, 0, &mut out);
    }
    for section in &document.sections {
        let places = section.slides.iter().map(|id| document.slide_index(*id));
        out.push(format!(
            "section {} {:?}",
            section.name,
            places.collect::<Vec<_>>()
        ));
    }
    Ok(out)
}

pub fn has(all: &[String], text: &str) -> bool {
    all.iter().any(|line| line.contains(text))
}

pub fn slide(at: usize) -> Value {
    json!({ "index": at })
}

impl Table {
    pub fn shapes(&mut self, who: usize) -> Result<Vec<Value>, String> {
        let slide = self.run(who, "slide.inspect", json!({}))?;
        let shapes = slide["shapes"].as_array().cloned().unwrap_or_default();
        Ok(shapes.iter().map(|shape| shape["id"].clone()).collect())
    }

    pub fn say(&mut self, who: usize, shape: &Value, text: &str) -> Done {
        self.run(who, "text.set", json!({ "id": shape, "text": text }))?;
        Ok(())
    }

    pub fn boxed(&mut self, who: usize, text: &str, x: u32) -> Result<Value, String> {
        let place = json!({ "rect": [x, 300, 200, 40], "text": text });
        Ok(self.run(who, "insert.textBox", place)?["id"].take())
    }
}
