const LOCAL_PREFIXES: &[&str] = &[
    "caret.",
    "select.",
    "view.",
    "options.",
    "proof.",
    "packs.",
    "defaults.",
    "readAloud.",
    "font.",
    "link.",
    "window.",
];
const LOCAL_IDS: &[&str] = &[
    "edit.paste",
    "edit.pasteText",
    "edit.pasteMerge",
    "edit.pasteFormat",
    "edit.pasteSpecial",
    "edit.pasteNestedTable",
    "edit.pasteClipboardItem",
    "edit.pasteAllClipboard",
    "edit.spike",
    "edit.insertSpike",
    "edit.undo",
    "edit.redo",
    "edit.undoTo",
    "edit.repeat",
];
const LOCAL_FRAGMENTS: &[&str] = &[
    "Date", "Time", "Author", "UserName", "Initials", "Comment", "Track", "Proofing", "Language",
];
const ANCHORED_PREFIXES: &[&str] = &[
    "text.",
    "format.",
    "para.",
    "list.",
    "edit.",
    "insert.",
    "table.",
    "equation.",
];
const EXCLUSIVE_FRAGMENTS: &[&str] = &[
    "Column",
    "Sort",
    "Merge",
    "Split",
    "Convert",
    "Distribute",
    "AutoFit",
    "autoFit",
    "Draw",
];
const EXCLUSIVE_IDS: &[&str] = &[
    "para.moveUp",
    "para.moveDown",
    "outline.moveUp",
    "outline.moveDown",
    "table.moveDrag",
];

pub fn collab_class(id: &str, mutates: bool, in_body: bool) -> &'static str {
    if !mutates || LOCAL_PREFIXES.iter().any(|p| id.starts_with(p)) || LOCAL_IDS.contains(&id) {
        return "local";
    }
    if LOCAL_FRAGMENTS.iter().any(|f| id.contains(f)) && !id.starts_with("text.") {
        return "local";
    }
    let anchored = ANCHORED_PREFIXES.iter().any(|p| id.starts_with(p))
        && !EXCLUSIVE_FRAGMENTS.iter().any(|f| id.contains(f))
        && !EXCLUSIVE_IDS.contains(&id);
    if anchored && in_body {
        "anchored"
    } else {
        "exclusive"
    }
}
