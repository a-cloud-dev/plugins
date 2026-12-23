use acloud::serde_json::{Value, json};
use pulldown_cmark::{BlockQuoteKind, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::markup::is_web_address;

#[derive(Default)]
struct Reader {
    open: Vec<Vec<Value>>,
    line: Vec<Value>,
    marks: Vec<Value>,
    lists: Vec<bool>,
    starts_item: bool,
    task: Option<bool>,
    code: Option<(String, String)>,
    skips: bool,
}

pub fn read(text: &str) -> Vec<Value> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut reader = Reader {
        open: vec![Vec::new()],
        ..Reader::default()
    };
    for event in Parser::new_ext(text, options) {
        reader.take(event);
    }
    reader.paragraph();
    reader.open.swap_remove(0)
}

impl Reader {
    fn take(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::Code(text) => self.text(&text),
            Event::Html(text) | Event::InlineHtml(text) if is_break(&text) => self.line_break(),
            Event::Html(text) | Event::InlineHtml(text) => self.text(&text),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.line_break(),
            Event::Rule => {
                self.paragraph();
                self.push(json!({"type": "pageBreak"}));
            }
            Event::TaskListMarker(done) => self.task = Some(done),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::BlockQuote(_) | Tag::Table(_) | Tag::TableHead | Tag::TableRow => {
                self.paragraph();
                self.open.push(Vec::new());
            }
            Tag::CodeBlock(kind) => {
                self.paragraph();
                let language = match kind {
                    CodeBlockKind::Fenced(name) => name.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((language, String::new()));
            }
            Tag::List(first) => {
                self.paragraph();
                self.lists.push(first.is_some());
            }
            Tag::Item => self.starts_item = true,
            Tag::Strong => self.marks.push(json!({"type": "bold"})),
            Tag::Emphasis => self.marks.push(json!({"type": "italic"})),
            Tag::Strikethrough => self.marks.push(json!({"type": "strike"})),
            Tag::Link { dest_url, .. } => self
                .marks
                .push(json!({"type": "link", "attrs": {"href": dest_url.as_ref()}})),
            Tag::MetadataBlock(_) => self.skips = true,
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.paragraph(),
            TagEnd::Item => {
                self.paragraph();
                self.starts_item = false;
            }
            TagEnd::List(_) => {
                self.lists.pop();
            }
            TagEnd::Heading(level) => {
                let line = std::mem::take(&mut self.line);
                let level = level as u8;
                self.push(json!({"type": "heading", "content": line,
                    "attrs": {"level": level, "styleId": format!("Heading{level}")}}));
            }
            TagEnd::CodeBlock => self.code_block(),
            TagEnd::BlockQuote(kind) => self.quote(kind),
            TagEnd::TableCell => {
                let line = std::mem::take(&mut self.line);
                self.push(json!({"type": "tableCell",
                    "content": [{"type": "paragraph", "content": line}]}));
            }
            TagEnd::TableHead => self.row(true),
            TagEnd::TableRow => self.row(false),
            TagEnd::Table => {
                let rows = self.open.pop().unwrap_or_default();
                self.push(json!({"type": "table", "content": rows}));
            }
            TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link => {
                self.marks.pop();
            }
            TagEnd::MetadataBlock(_) => self.skips = false,
            _ => {}
        }
    }

    fn push(&mut self, node: Value) {
        if let Some(blocks) = self.open.last_mut() {
            blocks.push(node);
        }
    }

    fn row(&mut self, header: bool) {
        let cells = self.open.pop().unwrap_or_default();
        self.push(json!({"type": "tableRow", "attrs": {"header": header}, "content": cells}));
    }

    fn quote(&mut self, kind: Option<BlockQuoteKind>) {
        self.paragraph();
        let kind = match kind {
            Some(BlockQuoteKind::Warning | BlockQuoteKind::Caution) => "warning",
            Some(BlockQuoteKind::Tip) => "success",
            Some(BlockQuoteKind::Important) => "note",
            _ => "info",
        };
        let blocks = self.open.pop().unwrap_or_default();
        if !blocks.is_empty() {
            self.push(json!({"type": "panel", "attrs": {"kind": kind}, "content": blocks}));
        }
    }

    fn code_block(&mut self) {
        let Some((language, code)) = self.code.take() else {
            return;
        };
        let code = code.trim_end_matches('\n');
        let content = if code.is_empty() {
            Vec::new()
        } else {
            vec![json!({"type": "text", "text": code})]
        };
        self.push(
            json!({"type": "codeBlock", "attrs": {"language": language}, "content": content}),
        );
    }

    fn line_break(&mut self) {
        self.line.push(json!({"type": "hardBreak"}));
    }

    fn text(&mut self, text: &str) {
        if let Some((_, code)) = &mut self.code {
            code.push_str(text);
            return;
        }
        if self.skips || text.is_empty() {
            return;
        }
        let marks: Vec<&Value> = self.marks.iter().filter(|mark| is_kept(mark)).collect();
        let mut node = json!({"type": "text", "text": text});
        if !marks.is_empty() {
            node["marks"] = json!(marks);
        }
        self.line.push(node);
    }

    fn paragraph(&mut self) {
        if self.line.is_empty() {
            return;
        }
        let line = std::mem::take(&mut self.line);
        let mut node = json!({"type": "paragraph", "content": line});
        if let Some(ordered) = self.lists.last().filter(|_| self.starts_item) {
            let (kind, format, mark) = match (ordered, self.task.take()) {
                (true, _) => ("ordered", "decimal", "%1."),
                (_, Some(true)) => ("bullet", "bullet", "☑"),
                (_, Some(false)) => ("bullet", "bullet", "☐"),
                _ => ("bullet", "bullet", "•"),
            };
            let level = (self.lists.len() - 1).min(8);
            node["attrs"] = json!({"list": {"numId": null, "level": level,
                "kind": kind, "format": format, "text": mark}});
            self.starts_item = false;
        }
        self.push(node);
    }
}

fn is_kept(mark: &Value) -> bool {
    let href = mark["attrs"]["href"].as_str();
    href.is_none_or(is_web_address)
}

fn is_break(text: &str) -> bool {
    let tag: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(tag.as_str(), "<br>" | "<br/>")
}

#[cfg(test)]
mod tests {
    use super::read;
    use crate::blocks::document;
    use crate::markdown::write;

    #[test]
    fn what_was_read_is_written_the_same_way() {
        let text = "# Rules\n\nAsk **Mara** or see [the plan](<https://example.org/plan>).\n\n\
            - one\n    - two\n- [ ] open\n- [x] done\n\nThen\n\n1. first\n1. second\n\n\
            > [!WARNING]\n> Wind\n\n```rust\nlet a = 1;\n```\n\n\
            | A | B |\n| --- | --- |\n| 1 | 2 |\n\n---\n\nEnd\n";
        assert_eq!(write(&document(read(text))), text);
    }

    #[test]
    fn front_matter_and_unsafe_links_are_left_out() {
        let blocks = read("---\ntitle: x\n---\n\n[go](javascript:alert)\n\na<br>b");
        let plain = write(&document(blocks));
        assert_eq!(plain, "go\n\na  \nb\n");
    }
}
