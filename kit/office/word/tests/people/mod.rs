mod at_once;
mod originals;
mod remarks;
mod steps;
mod tables;

use office_word::Editor;
use serde_json::{Value, json};

pub const BLANK: &[u8] = include_bytes!("../../../../../plugins/office/templates/blank-de.docx");

pub type Done = Result<(), String>;

pub struct Table {
    pub people: Vec<Editor>,
}

impl Table {
    pub fn with(bytes: &[u8], people: usize) -> Result<Self, String> {
        let people = (0..people)
            .map(|_| {
                let mut editor = Editor::open("shared.docx", bytes, None)?;
                editor.run("room.start", &json!({}))?;
                Ok(editor)
            })
            .collect::<Result<_, String>>()?;
        Ok(Self { people })
    }

    pub fn run(&mut self, who: usize, id: &str, params: Value) -> Result<Value, String> {
        Ok(self.people[who].run(id, &params)?["value"].take())
    }

    pub fn write(&mut self, who: usize, text: &str) -> Done {
        self.run(who, "text.insert", json!({ "text": text }))
            .map(drop)
    }

    pub fn find(&mut self, who: usize, text: &str) -> Done {
        self.run(who, "select.text", json!({ "text": text }))
            .map(drop)
    }

    pub fn tell(&mut self, who: usize) -> Result<bool, String> {
        let mut change = self.run(who, "room.mine", json!({}))?;
        if change.is_null() {
            return Ok(false);
        }
        for other in 0..self.people.len() {
            change["own"] = json!(other == who);
            self.run(other, "room.take", change.clone())?;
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
            assert!(!self.tell(who)?, "{who} still has something to say");
        }
        Ok(())
    }

    pub fn text(&mut self, who: usize) -> Result<String, String> {
        let value = self.run(who, "document.text", json!({}))?;
        Ok(value["text"]
            .as_str()
            .or(value.as_str())
            .unwrap_or_default()
            .to_owned())
    }

    pub fn agree(&mut self) -> Result<String, String> {
        self.settle()?;
        let first = self.text(0)?;
        for who in 1..self.people.len() {
            assert_eq!(self.text(who)?, first);
        }
        Ok(first)
    }
}
