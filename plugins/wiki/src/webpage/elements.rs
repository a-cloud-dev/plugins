use acloud::serde_json::json;

use super::{End, FILE, Page, Tag, macros};
use crate::blocks::{app, child_pages, is_key};
use crate::shape::is_day;

const SKIPPED: [&str; 12] = [
    "page-metadata",
    "toc-macro",
    "plugin_pagetree",
    "childpages-macro",
    "expand-control-icon",
    "aui-icon",
    "hidden",
    "aui-toolbar",
    "comment-threads",
    "recently-updated",
    "userprofile",
    "greybox",
];

fn number(tag: &Tag, name: &str) -> u64 {
    tag.get(name).trim().parse().unwrap_or(1).clamp(1, 100)
}

fn list_kind(tag: &Tag) -> bool {
    tag.name == "ol"
}

fn is_far(address: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|start| address.starts_with(start))
}

fn macro_kind(tag: &Tag) -> Option<&'static str> {
    if tag.name == "aside" {
        let kinds = ["success", "note", "warning"];
        return Some(
            kinds
                .into_iter()
                .find(|kind| tag.has(kind))
                .unwrap_or("info"),
        );
    }
    if !tag.has("confluence-information-macro") {
        return (tag.has("panel") && !tag.has("code")).then_some("info");
    }
    let kinds = [
        ("confluence-information-macro-tip", "success"),
        ("confluence-information-macro-note", "note"),
        ("confluence-information-macro-warning", "warning"),
    ];
    let found = kinds.iter().find(|(class, _)| tag.has(class));
    Some(found.map_or("info", |(_, kind)| kind))
}

fn lozenge(tag: &Tag) -> Option<&'static str> {
    if tag.has("status") {
        let colours = ["green", "red", "yellow", "blue", "purple"];
        let found = colours.into_iter().find(|colour| tag.has(colour));
        return Some(found.unwrap_or("grey"));
    }
    if !tag.has("status-macro") {
        return None;
    }
    let kinds = [
        ("aui-lozenge-success", "green"),
        ("aui-lozenge-error", "red"),
        ("aui-lozenge-current", "yellow"),
        ("aui-lozenge-moved", "yellow"),
        ("aui-lozenge-complete", "blue"),
        ("aui-lozenge-progress", "blue"),
        ("aui-lozenge-new", "purple"),
    ];
    let found = kinds.iter().find(|(class, _)| tag.has(class));
    Some(found.map_or("grey", |(_, colour)| colour))
}

fn brush(tag: &Tag) -> String {
    let params = tag.get("data-syntaxhighlighter-params");
    let found = params.split(';').find_map(|part| {
        part.trim()
            .strip_prefix("brush:")
            .map(|name| name.trim().to_owned())
    });
    let class = tag.get("class").split_whitespace();
    let named = || {
        class
            .filter_map(|one| one.strip_prefix("language-"))
            .next()
            .map(str::to_owned)
    };
    found.or_else(named).unwrap_or_default()
}

impl Page {
    pub(super) fn start(&mut self, tag: &Tag) -> End {
        if tag.name.contains(':') {
            return self.macro_start(tag);
        }
        if let Some(end) = self.special(tag) {
            return end;
        }
        match tag.name.as_str() {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.to.paragraph();
                let level = tag.name.as_bytes()[1] - b'0';
                End::Heading(level - u8::from(self.is_ours && level > 1))
            }
            "p" | "div" | "section" | "article" | "header" | "footer" | "figure" | "dl" | "dt"
            | "dd" | "address" | "center" | "main" => {
                self.to.paragraph();
                End::Flush
            }
            "strong" | "b" => self.mark("bold"),
            "em" | "i" | "cite" | "dfn" => self.mark("italic"),
            "u" | "ins" => self.mark("underline"),
            "s" | "del" | "strike" => self.mark("strike"),
            "sup" => self.mark("superscript"),
            "sub" => self.mark("subscript"),
            "a" => self.anchor(tag),
            "br" => {
                self.to.line_break();
                End::Nothing
            }
            "hr" => {
                self.to.paragraph();
                self.to.push(json!({"type": "pageBreak"}));
                End::Nothing
            }
            "img" => self.image(tag),
            _ => self.block(tag),
        }
    }

    fn block(&mut self, tag: &Tag) -> End {
        match tag.name.as_str() {
            "ul" | "ol" => {
                self.to.list_starts(list_kind(tag));
                End::List
            }
            "li" => {
                self.to.item_starts(self.task_of(tag));
                End::Item
            }
            "input" if tag.get("type") == "checkbox" && self.to.is_line_empty() => {
                let done = tag.attrs.iter().any(|(name, _)| name == "checked");
                self.to.is_task(done);
                End::Nothing
            }
            "table" | "tr" | "td" | "th" => self.table_part(tag),
            "pre" => {
                self.to.paragraph();
                self.capture();
                self.kept_space += 1;
                End::Code(brush(tag))
            }
            "blockquote" => {
                self.to.open();
                End::Panel("info")
            }
            "details" => {
                self.to.open();
                self.expands.push(String::new());
                End::Expand
            }
            "summary" => {
                self.capture();
                End::ExpandTitle
            }
            "time" if is_day(tag.get("datetime")) => {
                let day = tag.get("datetime");
                self.to
                    .inline(json!({"type": "due", "attrs": {"date": day}}));
                self.skip()
            }
            "head" | "script" | "style" | "noscript" | "nav" | "svg" | "button" | "select"
            | "form" | "iframe" | "template" => self.skip(),
            _ => End::Nothing,
        }
    }

    pub(super) fn skip(&mut self) -> End {
        self.skips += 1;
        End::Skip
    }

    pub(super) fn mark(&mut self, kind: &str) -> End {
        self.to.mark(json!({"type": kind}));
        End::Mark
    }

    fn task_of(&self, tag: &Tag) -> Option<bool> {
        let list = self.stack.iter().rev().find(|(name, _)| name == "ul");
        let is_task = !tag.get("data-inline-task-id").is_empty() && list.is_some();
        is_task.then(|| tag.has("checked"))
    }

    fn special(&mut self, tag: &Tag) -> Option<End> {
        if tag.has("toc-macro") {
            self.to.paragraph();
            self.to.push(json!({"type": "toc", "attrs": {"items": []}}));
        }
        if tag.has("childpages-macro") || tag.has("plugin_pagetree") {
            self.to.paragraph();
            self.to.push(child_pages());
        }
        let key = tag.get("data-block");
        if tag.has("page-block") && is_key(key) {
            self.to.paragraph();
            self.to.push(app(key));
            return Some(self.skip());
        }
        if SKIPPED.iter().any(|class| tag.has(class)) && !tag.closed {
            return Some(self.skip());
        }
        if let Some(kind) = macro_kind(tag) {
            self.to.open();
            return Some(End::Panel(kind));
        }
        if let Some(colour) = lozenge(tag) {
            self.capture();
            return Some(End::Status(colour));
        }
        if tag.has("panelHeader") || (tag.name == "p" && tag.has("title")) {
            self.to.paragraph();
            self.to.mark(json!({"type": "bold"}));
            return Some(End::Lines);
        }
        if tag.has("expand-container") {
            self.to.open();
            self.expands.push(String::new());
            return Some(End::Expand);
        }
        if tag.has("expand-control-text") {
            self.capture();
            return Some(End::ExpandTitle);
        }
        None
    }

    fn anchor(&mut self, tag: &Tag) -> End {
        let address = tag.get("href");
        if address.is_empty() || address.starts_with('#') || tag.has("confluence-userlink") {
            return End::Nothing;
        }
        let href = if is_far(address) {
            address.to_owned()
        } else {
            format!("{}{address}", super::PAGE)
        };
        self.to
            .mark(json!({"type": "link", "attrs": {"href": href}}));
        End::Mark
    }

    fn image(&mut self, tag: &Tag) -> End {
        let emoji = tag.get("data-emoji-fallback");
        if tag.has("emoticon") || !emoji.is_empty() {
            self.to.text(emoji);
            return End::Nothing;
        }
        let named = ["data-linked-resource-default-alias", "alt"]
            .into_iter()
            .map(|name| tag.get(name))
            .find(|name| !name.is_empty());
        let name = named.unwrap_or_default().to_owned();
        match tag.get("src") {
            "" => {}
            source if is_far(source) => self.picture_link(source, &name),
            source if source.starts_with("data:") => {
                self.left_out.insert(super::EMBEDDED.to_owned());
            }
            source => {
                let width = tag.get("width").trim_end_matches("px").parse().ok();
                self.picture(&format!("{FILE}{source}"), &name, width);
            }
        }
        End::Nothing
    }

    fn table_part(&mut self, tag: &Tag) -> End {
        if tag.name == "table" {
            self.tables += 1;
            if self.tables > 1 {
                self.to.paragraph();
                return End::Table;
            }
            self.to.open();
            return End::Table;
        }
        if self.tables != 1 {
            self.to.paragraph();
            return End::Flush;
        }
        if tag.name == "tr" {
            self.to.open();
            self.header_cells = true;
            return End::Row { header: false };
        }
        self.header_cells &= tag.name == "th";
        self.to.open();
        End::Cell {
            spans: (number(tag, "colspan"), number(tag, "rowspan")),
        }
    }

    pub(super) fn end(&mut self, end: End) {
        match end {
            End::Nothing => {}
            End::Body => {
                self.to.paragraph();
                self.skips += 1;
            }
            End::Skip => self.skips = self.skips.saturating_sub(1),
            End::Mark => self.to.unmark(),
            End::Lines => {
                self.to.paragraph();
                self.to.unmark();
            }
            End::Flush => self.to.paragraph(),
            End::List => self.to.list_ends(),
            End::Item => self.to.item_ends(),
            End::Table => {
                self.tables = self.tables.saturating_sub(1);
                if self.tables == 0 {
                    self.to.table();
                } else {
                    self.to.paragraph();
                }
            }
            End::Row { header } => self.to.row(header || self.header_cells),
            End::Cell { spans } => self.to.cell(spans),
            End::Heading(level) => self.to.heading(level),
            End::Panel(kind) => self.to.panel(kind),
            End::Expand => {
                let title = self.expands.pop().unwrap_or_default();
                self.to.expand(&title);
            }
            End::ExpandTitle => {
                let title = self.captured();
                if let Some(held) = self.expands.last_mut() {
                    *held = title;
                }
            }
            End::Code(language) => {
                self.kept_space = self.kept_space.saturating_sub(1);
                let code = self.capture.pop().unwrap_or_default();
                self.to.code(&language, &code);
            }
            End::Status(colour) => {
                let text = self.captured();
                self.to.inline(macros::status(&text, colour));
            }
            other => self.macro_end(other),
        }
    }
}
