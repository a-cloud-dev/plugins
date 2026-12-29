use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use deckcraft_engine::model::text::{Paragraph, Run, RunProps};
use deckcraft_engine::model::{DiagramNode, Geom, Presentation, Shape, ShapeId};
use serde_json::{Value, json};

use crate::Editor;
use crate::points::{Shown, shown};

pub const SET: &str = "smartArt.setNodes";
const PAINTS: [&str; 2] = ["smartArt.style", "smartArt.colors"];
const REDRAWS: [&str; 9] = [
    SET,
    "smartArt.addNode",
    "smartArt.removeNode",
    "smartArt.promote",
    "smartArt.demote",
    "smartArt.layout",
    "smartArt.picture",
    PAINTS[0],
    PAINTS[1],
];
const APART: f64 = 0.5;
const NEAR_POINTS: f64 = 0.05;
const ROUNDED: f64 = 0.001;

type Key = (Option<usize>, usize);

pub fn partners(old: &[&str], new: &[&str]) -> Vec<Option<usize>> {
    let short = old.len().min(new.len());
    let head = (0..short).take_while(|at| old[*at] == new[*at]).count();
    let ends = old.iter().rev().zip(new.iter().rev());
    let tail = ends.take(short - head).take_while(|(a, b)| a == b).count();
    let mut free: Vec<bool> = vec![true; old.len()];
    let mut found: Vec<Option<usize>> = (0..new.len())
        .map(|at| match at {
            _ if at < head => Some(at),
            _ if at + tail >= new.len() => Some(at + old.len() - new.len()),
            _ => None,
        })
        .collect();
    found.iter().flatten().for_each(|at| free[*at] = false);
    for (at, own) in found
        .iter_mut()
        .enumerate()
        .filter(|(_, own)| own.is_none())
    {
        *own = (0..old.len()).find(|one| free[*one] && old[*one] == new[at]);
        own.iter().for_each(|one| free[*one] = false);
    }
    let mut next = 0;
    for own in &mut found {
        if own.is_none() && free.get(next).copied().unwrap_or_default() {
            free[next] = false;
            *own = Some(next);
        }
        next = own.map_or(next, |one| one + 1);
    }
    found
}

pub fn texts(nodes: &[DiagramNode]) -> Vec<&str> {
    nodes.iter().map(|one| one.text.as_str()).collect()
}

struct Drawing<'a> {
    children: &'a [Shape],
    shown: Shown,
    keys: Vec<Key>,
}

impl<'a> Drawing<'a> {
    fn of(shape: &'a Shape) -> Option<Self> {
        let shown = shown(shape.diagram.as_ref()?, shape.children());
        let mut last = (None, 0);
        let keys = shown
            .iter()
            .map(|own| {
                last = own
                    .first()
                    .map_or((last.0, last.1 + 1), |first| (Some(*first), 0));
                last
            })
            .collect();
        Some(Self {
            children: shape.children(),
            shown,
            keys,
        })
    }

    fn places(&self) -> HashMap<Key, usize> {
        let places = self.keys.iter().enumerate();
        places.map(|(at, key)| (*key, at)).collect()
    }

    fn paragraph(&self, at: usize, node: usize) -> Option<&Paragraph> {
        let row = self.shown[at].iter().position(|one| *one == node)?;
        self.children[at].text.as_ref()?.paragraphs.get(row)
    }

    fn usual_sizes(&self) -> HashMap<bool, Option<f64>> {
        let mut counted: Vec<(bool, Option<f64>, usize)> = Vec::new();
        let texts = self.children.iter().filter_map(|one| one.text.as_ref());
        for paragraph in texts.flat_map(|text| &text.paragraphs) {
            let Some(size) = paragraph.runs.first().map(|run| run.props.size) else {
                continue;
            };
            let is_sub = paragraph.props.bullet.is_some();
            let known = counted
                .iter_mut()
                .find(|one| (one.0, one.1) == (is_sub, size));
            match known {
                Some(one) => one.2 += 1,
                None => counted.push((is_sub, size, 1)),
            }
        }
        counted.sort_by_key(|one| one.2);
        counted.into_iter().map(|one| (one.0, one.1)).collect()
    }
}

fn near(a: &Shape, b: &Shape) -> bool {
    a.xfrm.zip(b.xfrm).is_some_and(|(a, b)| {
        let apart = [a.x - b.x, a.y - b.y, a.w - b.w, a.h - b.h, a.rot - b.rot];
        apart.iter().all(|by| by.abs() < APART)
    })
}

fn same_form(a: &Geom, b: &Geom) -> bool {
    match (a, b) {
        (
            Geom::Preset { name, adj },
            Geom::Preset {
                name: other,
                adj: by,
            },
        ) => {
            let near = |(a, b): (&f64, &f64)| (a - b).abs() <= ROUNDED * (1.0 + b.abs());
            name == other && adj.len() == by.len() && adj.iter().zip(by).all(near)
        }
        (Geom::Custom { .. }, Geom::Custom { .. }) => true,
        _ => false,
    }
}

fn carry<T: Clone + PartialEq>(old: &T, base: &T, new: &mut T) {
    if old != base {
        new.clone_from(old);
    }
}

fn letters(old: &RunProps, base: &RunProps, new: &mut RunProps) {
    carry(&old.font, &base.font, &mut new.font);
    carry(&old.bold, &base.bold, &mut new.bold);
    carry(&old.italic, &base.italic, &mut new.italic);
    carry(&old.underline, &base.underline, &mut new.underline);
    carry(&old.strike, &base.strike, &mut new.strike);
    carry(&old.fill, &base.fill, &mut new.fill);
    carry(&old.highlight, &base.highlight, &mut new.highlight);
    carry(&old.caps, &base.caps, &mut new.caps);
    carry(&old.spacing, &base.spacing, &mut new.spacing);
    carry(&old.baseline, &base.baseline, &mut new.baseline);
    carry(&old.link, &base.link, &mut new.link);
}

fn sizes_near(a: Option<f64>, b: Option<f64>) -> bool {
    a.zip(b)
        .map_or(a == b, |(a, b)| (a - b).abs() < NEAR_POINTS)
}

fn write(old: &Paragraph, base: &Paragraph, usual: Option<f64>, new: &mut Paragraph) {
    carry(&old.props.align, &base.props.align, &mut new.props.align);
    let (Some(plain), Some(own)) = (base.runs.first(), new.runs.first().cloned()) else {
        return;
    };
    let dressed = |run: &Run, text: &Run| {
        let mut made = Run {
            props: own.props.clone(),
            ..text.clone()
        };
        letters(&run.props, &plain.props, &mut made.props);
        if !sizes_near(run.props.size, usual) && !sizes_near(run.props.size, plain.props.size) {
            made.props.size = run.props.size;
        }
        made
    };
    if old.text() == new.text() {
        new.runs = old.runs.iter().map(|run| dressed(run, run)).collect();
    } else if let Some(run) = old.runs.iter().max_by_key(|run| run.char_len()) {
        new.runs = new.runs.iter().map(|text| dressed(run, text)).collect();
    }
}

fn place(old: &Shape, base: &Shape, new: &mut Shape) {
    if !same_form(&old.geom, &base.geom) {
        new.geom = old.geom.clone();
    }
    let (Some(old_at), Some(base_at), Some(at)) = (old.xfrm, base.xfrm, new.xfrm.as_mut()) else {
        return;
    };
    if near(old, base) {
        return;
    }
    let grown = |old: f64, base: f64| if base > 0.0 { old / base } else { 1.0 };
    at.x += old_at.x - base_at.x;
    at.y += old_at.y - base_at.y;
    at.w *= grown(old_at.w, base_at.w);
    at.h *= grown(old_at.h, base_at.h);
    at.rot += old_at.rot - base_at.rot;
}

fn dress(id: &str, is_reset: bool, old: &Shape, base: &Shape, new: &Shape) -> Option<Vec<Shape>> {
    let was = texts(&old.diagram.as_ref()?.nodes);
    let now = texts(&new.diagram.as_ref()?.nodes);
    let (worn, plain) = (Drawing::of(old)?, Drawing::of(base)?);
    let fresh = Drawing::of(new)?;
    let is_ours = worn.shown == plain.shown
        && worn
            .children
            .iter()
            .zip(plain.children)
            .any(|(a, b)| near(a, b));
    let is_laid_out_alike = is_ours && old.diagram.as_ref()?.kind == new.diagram.as_ref()?.kind;
    let partners = partners(&was, &now);
    let (worn_at, plain_at, usual) = (worn.places(), plain.places(), worn.usual_sizes());
    let mut made = fresh.children.to_vec();
    for (at, shape) in made.iter_mut().enumerate() {
        let (node, off) = fresh.keys[at];
        if off > 0 && !is_laid_out_alike {
            continue;
        }
        let node = match node {
            Some(node) => match partners[node] {
                None => continue,
                partner => partner,
            },
            None => None,
        };
        let Some((from, bare)) = worn_at.get(&(node, off)).zip(plain_at.get(&(node, off))) else {
            continue;
        };
        let (from_shape, bare_shape) = (&worn.children[*from], &plain.children[*bare]);
        shape.id = from_shape.id;
        if is_reset {
            continue;
        }
        if is_ours || !PAINTS.contains(&id) {
            carry(&from_shape.fill, &bare_shape.fill, &mut shape.fill);
            carry(&from_shape.line, &bare_shape.line, &mut shape.line);
            carry(&from_shape.effects, &bare_shape.effects, &mut shape.effects);
        }
        if is_laid_out_alike {
            place(from_shape, bare_shape, shape);
        }
        let rows = shape.text.iter_mut().flat_map(|text| &mut text.paragraphs);
        for (paragraph, own) in rows.zip(&fresh.shown[at]) {
            let Some(node) = partners[*own] else { continue };
            let held = worn
                .paragraph(*from, node)
                .zip(plain.paragraph(*bare, node));
            if let Some((old, base)) = held {
                let is_sub = old.props.bullet.is_some();
                write(old, base, usual.get(&is_sub).copied().flatten(), paragraph);
            }
        }
    }
    Some(made)
}

impl Editor {
    fn diagram(&self, id: ShapeId, document: &Presentation) -> Option<Shape> {
        let slide = document.slides.get(self.state()?.selection.slide)?;
        slide.shape(id).filter(|one| one.diagram.is_some()).cloned()
    }

    pub(crate) fn complete<'a>(&self, id: &str, params: &'a Value) -> Cow<'a, Value> {
        let known = || {
            let state = self.state()?;
            let given = params["id"].as_u64().and_then(|id| u32::try_from(id).ok());
            let chosen = given
                .map(ShapeId)
                .or(state.selection.shapes.first().copied())?;
            let shapes = &state.doc.slides.get(state.selection.slide)?.shapes;
            let holds = |shape: &&Shape| {
                let inside = || shape.children().iter().any(|one| one.id == chosen);
                shape.diagram.is_some() && (shape.id == chosen || inside())
            };
            shapes.iter().find(holds)?.diagram.clone()
        };
        let Some(given) = params["nodes"].as_array().filter(|_| id == SET) else {
            return Cow::Borrowed(params);
        };
        let Some(diagram) = known() else {
            return Cow::Borrowed(params);
        };
        let was = texts(&diagram.nodes);
        let text = |node: &'a Value| node["text"].as_str().unwrap_or_default();
        let now: Vec<&str> = given.iter().map(text).collect();
        let merged = given
            .iter()
            .zip(partners(&was, &now))
            .map(|(node, partner)| {
                let mut full = partner.map_or_else(|| json!({}), |at| json!(diagram.nodes[at]));
                for (key, value) in node.as_object().into_iter().flatten() {
                    full[key] = value.clone();
                }
                full
            });
        let mut params = params.clone();
        params["nodes"] = merged.collect();
        Cow::Owned(params)
    }

    pub(crate) fn stood(&self, id: &str) -> Option<(Vec<DiagramNode>, usize)> {
        let (group, point) = self.standing().filter(|_| REDRAWS.contains(&id))?;
        Some((group.diagram.as_ref()?.nodes.clone(), point?))
    }

    pub(crate) fn stays_there(
        &mut self,
        stood: Option<(Vec<DiagramNode>, usize)>,
        done: &Value,
    ) -> Option<()> {
        let (was, point) = stood?;
        let now = &self.standing()?.0.diagram.as_ref()?.nodes;
        let kept = || {
            let partners = partners(&texts(&was), &texts(now));
            partners.iter().position(|one| *one == Some(point))
        };
        let made = done["index"]
            .as_u64()
            .and_then(|at| usize::try_from(at).ok());
        self.stand(made.or_else(kept)?)
    }

    pub(crate) fn stays_dressed(
        &mut self,
        id: &str,
        params: &Value,
        before: Option<&Arc<Presentation>>,
    ) -> Option<()> {
        if !REDRAWS.contains(&id) {
            return None;
        }
        let before = before?;
        let state = self.state()?;
        let group = *state.selection.shapes.first()?;
        let new = self.diagram(group, &state.doc)?;
        let old = self.diagram(group, before)?;
        let nodes = json!({ "id": group.0, "nodes": old.diagram.as_ref()?.nodes });
        let base = self.kept(|editor| {
            editor.session.active_mut()?.doc = before.clone();
            editor.session.execute(SET, &nodes).ok()?;
            editor.diagram(group, &editor.state()?.doc)
        })?;
        let made = dress(id, params["reset"] == json!(true), &old, &base, &new)
            .filter(|made| made != new.children())?;
        let state = self.session.active_mut()?;
        let at = state.selection.slide;
        let slide = Arc::make_mut(Arc::make_mut(&mut state.doc).slides.get_mut(at)?);
        *slide.shape_mut(group)?.children_mut()? = made;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::partners;

    #[test]
    fn a_point_finds_the_one_it_was() {
        let was = ["a", "b", "c"];
        assert_eq!(
            partners(&was, &["n", "a", "b", "c"]),
            [None, Some(0), Some(1), Some(2)]
        );
        assert_eq!(
            partners(&was, &["b", "a", "c"]),
            [Some(1), Some(0), Some(2)]
        );
        assert_eq!(
            partners(&was, &["n", "a", "b", "d"]),
            [None, Some(0), Some(1), Some(2)]
        );
        assert_eq!(partners(&was, &["c"]), [Some(2)]);
        assert_eq!(
            partners(&["t", "t"], &["n", "t", "t"]),
            [None, Some(0), Some(1)]
        );
    }
}
