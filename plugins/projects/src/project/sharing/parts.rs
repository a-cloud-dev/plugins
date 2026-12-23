use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;

use crate::fail;
use crate::tables::{CustomField, Issue, IssueType, IssueValue, Status};
use crate::tables::{NewCustomField, NewIssueType, NewStatus};

pub type Pairs = HashMap<i64, i64>;

pub fn same(left: &str, right: &str) -> bool {
    left.to_lowercase() == right.to_lowercase()
}

pub fn translated(names: &[String], fields: &Pairs) -> Vec<String> {
    let own = |name: &String| match name.strip_prefix("field:") {
        Some(id) => {
            let id: i64 = id.parse().ok()?;
            fields.get(&id).map(|own| format!("field:{own}"))
        }
        None => Some(name.clone()),
    };
    names.iter().filter_map(own).collect()
}

pub trait Part: Sized {
    fn all_of(project: i64) -> Result<Vec<Self>>;
    fn number(&self) -> i64;
    fn origin(&mut self) -> &mut Option<i64>;
    fn name(&mut self) -> &mut String;
    fn is_like(&self, other: &Self) -> bool;
    fn is_used(&self) -> Result<bool>;
    fn take(&mut self, from: &Self, fields: &Pairs);
    fn make(project: i64, from: &Self, fields: &Pairs) -> Result<Self>;
    fn store(self) -> Result<Self>;
    fn erase(self) -> Result<()>;
}

fn layout_of(kind: &IssueType, fields: &Pairs) -> Option<Json<crate::project::layout::Layout>> {
    kind.layout.as_ref().map(|Json(layout)| {
        let mut layout = layout.clone();
        layout.needs = translated(&layout.needs, fields);
        layout.hidden = translated(&layout.hidden, fields);
        layout.start.values = layout
            .start
            .values
            .into_iter()
            .filter_map(|(id, value)| Some((fields.get(&id.parse().ok()?)?.to_string(), value)))
            .collect();
        Json(layout)
    })
}

impl Part for IssueType {
    fn all_of(project: i64) -> Result<Vec<Self>> {
        crate::project::config::types(project)
    }

    fn number(&self) -> i64 {
        self.id.get()
    }

    fn origin(&mut self) -> &mut Option<i64> {
        &mut self.origin_id
    }

    fn name(&mut self) -> &mut String {
        &mut self.name
    }

    fn is_like(&self, other: &Self) -> bool {
        self.level == other.level && same(&self.name, &other.name)
    }

    fn is_used(&self) -> Result<bool> {
        let held = Issue::query().filter(Issue::TYPE_ID.eq(self.id.get()));
        Ok(held.count()? > 0)
    }

    fn take(&mut self, from: &Self, fields: &Pairs) {
        self.icon.clone_from(&from.icon);
        self.color.clone_from(&from.color);
        self.position = from.position;
        self.layout = layout_of(from, fields);
    }

    fn make(project: i64, from: &Self, fields: &Pairs) -> Result<Self> {
        Self::insert(NewIssueType {
            project_id: project,
            name: from.name.clone(),
            icon: from.icon.clone(),
            color: from.color.clone(),
            level: from.level,
            position: from.position,
            layout: layout_of(from, fields),
            origin_id: Some(from.id.get()),
        })
    }

    fn store(self) -> Result<Self> {
        self.update()
    }

    fn erase(self) -> Result<()> {
        Self::delete(self.id)
    }
}

impl Part for Status {
    fn all_of(project: i64) -> Result<Vec<Self>> {
        Self::query()
            .filter(Self::PROJECT_ID.eq(project))
            .order_by("position")
            .order_by("id")
            .all()
    }

    fn number(&self) -> i64 {
        self.id.get()
    }

    fn origin(&mut self) -> &mut Option<i64> {
        &mut self.origin_id
    }

    fn name(&mut self) -> &mut String {
        &mut self.name
    }

    fn is_like(&self, other: &Self) -> bool {
        same(&self.name, &other.name)
    }

    fn is_used(&self) -> Result<bool> {
        let held = Issue::query().filter(Issue::STATUS_ID.eq(self.id.get()));
        Ok(held.count()? > 0)
    }

    fn take(&mut self, from: &Self, _: &Pairs) {
        self.category.clone_from(&from.category);
        self.position = from.position;
    }

    fn make(project: i64, from: &Self, _: &Pairs) -> Result<Self> {
        Self::insert(NewStatus {
            project_id: project,
            name: from.name.clone(),
            category: from.category.clone(),
            position: from.position,
            origin_id: Some(from.id.get()),
        })
    }

    fn store(self) -> Result<Self> {
        self.update()
    }

    fn erase(self) -> Result<()> {
        Self::delete(self.id)
    }
}

impl Part for CustomField {
    fn all_of(project: i64) -> Result<Vec<Self>> {
        Self::query()
            .filter(Self::PROJECT_ID.eq(project))
            .order_by("id")
            .all()
    }

    fn number(&self) -> i64 {
        self.id.get()
    }

    fn origin(&mut self) -> &mut Option<i64> {
        &mut self.origin_id
    }

    fn name(&mut self) -> &mut String {
        &mut self.name
    }

    fn is_like(&self, other: &Self) -> bool {
        self.kind == other.kind && same(&self.name, &other.name)
    }

    fn is_used(&self) -> Result<bool> {
        let held = IssueValue::query().filter(IssueValue::FIELD_ID.eq(self.id.get()));
        Ok(held.count()? > 0)
    }

    fn take(&mut self, from: &Self, _: &Pairs) {
        self.options = Json(from.options.0.clone());
    }

    fn make(project: i64, from: &Self, _: &Pairs) -> Result<Self> {
        Self::insert(NewCustomField {
            project_id: project,
            name: from.name.clone(),
            kind: from.kind.clone(),
            options: Json(from.options.0.clone()),
            origin_id: Some(from.id.get()),
        })
    }

    fn store(self) -> Result<Self> {
        self.update()
    }

    fn erase(self) -> Result<()> {
        Self::delete(self.id)
    }
}

pub fn forget<T: Part>(project: i64) -> Result<()> {
    for mut part in T::all_of(project)? {
        if part.origin().take().is_some() {
            part.store()?;
        }
    }
    Ok(())
}

fn paired<T: Part>(own: Vec<T>, wanted: &[T]) -> (HashMap<i64, T>, Vec<T>) {
    let mut kept = HashMap::new();
    let mut rest = Vec::new();
    for mut part in own {
        let origin = *part.origin();
        let found = wanted.iter().find(|like| match origin {
            Some(id) => like.number() == id,
            None => part.is_like(like),
        });
        match found.map(Part::number) {
            Some(id) if !kept.contains_key(&id) => {
                kept.insert(id, part);
            }
            _ => rest.push(part),
        }
    }
    (kept, rest)
}

fn drop_unused<T: Part>(rest: Vec<T>) -> Result<()> {
    for mut part in rest {
        if part.is_used()? {
            let name = part.name().clone();
            return Err(fail::invalid(
                &format!("Issues still use {name}, here or in a project with the same settings."),
                &format!(
                    "{name} wird noch von Vorgängen benutzt, hier oder in einem Projekt mit denselben Einstellungen."
                ),
            ));
        }
        part.erase()?;
    }
    Ok(())
}

fn stand_aside<T: Part>(kept: HashMap<i64, T>, wanted: &mut [T]) -> Result<HashMap<i64, T>> {
    let mut free = HashMap::new();
    for (id, mut part) in kept {
        let name = wanted.iter_mut().find(|like| like.number() == id);
        let name = name.map(|like| like.name().clone());
        if name.as_ref() != Some(part.name()) {
            *part.name() = format!("~{}", part.number());
            part = part.store()?;
        }
        free.insert(id, part);
    }
    Ok(free)
}

pub fn take<T: Part>(
    source: i64,
    project: i64,
    fields: &Pairs,
) -> Result<(Pairs, Vec<(i64, i64)>)> {
    let mut wanted = T::all_of(source)?;
    let (kept, rest) = paired(T::all_of(project)?, &wanted);
    drop_unused(rest)?;
    let mut kept = stand_aside(kept, &mut wanted)?;
    let mut pairs = Pairs::new();
    let mut fresh = Vec::new();
    for mut like in wanted {
        let origin = like.number();
        let own = match kept.remove(&origin) {
            Some(mut own) => {
                *own.origin() = Some(origin);
                own.name().clone_from(like.name());
                own.take(&like, fields);
                own.store()?
            }
            None => {
                let own = T::make(project, &like, fields)?;
                fresh.push((origin, own.number()));
                own
            }
        };
        pairs.insert(origin, own.number());
    }
    Ok((pairs, fresh))
}
