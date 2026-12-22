use crate::model::{DocMark, DocNode, DocumentModel};

fn restore_marks(original: &[DocMark], marks: &mut [DocMark]) {
    for mark in marks {
        let Some(known) = original.iter().find(|m| m.kind == mark.kind) else {
            continue;
        };
        let Some(known_attrs) = &known.attrs else {
            continue;
        };
        let attrs = mark.attrs.get_or_insert_with(Default::default);
        for (key, value) in known_attrs {
            attrs.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
}

fn id_of(node: &DocNode) -> Option<&str> {
    node.attrs.as_ref()?.get("id")?.as_str()
}

fn restore_node(original: &DocNode, node: &mut DocNode) {
    if let Some(known) = &original.attrs {
        let attrs = node.attrs.get_or_insert_with(Default::default);
        for (key, value) in known {
            attrs.entry(key.clone()).or_insert_with(|| value.clone());
        }
    }
    if let (Some(known), Some(marks)) = (&original.marks, &mut node.marks) {
        restore_marks(known, marks);
    }
    let Some(known_children) = &original.content else {
        return;
    };
    let Some(children) = &mut node.content else {
        return;
    };
    for (index, child) in children.iter_mut().enumerate() {
        let by_id =
            id_of(child).and_then(|id| known_children.iter().find(|c| id_of(c) == Some(id)));
        let by_position = known_children
            .get(index)
            .filter(|c| c.kind == child.kind && (id_of(child).is_none() || id_of(c).is_none()));
        if let Some(found) = by_id.or(by_position) {
            restore_node(found, child);
        }
    }
}

pub fn restore_absent(original: &DocumentModel, model: &mut DocumentModel) {
    restore_node(&original.doc, &mut model.doc);
    for header in &mut model.headers {
        if let Some(known) = original.headers.iter().find(|h| h.id == header.id) {
            restore_node(&known.doc, &mut header.doc);
        }
    }
}
