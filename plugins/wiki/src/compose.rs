use acloud::serde_json::{Value, json};

use crate::document::children;

const MOST_ROWS: usize = 400;

#[derive(Default)]
pub struct Composer {
    open: Vec<Vec<Value>>,
    line: Vec<Value>,
    marks: Vec<Value>,
    lists: Vec<bool>,
    starts_item: bool,
    task: Option<bool>,
}

impl Composer {
    pub fn new() -> Self {
        Self {
            open: vec![Vec::new()],
            ..Self::default()
        }
    }

    pub fn finish(mut self) -> Vec<Value> {
        while self.open.len() > 1 {
            self.close_into_outer();
        }
        self.paragraph();
        self.open.swap_remove(0)
    }

    pub fn open(&mut self) {
        self.paragraph();
        self.open.push(Vec::new());
    }

    pub fn close(&mut self) -> Vec<Value> {
        self.paragraph();
        if self.open.len() > 1 {
            self.open.pop().unwrap_or_default()
        } else {
            Vec::new()
        }
    }

    pub fn close_into_outer(&mut self) {
        let blocks = self.close();
        blocks.into_iter().for_each(|block| self.push(block));
    }

    pub fn push(&mut self, node: Value) {
        if let Some(blocks) = self.open.last_mut() {
            blocks.push(node);
        }
    }

    pub fn mark(&mut self, mark: Value) {
        self.marks.push(mark);
    }

    pub fn unmark(&mut self) {
        self.marks.pop();
    }

    pub fn is_line_empty(&self) -> bool {
        self.line.is_empty()
    }

    pub fn ends_with_space(&self) -> bool {
        let last = self.line.last();
        last.is_none_or(|node| {
            node["type"] == "hardBreak"
                || node["text"]
                    .as_str()
                    .is_some_and(|text| text.ends_with(char::is_whitespace))
        })
    }

    pub fn text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let mut marks: Vec<&Value> = Vec::new();
        for mark in &self.marks {
            if marks.iter().all(|held| held["type"] != mark["type"]) {
                marks.push(mark);
            }
        }
        let mut node = json!({"type": "text", "text": text});
        if !marks.is_empty() {
            node["marks"] = json!(marks);
        }
        match self.line.last_mut() {
            Some(last) if last["type"] == "text" && last["marks"] == node["marks"] => {
                let joined = last["text"].as_str().unwrap_or_default().to_owned() + text;
                last["text"] = json!(joined);
            }
            _ => self.line.push(node),
        }
    }

    pub fn inline(&mut self, node: Value) {
        self.line.push(node);
    }

    pub fn line_break(&mut self) {
        self.line.push(json!({"type": "hardBreak"}));
    }

    pub fn list_starts(&mut self, ordered: bool) {
        self.paragraph();
        self.lists.push(ordered);
    }

    pub fn list_ends(&mut self) {
        self.paragraph();
        self.lists.pop();
    }

    pub fn item_starts(&mut self, task: Option<bool>) {
        self.paragraph();
        self.starts_item = true;
        self.task = task;
    }

    pub fn item_ends(&mut self) {
        self.paragraph();
        self.starts_item = false;
        self.task = None;
    }

    pub fn is_task(&mut self, done: bool) {
        self.task = Some(done);
    }

    fn take_line(&mut self) -> Vec<Value> {
        let mut line = std::mem::take(&mut self.line);
        while line.last().is_some_and(|node| node["type"] == "hardBreak") {
            line.pop();
        }
        let ending = line.last().and_then(|node| node["text"].as_str());
        let ending = ending.map(|text| text.trim_end_matches([' ', '\n', '\t']).to_owned());
        if let (Some(ending), Some(last)) = (ending, line.last_mut()) {
            last["text"] = json!(ending);
            if ending.is_empty() {
                line.pop();
            }
        }
        line
    }

    pub fn heading(&mut self, level: u8) {
        let line = self.take_line();
        if line.is_empty() {
            return;
        }
        let level = level.clamp(1, 6);
        self.push(json!({"type": "heading", "content": line,
            "attrs": {"level": level, "styleId": format!("Heading{level}")}}));
    }

    pub fn paragraph(&mut self) {
        let line = self.take_line();
        if line.is_empty() {
            return;
        }
        let mut node = json!({"type": "paragraph", "content": line});
        if let Some(ordered) = self.lists.last().filter(|_| self.starts_item) {
            let (kind, format, mark) = match (self.task.take(), ordered) {
                (Some(true), _) => ("bullet", "bullet", "☑"),
                (Some(false), _) => ("bullet", "bullet", "☐"),
                (None, true) => ("ordered", "decimal", "%1."),
                (None, false) => ("bullet", "bullet", "•"),
            };
            let level = (self.lists.len() - 1).min(8);
            node["attrs"] = json!({"list": {"numId": null, "level": level,
                "kind": kind, "format": format, "text": mark}});
            self.starts_item = false;
        }
        self.push(node);
    }

    pub fn cell(&mut self, spans: (u64, u64)) {
        let mut blocks = self.close();
        if blocks.is_empty() {
            blocks.push(json!({"type": "paragraph"}));
        }
        let mut cell = json!({"type": "tableCell", "content": blocks});
        if spans != (1, 1) {
            cell["attrs"] = json!({"colspan": spans.0, "rowspan": spans.1});
        }
        self.push(cell);
    }

    pub fn row(&mut self, header: bool) {
        let cells = self.close();
        if !cells.is_empty() {
            self.push(json!({"type": "tableRow", "attrs": {"header": header}, "content": cells}));
        }
    }

    pub fn table(&mut self) {
        let rows = self.close();
        for some in rows.chunks(MOST_ROWS) {
            self.push(json!({"type": "table", "content": some}));
        }
    }

    pub fn panel(&mut self, kind: &str) {
        let blocks = self.close();
        if !blocks.is_empty() {
            self.push(json!({"type": "panel", "attrs": {"kind": kind}, "content": blocks}));
        }
    }

    pub fn expand(&mut self, title: &str) {
        let mut blocks = self.close();
        let mut head = json!({"type": "expandTitle"});
        if !title.is_empty() {
            head["content"] = json!([{"type": "text", "text": title}]);
        }
        blocks.insert(0, head);
        self.push(json!({"type": "expand", "attrs": {"open": false}, "content": blocks}));
    }

    pub fn code(&mut self, language: &str, code: &str) {
        self.paragraph();
        let fits = |c: &char| c.is_ascii_alphanumeric() || "_+#. -".contains(*c);
        let language: String = language.chars().filter(fits).take(40).collect();
        let code = code.trim_matches('\n');
        let mut node = json!({"type": "codeBlock", "attrs": {"language": language}});
        if !code.is_empty() {
            node["content"] = json!([{"type": "text", "text": code}]);
        }
        self.push(node);
    }
}

pub fn is_empty(blocks: &[Value]) -> bool {
    blocks
        .iter()
        .all(|block| block["type"] == "paragraph" && children(block).is_empty())
}
