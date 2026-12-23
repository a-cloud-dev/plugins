use acloud::serde_json::Value;

use crate::document::children;
use crate::markup::{Form, code_of, escape, inline, inside};

const STYLE: &str = "body{font:16px/1.6 system-ui,sans-serif;max-width:46rem;margin:3rem auto;padding:0 1rem;color:#1f2328}\
table{border-collapse:collapse}td,th{border:1px solid #d0d7de;padding:.4rem .7rem;text-align:left;vertical-align:top}\
pre{background:#f6f8fa;padding:1rem;overflow:auto}aside{border-left:4px solid #1a73e8;padding:.2rem 1rem;margin:1rem 0;background:#f6f8fa}\
aside.success{border-color:#1a7f37}aside.note{border-color:#8250df}aside.warning{border-color:#bf8700}\
.status{border-radius:4px;padding:.1rem .4rem;font-size:.85em;background:#eaeef2}.status.green{background:#dafbe1}.status.red{background:#ffebe9}\
.status.yellow{background:#fff8c5}.status.blue{background:#ddf4ff}.status.purple{background:#fbefff}\
ul.tasks{list-style:none;padding-left:1.2rem}nav,footer{color:#59636e;font-size:.9em}\
img{max-width:100%;height:auto}section{break-before:page}";

pub fn page(title: &str, language: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"{language}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{}</title><style>{STYLE}</style></head><body>{body}</body></html>",
        escape(title)
    )
}

pub fn write(doc: &Value) -> String {
    blocks(doc)
}

#[derive(Default)]
struct Lists {
    open: Vec<&'static str>,
    out: String,
}

impl Lists {
    fn close_to(&mut self, depth: usize) {
        while self.open.len() > depth {
            let end = self.open.pop().unwrap_or_default();
            self.out.push_str(&format!("</li></{end}>"));
        }
    }

    fn item(&mut self, node: &Value, list: &Value) {
        let level = usize::try_from(list["level"].as_u64().unwrap_or(0).min(8)).unwrap_or(0);
        let done = match list["text"].as_str() {
            Some("☐") => Some(false),
            Some("☑" | "☒") => Some(true),
            _ => None,
        };
        let is_numbered = list["kind"] == "ordered";
        let kind = if is_numbered { "ol" } else { "ul" };
        self.close_to(level + 1);
        if self.open.len() == level + 1 && self.open.last() != Some(&kind) {
            self.close_to(level);
        } else if self.open.len() == level + 1 {
            self.out.push_str("</li>");
        }
        while self.open.len() <= level {
            let kind = if self.open.len() == level { kind } else { "ul" };
            let class = if done.is_some() {
                " class=\"tasks\""
            } else {
                ""
            };
            let missing = if self.open.len() == level { "" } else { "<li>" };
            self.out.push_str(&format!("<{kind}{class}>{missing}"));
            self.open.push(kind);
        }
        let tick = match done {
            Some(true) => "<input type=\"checkbox\" disabled checked> ",
            Some(false) => "<input type=\"checkbox\" disabled> ",
            None => "",
        };
        self.out
            .push_str(&format!("<li>{tick}{}", inside(node, Form::Html)));
    }
}

fn blocks(node: &Value) -> String {
    let mut lists = Lists::default();
    for child in children(node) {
        let list = &child["attrs"]["list"];
        if child["type"] == "paragraph" && list.is_object() {
            lists.item(child, list);
            continue;
        }
        lists.close_to(0);
        lists.out.push_str(&block(child));
    }
    lists.close_to(0);
    lists.out
}

fn table(node: &Value) -> String {
    let mut out = "<table>".to_owned();
    for row in children(node) {
        let is_head = row["attrs"]["header"] == true;
        let tag = if is_head { "th" } else { "td" };
        out.push_str("<tr>");
        for cell in children(row) {
            let span = |name: &str| match cell["attrs"][name].as_u64() {
                Some(count) if count > 1 => format!(" {name}=\"{count}\""),
                _ => String::new(),
            };
            let spans = span("colspan") + &span("rowspan");
            out.push_str(&format!("<{tag}{spans}>{}</{tag}>", blocks(cell)));
        }
        out.push_str("</tr>");
    }
    out + "</table>"
}

fn block(node: &Value) -> String {
    let word = |name: &str| escape(node["attrs"][name].as_str().unwrap_or_default());
    match node["type"].as_str().unwrap_or_default() {
        "heading" => {
            let level = node["attrs"]["level"].as_u64().unwrap_or(1).clamp(1, 5) + 1;
            format!("<h{level}>{}</h{level}>", inside(node, Form::Html))
        }
        "codeBlock" => format!(
            "<pre class=\"language-{}\">{}</pre>",
            word("language").replace(' ', "-"),
            escape(&code_of(node))
        ),
        "panel" => format!("<aside class=\"{}\">{}</aside>", word("kind"), blocks(node)),
        "expand" => format!("<details open>{}</details>", blocks(node)),
        "expandTitle" => format!("<summary>{}</summary>", inside(node, Form::Html)),
        "table" => table(node),
        "pageBreak" => "<hr>".to_owned(),
        "toc" => "<div class=\"toc-macro\"></div>".to_owned(),
        "image" => format!("<p>{}</p>", inline(node, Form::Html)),
        _ => format!("<p>{}</p>", inside(node, Form::Html)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::document;
    use crate::webpage::read;
    use acloud::serde_json::json;

    fn item(level: u8, kind: &str, text: &str, word: &str) -> Value {
        json!({"type": "paragraph", "attrs": {"list": {"level": level, "kind": kind, "text": text}},
            "content": [{"type": "text", "text": word}]})
    }

    #[test]
    fn lists_are_nested_and_start_again() {
        let plain = json!({"type": "paragraph", "content": [{"type": "text", "text": "y"}]});
        let doc = document(vec![
            item(0, "ordered", "%1.", "a"),
            item(1, "ordered", "%1.", "b"),
            item(0, "ordered", "%1.", "c"),
            item(1, "bullet", "•", "d"),
            plain,
            item(1, "bullet", "☑", "e"),
        ]);
        let expected = "<ol><li>a<ol><li>b</li></ol></li><li>c<ul><li>d</li></ul></li></ol><p>y</p>\
            <ul class=\"tasks\"><li><ul class=\"tasks\"><li><input type=\"checkbox\" disabled checked> e</li></ul></li></ul>";
        assert_eq!(write(&doc), expected);
    }

    #[test]
    fn a_written_page_is_read_back_the_same() {
        let text = "<main data-emoji=\"\"><h2>Rules</h2><p>Ask <strong>Mara</strong> <em>now</em>.</p>\
            <aside class=\"warning\"><p>Wind</p></aside><details open><summary>More</summary><p>In</p></details>\
            <table><tr><th>A</th><th>B</th></tr><tr><td colspan=\"2\"><p>1</p></td></tr></table>\
            <pre class=\"language-sql\">SELECT 1\n  &lt; 2</pre><div class=\"toc-macro\"></div>\
            <p><span class=\"status green\">Open</span> <time datetime=\"2026-01-02\">2026-01-02</time></p>\
            <ul class=\"tasks\"><li><input type=\"checkbox\" disabled> x</li></ul>\
            <p><span class=\"childpages-macro\">Child pages</span></p>";
        let once = write(&document(read(text).blocks));
        let twice = write(&document(
            read(&format!("<main data-emoji=\"\">{once}")).blocks,
        ));
        assert_eq!(once, twice);
        for part in [
            "aside class=\"warning\"",
            "<summary>More",
            "status green",
            "language-sql",
            "toc-macro",
            "datetime",
            "colspan",
            "tasks",
            "childpages",
        ] {
            assert!(once.contains(part), "{part} is missing in {once}");
        }
    }
}
