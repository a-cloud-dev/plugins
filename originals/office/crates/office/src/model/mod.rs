use serde::{Deserialize, Serialize};

pub use acloud_api::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub cells: u64,
    pub paragraphs: u64,
    pub slides: u64,
}

pub fn summarize(model: &OfficeModel) -> Summary {
    match model {
        OfficeModel::Document(document) => Summary {
            paragraphs: count_paragraphs(&document.doc),
            ..Summary::default()
        },
        OfficeModel::Spreadsheet(book) => Summary {
            cells: book.sheets.iter().map(|s| s.cells.len() as u64).sum(),
            ..Summary::default()
        },
        OfficeModel::Presentation(deck) => Summary {
            slides: deck.slides.len() as u64,
            ..Summary::default()
        },
    }
}

fn count_paragraphs(node: &DocNode) -> u64 {
    let own = u64::from(matches!(node.kind.as_str(), "paragraph" | "heading"));
    own + node
        .content
        .iter()
        .flatten()
        .map(count_paragraphs)
        .sum::<u64>()
}
