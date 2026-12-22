use crate::xml::{Element, Node};

const FURNITURE: [&str; 5] = ["sldImg", "sldNum", "hdr", "ftr", "dt"];

fn placeholder_kind(shape: &Element) -> Option<&str> {
    shape
        .child("nvSpPr")?
        .child("nvPr")?
        .child("ph")?
        .attr("type")
}

pub fn notes_index(tree: &Element) -> Option<usize> {
    let candidates: Vec<(usize, &Element)> = tree
        .children
        .iter()
        .enumerate()
        .filter_map(|(i, n)| match n {
            Node::Element(e) if e.local_name() == "sp" && e.child("txBody").is_some() => {
                Some((i, e))
            }
            _ => None,
        })
        .collect();
    candidates
        .iter()
        .find(|(_, e)| placeholder_kind(e) == Some("body"))
        .or_else(|| {
            candidates
                .iter()
                .find(|(_, e)| placeholder_kind(e).is_none_or(|k| !FURNITURE.contains(&k)))
        })
        .map(|(i, _)| *i)
}
