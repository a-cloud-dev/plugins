use acloud::serde_json::{Value, json};
use pulldown_cmark::{BlockQuoteKind, CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

use crate::compose::Composer;

struct Reader {
    to: Composer,
    code: Option<(String, String)>,
    picture: Option<(String, String)>,
    skips: bool,
}

pub fn read(text: &str) -> Vec<Value> {
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut reader = Reader {
        to: Composer::new(),
        code: None,
        picture: None,
        skips: false,
    };
    for event in Parser::new_ext(text, options) {
        reader.take(event);
    }
    reader.to.finish()
}

impl Reader {
    fn take(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::Code(text) => self.text(&text),
            Event::Html(text) | Event::InlineHtml(text) if is_break(&text) => self.to.line_break(),
            Event::Html(text) | Event::InlineHtml(text) => self.text(&text),
            Event::SoftBreak => self.text(" "),
            Event::HardBreak => self.to.line_break(),
            Event::Rule => {
                self.to.paragraph();
                self.to.push(json!({"type": "pageBreak"}));
            }
            Event::TaskListMarker(done) => self.to.is_task(done),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::BlockQuote(_) | Tag::Table(_) | Tag::TableHead | Tag::TableRow => self.to.open(),
            Tag::TableCell => self.to.open(),
            Tag::CodeBlock(kind) => {
                self.to.paragraph();
                let language = match kind {
                    CodeBlockKind::Fenced(name) => name.to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((language, String::new()));
            }
            Tag::List(first) => self.to.list_starts(first.is_some()),
            Tag::Item => self.to.item_starts(None),
            Tag::Strong => self.to.mark(json!({"type": "bold"})),
            Tag::Emphasis => self.to.mark(json!({"type": "italic"})),
            Tag::Strikethrough => self.to.mark(json!({"type": "strike"})),
            Tag::Link { dest_url, .. } => self
                .to
                .mark(json!({"type": "link", "attrs": {"href": dest_url.as_ref()}})),
            Tag::Image { dest_url, .. } => {
                self.picture = Some((dest_url.to_string(), String::new()));
            }
            Tag::MetadataBlock(_) => self.skips = true,
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::HtmlBlock => self.to.paragraph(),
            TagEnd::Item => self.to.item_ends(),
            TagEnd::List(_) => self.to.list_ends(),
            TagEnd::Heading(level) => self.to.heading(level as u8),
            TagEnd::CodeBlock => {
                if let Some((language, code)) = self.code.take() {
                    self.to.code(&language, &code);
                }
            }
            TagEnd::BlockQuote(kind) => self.to.panel(match kind {
                Some(BlockQuoteKind::Warning | BlockQuoteKind::Caution) => "warning",
                Some(BlockQuoteKind::Tip) => "success",
                Some(BlockQuoteKind::Important) => "note",
                _ => "info",
            }),
            TagEnd::TableCell => self.to.cell((1, 1)),
            TagEnd::TableHead => self.to.row(true),
            TagEnd::TableRow => self.to.row(false),
            TagEnd::Table => self.to.table(),
            TagEnd::Strong | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Link => {
                self.to.unmark();
            }
            TagEnd::Image => {
                if let Some((source, name)) = self.picture.take() {
                    self.to
                        .inline(json!({"type": "image", "attrs": {"src": source, "alt": name}}));
                }
            }
            TagEnd::MetadataBlock(_) => self.skips = false,
            _ => {}
        }
    }

    fn text(&mut self, text: &str) {
        if let Some((_, code)) = &mut self.code {
            code.push_str(text);
        } else if let Some((_, name)) = &mut self.picture {
            name.push_str(text);
        } else if !self.skips {
            self.to.text(text);
        }
    }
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
