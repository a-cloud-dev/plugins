use deckcraft_engine::Session;
use deckcraft_engine::model::{DiagramNode, Shape};
use office_bridge::together::Merged;
use office_bridge::together::tree::merge_as_by;
use office_bridge::together::weave::merged;
use serde_json::json;

use super::merge::order;
use super::shapes::merge_shapes;
use super::texts::SPECIAL;
use crate::dressed::{SET, partners, texts};

const THEIRS: u32 = 1 << 16;
const MINE: u32 = 1 << 17;

type Named<'a> = Vec<(u32, &'a DiagramNode)>;

fn nodes(shape: &Shape) -> &[DiagramNode] {
    shape.diagram.as_ref().map_or(&[], |one| &one.nodes)
}

fn named<'a>(base: &[DiagramNode], own: &'a [DiagramNode], new: u32) -> Named<'a> {
    let known = partners(&texts(base), &texts(own));
    let name = |at: usize| u32::try_from(at).unwrap_or_default();
    let names = known.into_iter().enumerate();
    let names = names.map(|(at, base)| base.map_or(new + name(at), name));
    names.zip(own).collect()
}

fn one<T: Clone + PartialEq>(base: &T, theirs: &T, mine: &T) -> T {
    if mine == base { theirs } else { mine }.clone()
}

fn merge_text(sides: [&str; 3]) -> String {
    let [base, theirs, mine] = sides.map(|side| side.chars().collect::<Vec<_>>());
    let both = |_: &[char], theirs: &[char], mine: &[char]| [theirs, mine].concat();
    let woven = merged([&base, &theirs, &mine], char::eq, both);
    woven.into_iter().collect()
}

fn merge_node(base: &DiagramNode, theirs: &DiagramNode, mine: &DiagramNode) -> DiagramNode {
    DiagramNode {
        text: merge_text([&base.text, &theirs.text, &mine.text]),
        title: merge_text([&base.title, &theirs.title, &mine.title]),
        level: one(&base.level, &theirs.level, &mine.level),
        picture: one(&base.picture, &theirs.picture, &mine.picture),
        assistant: one(&base.assistant, &theirs.assistant, &mine.assistant),
    }
}

fn merge_nodes([base, theirs, mine]: [&[DiagramNode]; 3]) -> Vec<DiagramNode> {
    let base_named = named(base, base, THEIRS);
    let (theirs, mine) = (named(base, theirs, THEIRS), named(base, mine, MINE));
    let find = |list: &Named, name| {
        list.iter()
            .find(|one| one.0 == name)
            .map(|one| one.1.clone())
    };
    let held = |name| {
        let old = find(&base_named, name);
        match (old, find(&theirs, name), find(&mine, name)) {
            (Some(old), Some(theirs), Some(mine)) => Some(merge_node(&old, &theirs, &mine)),
            (old, theirs, mine) => theirs.or(mine).filter(|one| Some(one) != old.as_ref()),
        }
    };
    let names =
        [&base_named, &theirs, &mine].map(|list| list.iter().map(|one| one.0).collect::<Vec<_>>());
    let line = order(names.each_ref().map(Vec::as_slice), |name| {
        held(name).is_some()
    });
    line.into_iter().filter_map(held).collect()
}

fn is_reshaped(base: &Shape, own: &Shape) -> bool {
    let levels = |shape| nodes(shape).iter().map(|one| one.level).collect::<Vec<_>>();
    let kind = |shape: &Shape| shape.diagram.as_ref().map(|one| one.kind.clone());
    levels(base) != levels(own) || kind(base) != kind(own)
}

fn laid_out(group: &mut Shape) -> Option<()> {
    let mut session = Session::default();
    session.execute("file.new", &json!({})).ok()?;
    let own = group.clone();
    let done = session.edit(|document, selection| {
        if let Some(slide) = document.slides.first_mut() {
            std::sync::Arc::make_mut(slide).shapes = vec![own];
        }
        selection.slide = 0;
        Ok(())
    });
    done.ok()?;
    let params = json!({ "id": group.id.0, "nodes": nodes(group) });
    session.execute(SET, &params).ok()?;
    let fresh = session
        .active()?
        .doc
        .slides
        .first()?
        .shape(group.id)?
        .clone();
    let children = group.children_mut()?;
    let mut drawn = fresh.children().to_vec();
    if drawn.len() < children.len() {
        for (new, own) in drawn.iter_mut().zip(&*children) {
            new.id = own.id;
        }
        *children = drawn;
    } else if drawn.len() == children.len() {
        for (own, new) in children.iter_mut().zip(drawn) {
            own.xfrm = new.xfrm;
        }
    }
    Some(())
}

pub fn merge_diagram([base, theirs, mine]: [&Shape; 3]) -> Merged<Shape> {
    let bare = |shape: &Shape| {
        let mut bare = shape.clone();
        if let Some(children) = bare.children_mut() {
            children.clear();
        }
        if let Some(diagram) = &mut bare.diagram {
            diagram.nodes.clear();
        }
        bare
    };
    let mut out = merge_as_by(&bare(base), &bare(theirs), &bare(mine), SPECIAL)?;
    let sides = [base, theirs, mine];
    if let Some(children) = out.children_mut() {
        *children = merge_shapes(sides.map(Shape::children))?;
    }
    if let Some(diagram) = &mut out.diagram {
        diagram.nodes = merge_nodes(sides.map(nodes));
    }
    if is_reshaped(base, theirs) && is_reshaped(base, mine) {
        laid_out(&mut out);
    }
    Ok(out)
}
