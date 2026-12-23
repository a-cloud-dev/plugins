use acloud::live;
use acloud::pages::Answer;
use acloud::prelude::*;

const TREE: &str = "tree";
const TEXT: &str = "text";
const PARTS: [&str; 9] = [
    "page",
    "asks",
    "doc",
    "images",
    "comments",
    "comments_cut",
    "labels",
    "reactions",
    "attachments",
];

pub fn tree_changed(space: Id) -> Result<()> {
    live::changed(Subject::new(TREE, space))
}

pub fn text_changed(page: Id) -> Result<()> {
    live::changed(Subject::new(TEXT, page))
}

pub fn with_tree(answer: Answer, space: Id) -> Answer {
    answer.watch(Subject::new(TREE, space), &["frame"])
}

pub fn with_blog(answer: Answer, space: Id) -> Answer {
    answer.watch(Subject::new(TREE, space), &["frame", "posts", "drafts"])
}

pub fn with_page(answer: Answer, space: Id, page: Id) -> Answer {
    answer
        .watch(Subject::new(TREE, space), &["frame", "children"])
        .watch(Subject::new(TEXT, page), &PARTS)
}
