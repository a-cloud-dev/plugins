use std::collections::HashMap;

use super::opaque::Opaques;
use super::styles::{Numbering, StyleIndex};
use crate::limits::Limits;
use crate::model::DocNode;
use crate::rels::Rels;
use crate::xml::Element;

pub struct NewMedia {
    pub part: String,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub struct Base {
    pub elements: HashMap<String, Element>,
    pub nodes: HashMap<String, DocNode>,
    pub images: HashMap<String, DocNode>,
}

pub struct Ctx {
    pub rels: Rels,
    pub part: String,
    pub styles: StyleIndex,
    pub numbering: Numbering,
    pub opaques: Opaques,
    pub limits: Limits,
    pub base: Base,
    pub fresh: bool,
    pub new_media: Vec<NewMedia>,
    pub new_lists: Vec<NewList>,
    pub open_list: Option<usize>,
    pub next_num_id: i64,
    pub why: String,
    pub refusals: Vec<(String, String)>,
}

impl Ctx {
    pub fn new(part: &str, rels: Rels, limits: Limits) -> Self {
        Self {
            rels,
            part: part.to_owned(),
            styles: StyleIndex::default(),
            numbering: Numbering::default(),
            opaques: Opaques::default(),
            limits,
            base: Base::default(),
            fresh: false,
            new_media: Vec::new(),
            new_lists: Vec::new(),
            open_list: None,
            next_num_id: 1000,
            why: String::new(),
            refusals: Vec::new(),
        }
    }
}

impl Ctx {
    pub fn base_image(&self, reference: &str) -> Option<crate::model::DocNode> {
        self.base.images.get(reference).cloned()
    }

    pub fn allocate_list(&mut self, wanted: Option<&serde_json::Value>, level: i64) -> i64 {
        let ordered = wanted
            .and_then(|v| v.get("kind"))
            .and_then(serde_json::Value::as_str)
            == Some("ordered");
        let start = wanted
            .and_then(|v| v.get("start"))
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(1)
            .clamp(0, 99_999);
        if let Some(open) = self.open_list.and_then(|index| self.new_lists.get(index))
            && open.ordered == ordered
            && open.start == start
        {
            return open.id;
        }
        self.next_num_id += 1;
        self.new_lists.push(NewList {
            ordered,
            start,
            level,
            id: self.next_num_id,
        });
        self.open_list = Some(self.new_lists.len() - 1);
        self.next_num_id
    }
}

#[derive(Clone, Debug)]
pub struct NewList {
    pub ordered: bool,
    pub start: i64,
    pub level: i64,
    pub id: i64,
}

pub struct Saved {
    part: String,
    rels: Rels,
}

impl Ctx {
    pub fn enter(
        &mut self,
        package: &mut crate::package::Package,
        part: &str,
    ) -> crate::error::Result<Saved> {
        let rels = Rels::read(package, part, &self.limits)?;
        Ok(Saved {
            part: std::mem::replace(&mut self.part, part.to_owned()),
            rels: std::mem::replace(&mut self.rels, rels),
        })
    }

    pub fn leave(
        &mut self,
        package: &mut crate::package::Package,
        saved: Saved,
    ) -> crate::error::Result<()> {
        self.rels.store(package, &self.part)?;
        self.part = saved.part;
        self.rels = saved.rels;
        Ok(())
    }
}
