use acloud::serde_json::{Value, json};

use super::{End, FILE, Link, Macro, Page, TITLE, Tag};
use crate::blocks::{app, child_pages};
use crate::fills::label_key;

pub fn status(text: &str, colour: &str) -> Value {
    json!({"type": "status", "attrs": {"text": text, "color": colour}})
}

fn colour_of(name: &str) -> &'static str {
    match name.to_lowercase().as_str() {
        "green" => "green",
        "red" => "red",
        "yellow" => "yellow",
        "blue" => "blue",
        "purple" => "purple",
        _ => "grey",
    }
}

fn panel_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "info" | "panel" | "excerpt" | "quote" => "info",
        "tip" => "success",
        "note" => "note",
        "warning" => "warning",
        _ => return None,
    })
}

fn label_in(text: &str) -> String {
    let told = match text.split_once("label") {
        Some((_, rest)) if text.contains('"') => rest.split('"').nth(1),
        _ => text.split(',').next(),
    };
    told.unwrap_or_default().trim().to_owned()
}

fn is_code(name: &str) -> bool {
    matches!(name, "code" | "noformat")
}

impl Page {
    pub(super) fn macro_start(&mut self, tag: &Tag) -> End {
        match tag.name.as_str() {
            "ac:structured-macro" | "ac:macro" => self.open_macro(tag.get("ac:name")),
            "ac:parameter" => {
                self.capture();
                End::Parameter(tag.get("ac:name").to_owned())
            }
            "ac:plain-text-body" => {
                self.capture();
                End::Parameter("\n".to_owned())
            }
            "ac:task-list" => {
                self.to.list_starts(false);
                End::List
            }
            "ac:task" => {
                self.to.item_starts(Some(false));
                End::Item
            }
            "ac:task-status" => {
                self.capture();
                End::TaskState
            }
            "ac:task-id" | "ac:task-uuid" | "ac:placeholder" | "ac:adf-fallback" => self.skip(),
            "ac:link" => {
                self.links.push(Link::default());
                End::Link
            }
            "ac:plain-text-link-body" | "ac:link-body" => {
                self.show_link();
                End::Nothing
            }
            "ac:image" => {
                self.links.push(Link {
                    label: tag.get("ac:alt").to_owned(),
                    width: tag.get("ac:width").trim_end_matches("px").parse().ok(),
                    ..Link::default()
                });
                End::Picture
            }
            "ac:emoticon" => {
                self.to.text(tag.get("ac:emoji-fallback"));
                End::Nothing
            }
            name if name.starts_with("ri:") => {
                self.resource(tag);
                End::Nothing
            }
            _ => End::Nothing,
        }
    }

    fn open_macro(&mut self, name: &str) -> End {
        match name {
            "status" => {}
            "expand" => self.to.open(),
            _ if panel_of(name).is_some() => self.to.open(),
            _ => self.to.paragraph(),
        }
        self.macros.push(Macro {
            name: name.to_owned(),
            ..Macro::default()
        });
        End::Macro
    }

    fn resource(&mut self, tag: &Tag) {
        let is_picture = matches!(self.stack.last(), Some((name, _)) if name == "ac:image");
        let target = match tag.name.as_str() {
            "ri:page" if tag.get("ri:space-key").is_empty() => {
                let title = tag.get("ri:content-title");
                Some((format!("{TITLE}{title}"), title.to_owned()))
            }
            "ri:page" => Some((String::new(), tag.get("ri:content-title").to_owned())),
            "ri:attachment" => {
                let name = tag.get("ri:filename").to_owned();
                Some((format!("{FILE}{name}"), name))
            }
            "ri:url" => Some((tag.get("ri:value").to_owned(), String::new())),
            "ri:user" => {
                self.left_out.insert(super::PERSON.to_owned());
                let names = ["ri:username", "ri:userkey", "ri:account-id"];
                let person = names.map(|name| tag.get(name));
                let person = person.into_iter().find(|key| !key.is_empty());
                person.map(|key| (format!("{}{key}", super::PERSON_LINK), "@".to_owned()))
            }
            _ => None,
        };
        let Some((address, label)) = target else {
            return;
        };
        let is_file = tag.name == "ri:attachment";
        if let Some(link) = self.links.last_mut() {
            if link.label.is_empty() {
                link.label = label;
            }
            if !address.is_empty() && (is_picture || !is_file) {
                link.target = Some(json!(address));
            }
        }
    }

    fn show_link(&mut self) {
        let Some(link) = self.links.last_mut() else {
            return;
        };
        link.label.clear();
        if let Some(target) = link.target.take() {
            link.is_marked = true;
            self.to
                .mark(json!({"type": "link", "attrs": {"href": target}}));
        }
    }

    fn end_link(&mut self) {
        let Some(link) = self.links.pop() else {
            return;
        };
        if link.is_marked {
            self.to.unmark();
        } else if let Some(target) = link.target {
            self.to
                .mark(json!({"type": "link", "attrs": {"href": target}}));
            self.to.text(&link.label);
            self.to.unmark();
        } else {
            self.to.text(&link.label);
        }
    }

    fn end_picture(&mut self) {
        let Some(link) = self.links.pop() else {
            return;
        };
        let source = link.target.unwrap_or_default();
        match source.as_str() {
            Some(source) if source.starts_with(FILE) => {
                self.picture(source, &link.label, link.width);
            }
            Some(source) if !source.is_empty() => self.picture_link(source, &link.label),
            _ => {}
        }
    }

    fn end_parameter(&mut self, name: &str) {
        let text = self.capture.pop().unwrap_or_default();
        let Some(held) = self.macros.last_mut() else {
            return;
        };
        match name {
            "\n" => held.code = text,
            "labels" | "label" | "cql" => held.label = label_in(&text),
            "language" => held.language = text,
            "colour" | "color" => held.colour = text,
            "title" | "" => held.title = text.trim().to_owned(),
            _ => {}
        }
        if name == "title" && panel_of(&held.name).is_some() {
            let title = held.title.clone();
            self.to.mark(json!({"type": "bold"}));
            self.to.text(&title);
            self.to.paragraph();
            self.to.unmark();
        }
    }

    fn end_macro(&mut self) {
        let Some(done) = self.macros.pop() else {
            return;
        };
        match done.name.as_str() {
            "status" => self.to.inline(status(&done.title, colour_of(&done.colour))),
            "expand" => self.to.expand(&done.title),
            "toc" => self.to.push(json!({"type": "toc", "attrs": {"items": []}})),
            "children" | "pagetree" => self.to.push(child_pages()),
            "tasks-report-macro" if !done.label.is_empty() => {
                self.to.push(app(&label_key("todo", &done.label)));
            }
            "tasks-report-macro" => self.to.push(app("tasks")),
            "blog-posts" => self.to.push(app("posts")),
            "recently-updated" => self.to.push(app("recent")),
            "contentbylabel" if !done.label.is_empty() => {
                self.to.push(app(&label_key("label", &done.label)));
            }
            "anchor" => {}
            name if is_code(name) => self.to.code(&done.language, &done.code),
            name => match panel_of(name) {
                Some(kind) => self.to.panel(kind),
                None => {
                    self.to.paragraph();
                    self.left_out.insert(done.name);
                }
            },
        }
    }

    pub(super) fn macro_end(&mut self, end: End) {
        match end {
            End::Macro => self.end_macro(),
            End::Parameter(name) => self.end_parameter(&name),
            End::TaskState => {
                let state = self.captured();
                self.to.is_task(state == "complete");
            }
            End::Link => self.end_link(),
            End::Picture => self.end_picture(),
            _ => {}
        }
    }
}
