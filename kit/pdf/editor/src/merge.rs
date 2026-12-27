use crate::desk::Desk;
use crate::steps::{Base, Step, Steps, What};
use pdf_pages::drawn;
use pdfcraft_cos::{Document, ObjRef};
use pdfcraft_model::Page;
use serde_json::{Value, json};
use std::sync::Arc;

const CLASH: &str = "clash";
const ANYWHERE: [&str; 4] = ["about", "attach", "takeIn", "cleanAll"];

struct Sheets {
    pages: Vec<ObjRef>,
    contents: Vec<Option<Vec<u8>>>,
}

impl Sheets {
    fn of(bytes: &Arc<Vec<u8>>, is_grown: bool) -> Result<Self, String> {
        let document = Document::open(bytes.clone()).map_err(|_| CLASH)?;
        let pages = pdfcraft_model::pages(&document);
        let read = |page: &Page| Some(drawn(&document, &page.dict)?.data().to_vec());
        Ok(Self {
            contents: match is_grown {
                true => Vec::new(),
                false => pages.iter().map(read).collect(),
            },
            pages: pages.iter().map(|page| page.obj).collect(),
        })
    }

    fn only(&self, content: &[u8]) -> Option<usize> {
        let is_it = |held: &Option<Vec<u8>>| held.as_deref() == Some(content);
        let at = self.contents.iter().position(is_it)?;
        let is_only = !self.contents[at + 1..].iter().any(is_it);
        is_only.then_some(at)
    }
}

struct Moved {
    old: Sheets,
    new: Sheets,
    is_grown: bool,
}

impl Moved {
    fn to(&self, page: usize) -> Option<usize> {
        if self.is_grown {
            let held = self.old.pages.get(page)?;
            return self.new.pages.iter().position(|sheet| sheet == held);
        }
        let content = self.old.contents.get(page)?.as_deref()?;
        self.old.only(content)?;
        self.new.only(content)
    }

    fn is_same(&self) -> bool {
        match self.is_grown {
            true => self.old.pages == self.new.pages,
            false => self.old.contents == self.new.contents,
        }
    }
}

fn renumbered(order: &mut Value, to: &impl Fn(usize) -> Option<usize>) -> Option<()> {
    match order {
        Value::Object(parts) => {
            for (key, part) in parts {
                let is_page = key == "page" && part.is_u64();
                let is_pages = key == "pages" && part[0].is_u64();
                if is_page {
                    *part = json!(to(part.as_u64()? as usize)?);
                } else if is_pages {
                    for one in part.as_array_mut()? {
                        *one = json!(to(one.as_u64()? as usize)?);
                    }
                } else {
                    renumbered(part, to)?;
                }
            }
        }
        Value::Array(parts) => {
            for part in parts {
                renumbered(part, to)?;
            }
        }
        _ => {}
    }
    Some(())
}

fn fits(step: &Step, is_same: bool, are_bookmarks_same: bool) -> bool {
    let What::Order(order, _) = &step.what else {
        return true;
    };
    match order["on"].as_str().unwrap_or_default() {
        "sheet" => is_same || order["do"] == "turn",
        "file" => {
            let what = order["do"].as_str().unwrap_or_default();
            ANYWHERE.contains(&what) || (is_same && are_bookmarks_same)
        }
        "access" => order["figure"].is_null(),
        _ => true,
    }
}

impl Desk {
    pub(crate) fn base_now(&self) -> Result<Base, String> {
        Ok(Base {
            bytes: self.document()?.display.clone(),
            bookmarks: self.view()?["bookmarks"].clone(),
        })
    }

    fn arrived(&mut self, stamp: u64, newer: Result<Self, String>) -> Result<Value, String> {
        self.kept(stamp);
        if let Ok(newer) = newer {
            self.steps.base = newer.steps.base;
        }
        Ok(json!({ "changed": true, "redraw": [], "notices": [], "view": self.view()? }))
    }

    pub fn merge(&mut self, bytes: Vec<u8>) -> Result<Value, String> {
        let own = self.sent_as(&bytes);
        let is_grown = bytes.starts_with(&self.origin);
        let password = self.password.clone();
        let person = self.person.clone();
        let newer = Self::open(&self.name, bytes, password.as_deref(), &person);
        if let Some(stamp) = own {
            return self.arrived(stamp, newer);
        }
        let mut newer = newer.map_err(|_| CLASH.to_string())?;
        if self.steps.is_torn() {
            return Err(CLASH.into());
        }
        let moved = Moved {
            old: Sheets::of(&self.steps.base.bytes, is_grown)?,
            new: Sheets::of(&newer.steps.base.bytes, is_grown)?,
            is_grown,
        };
        if is_grown {
            newer.origin.clone_from(&self.origin);
        }
        newer.repeat(&self.steps, &moved)?;
        *self = newer;
        Ok(json!({ "changed": true, "redraw": null, "notices": [], "view": self.view()? }))
    }

    fn repeat(&mut self, steps: &Steps, moved: &Moved) -> Result<(), String> {
        let is_same = moved.is_same();
        let are_bookmarks_same = self.steps.base.bookmarks == steps.base.bookmarks;
        let to = |page: usize| if is_same { Some(page) } else { moved.to(page) };
        for step in &steps.done {
            if !fits(step, is_same, are_bookmarks_same) {
                return Err(CLASH.into());
            }
            let What::Order(order, payload) = &step.what else {
                self.prepare().map_err(|_| CLASH.to_string())?;
                continue;
            };
            let mut order = order.clone();
            renumbered(&mut order, &to).ok_or(CLASH)?;
            if let Some(aim) = &step.aim {
                self.aimed(&mut order, aim)?;
            }
            let payload = payload.as_ref().map(|held| held.to_vec());
            self.act(&order.to_string(), payload)
                .map_err(|_| CLASH.to_string())?;
        }
        Ok(())
    }
}
