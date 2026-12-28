use std::sync::Arc;

use deckcraft_engine::cmd::smartart::preview;
use deckcraft_engine::model::{Diagram, DiagramNode, Presentation, Shape, Slide};

use crate::Editor;
use crate::typing::Typed;

const BREAK: &str = "\u{b}";
const MARK: char = '\u{e000}';

pub type Shown = Vec<Vec<usize>>;

pub fn lines(shape: &Shape) -> Vec<String> {
    let paragraphs = shape.text.iter().flat_map(|text| &text.paragraphs);
    paragraphs.map(|one| one.text()).collect()
}

fn says(shape: &Shape, nodes: &[DiagramNode], shown: &[usize]) -> bool {
    let texts: Vec<&str> = shown.iter().map(|at| nodes[*at].text.as_str()).collect();
    lines(shape).join(BREAK) == texts.join(BREAK)
}

fn as_laid_out(diagram: &Diagram, children: &[Shape]) -> Option<Shown> {
    let marked = |(at, node): (usize, &DiagramNode)| DiagramNode {
        text: format!("{MARK}{at}"),
        ..node.clone()
    };
    let marked: Vec<_> = diagram.nodes.iter().enumerate().map(marked).collect();
    let drawn = preview(
        &diagram.kind,
        &diagram.style,
        &diagram.colors,
        Some(&marked),
    );
    let read = |line: String| line.strip_prefix(MARK)?.parse().ok();
    let shown: Shown = drawn
        .children()
        .iter()
        .map(|shape| lines(shape).into_iter().filter_map(read).collect())
        .collect();
    let same = shown.len() == children.len()
        && shown
            .iter()
            .zip(children)
            .all(|(shown, shape)| shown.is_empty() || says(shape, &diagram.nodes, shown));
    same.then_some(shown)
}

fn as_worded(diagram: &Diagram, children: &[Shape]) -> Shown {
    let nodes = &diagram.nodes;
    let mut free: Vec<usize> = (0..nodes.len()).collect();
    let mut found = |shape: &Shape| {
        let runs =
            (1..=free.len()).flat_map(|long| (0..=free.len() - long).map(move |at| at..at + long));
        let run = runs
            .into_iter()
            .find(|run| says(shape, nodes, &free[run.clone()]))
            .filter(|_| lines(shape).iter().any(|line| !line.is_empty()));
        run.map_or_else(Vec::new, |run| free.drain(run).collect())
    };
    children.iter().map(&mut found).collect()
}

pub fn shown(diagram: &Diagram, children: &[Shape]) -> Shown {
    as_laid_out(diagram, children).unwrap_or_else(|| as_worded(diagram, children))
}

fn height(node: &DiagramNode) -> usize {
    node.text.split(BREAK).count()
}

fn rewritten(nodes: &[&DiagramNode], lines: &[String]) -> Vec<DiagramNode> {
    let holds = |node: &DiagramNode, lines: &[String]| node.text == lines.join(BREAK);
    let (mut from, mut start) = (0, 0);
    while let Some(node) = nodes.get(from) {
        let next = start + height(node);
        if next > lines.len() || !holds(node, &lines[start..next]) {
            break;
        }
        (from, start) = (from + 1, next);
    }
    let (mut to, mut end) = (nodes.len(), lines.len());
    while to > from {
        let next = end.saturating_sub(height(nodes[to - 1]));
        if next < start || !holds(nodes[to - 1], &lines[next..end]) {
            break;
        }
        (to, end) = (to - 1, next);
    }
    let mut out: Vec<DiagramNode> = nodes[..from].iter().map(|one| (*one).clone()).collect();
    let mut middle = nodes[from..to].iter().peekable();
    while let Some(node) = middle.next() {
        let left = end - start;
        let own = match middle.peek() {
            None if node.level == 0 => left,
            _ => height(node).min(left),
        };
        if own == 0 && !out.is_empty() {
            continue;
        }
        let text = lines[start..start + own].join(BREAK);
        out.push(DiagramNode {
            text,
            ..(*node).clone()
        });
        start += own;
    }
    for line in &lines[start..end] {
        match out.last_mut() {
            Some(last) if last.level == 0 => last.text = [&last.text, line.as_str()].join(BREAK),
            Some(last) => {
                let level = last.level;
                out.push(DiagramNode {
                    text: line.clone(),
                    level,
                    ..Default::default()
                });
            }
            None => {}
        }
    }
    out.extend(nodes[to..].iter().map(|one| (*one).clone()));
    out
}

fn brought(old: &Shape, new: &Shape) -> Option<Vec<DiagramNode>> {
    let (before, after) = (old.diagram.as_ref()?, new.diagram.as_ref()?);
    if before.nodes != after.nodes {
        return None;
    }
    let same = |shape: &Shape| {
        let found = new.children().iter().find(|one| one.id == shape.id)?;
        (found.text != shape.text).then(|| lines(found))
    };
    let changed: Vec<_> = old.children().iter().map(same).collect();
    if changed.iter().all(Option::is_none) {
        return None;
    }
    let shown =
        as_laid_out(before, old.children()).unwrap_or_else(|| as_worded(before, old.children()));
    let mut nodes: Vec<Vec<DiagramNode>> =
        before.nodes.iter().map(|one| vec![one.clone()]).collect();
    for (own, lines) in shown.iter().zip(changed) {
        let (Some(lines), Some(first)) = (lines, own.first()) else {
            continue;
        };
        let held: Vec<&DiagramNode> = own.iter().map(|at| &before.nodes[*at]).collect();
        let made = rewritten(&held, &lines);
        own.iter().for_each(|at| nodes[*at].clear());
        nodes[*first] = made;
    }
    Some(nodes.concat()).filter(|nodes| *nodes != before.nodes)
}

fn follow(old: &Slide, new: &mut Arc<Slide>) {
    let drawn = |shape: &&Shape| shape.diagram.is_some();
    let found: Vec<_> = old
        .shapes
        .iter()
        .filter(drawn)
        .filter_map(|old| {
            let shape = new.shapes.iter().find(|one| one.id == old.id)?;
            Some((old.id, brought(old, shape)?))
        })
        .collect();
    for (id, nodes) in found {
        let slide = Arc::make_mut(new);
        let shape = slide.shapes.iter_mut().find(|one| one.id == id);
        if let Some(diagram) = shape.and_then(|shape| shape.diagram.as_mut()) {
            diagram.nodes = nodes;
        }
    }
}

impl Editor {
    pub(crate) fn standing(&self) -> Option<(&Shape, Option<usize>)> {
        let state = self.state()?;
        let chosen = *state.selection.shapes.first()?;
        let shapes = &state.doc.slides.get(state.selection.slide)?.shapes;
        let mut groups = shapes.iter().filter(|shape| shape.diagram.is_some());
        groups.find_map(|group| {
            if group.id == chosen {
                return Some((group, None));
            }
            let at = group.children().iter().position(|one| one.id == chosen)?;
            let row = state.selection.text.as_ref().map_or(0, |text| text.caret.0);
            let shown = shown(group.diagram.as_ref()?, group.children()).swap_remove(at);
            Some((group, shown.get(row).or(shown.first()).copied()))
        })
    }

    pub(crate) fn stand(&mut self, node: usize) -> Option<()> {
        let (group, _) = self.standing()?;
        let shown = shown(group.diagram.as_ref()?, group.children());
        let at = shown.iter().position(|own| own.contains(&node))?;
        let id = group.children()[at].id;
        self.session.active_mut()?.selection.shapes = vec![id];
        Some(())
    }

    pub(crate) fn points_follow(&mut self, before: Option<&Arc<Presentation>>) {
        let typing = self.is_typing();
        let Some((before, state)) = before.zip(self.session.active_mut()) else {
            return;
        };
        let after = &state.doc;
        if Arc::ptr_eq(before, after) || before.slides.len() != after.slides.len() {
            return;
        }
        let slides = before.slides.iter().zip(&after.slides).enumerate();
        let apart = slides.filter(|(_, (old, new))| !Arc::ptr_eq(old, new));
        let moved: Vec<_> = apart
            .filter_map(|(at, (old, new))| {
                let mut slide = new.clone();
                follow(old, &mut slide);
                (!Arc::ptr_eq(&slide, new)).then_some((at, slide))
            })
            .collect();
        if moved.is_empty() {
            return;
        }
        let document = Arc::make_mut(&mut state.doc);
        for (at, slide) in moved {
            document.slides[at] = slide;
        }
        if typing {
            self.typed = Some(Typed::now(state));
        }
    }
}
