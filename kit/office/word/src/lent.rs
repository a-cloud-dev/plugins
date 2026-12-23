use std::sync::Arc;

use wordcraft_engine::doc::StyleSheet;

use crate::Editor;

const WANTED: &[(&str, &[&str])] = &[
    ("insert.link", &["Hyperlink"]),
    ("references.footnote", &["Footnote"]),
    ("references.endnote", &["Endnote"]),
    ("references.toc", &["TOC", "Hyperlink"]),
];
const LINKS: &[&str] = &["://", "www.", "@"];

impl Editor {
    pub(crate) fn lend(&mut self, id: &str) {
        let wanted = WANTED.iter().find(|(command, _)| id.starts_with(command));
        if let Some((_, styles)) = wanted {
            self.lend_styles(styles);
            if id == "insert.link" && self.session.sel.is_collapsed() {
                let mut plain = self.session.typing_props();
                plain.color = None;
                self.session.pending = Some(plain);
            }
        } else if id.starts_with("text.") && self.writes_link() {
            self.lend_styles(&["Hyperlink"]);
        }
    }

    fn writes_link(&self) -> bool {
        let document = &self.session.doc;
        let paragraph = document.para_at(&self.session.sel.focus);
        paragraph.is_some_and(|paragraph| LINKS.iter().any(|sign| paragraph.text.contains(sign)))
    }

    fn lend_styles(&mut self, prefixes: &[&str]) {
        let held = &self.session.doc.styles;
        let missing: Vec<_> = StyleSheet::builtin()
            .styles
            .into_iter()
            .filter(|style| prefixes.iter().any(|prefix| style.id.starts_with(prefix)))
            .filter(|style| held.get(&style.id).is_none() && held.find(&style.name).is_none())
            .collect();
        if missing.is_empty() {
            return;
        }
        let styles = Arc::make_mut(&mut self.session.doc.styles);
        for style in missing {
            styles.upsert(style);
        }
    }
}
