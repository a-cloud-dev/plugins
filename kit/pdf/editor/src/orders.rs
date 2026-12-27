use crate::access::AccessOrder;
use crate::comments::CommentOrder;
use crate::content::ContentOrder;
use crate::desk::Desk;
use crate::files::FileOrder;
use crate::filling::FormOrder;
use crate::marks::MarkOrder;
use crate::press::PressOrder;
use crate::scans::ScanOrder;
use crate::sheets::SheetOrder;
use pdfcraft_engine::Edit;
use serde::Deserialize;
use std::sync::Arc;

pub type Payload = Option<Arc<Vec<u8>>>;

pub enum Reach {
    Every,
    Pages(Vec<usize>),
}

impl Reach {
    pub fn page(page: usize) -> Self {
        Self::Pages(vec![page])
    }
}

#[derive(Deserialize)]
#[serde(tag = "on", rename_all = "camelCase")]
pub enum Order {
    Comment(CommentOrder),
    Form(FormOrder),
    Sheet(SheetOrder),
    Content(ContentOrder),
    Mark(MarkOrder),
    File(FileOrder),
    Access(AccessOrder),
    Press(PressOrder),
    Scan(ScanOrder),
}

impl Order {
    pub fn read(order: &str) -> Result<Self, String> {
        serde_json::from_str(order).map_err(|error| format!("the order cannot be read: {error}"))
    }

    pub fn reach(&self) -> Reach {
        match self {
            Self::Comment(order) => order.reach(),
            Self::Content(order) => order.reach(),
            Self::Access(_) => Reach::Pages(Vec::new()),
            _ => Reach::Every,
        }
    }

    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::Comment(order) => order.edit(desk, payload),
            Self::Form(order) => order.edit(desk, payload),
            Self::Sheet(order) => order.edit(desk, payload),
            Self::Content(order) => order.edit(desk, payload),
            Self::Mark(order) => order.edit(desk, payload),
            Self::File(order) => order.edit(payload),
            Self::Access(order) => order.edit(desk),
            Self::Press(order) => order.edit(desk),
            Self::Scan(order) => order.edit(desk),
        }
    }
}

pub fn needed(payload: Payload) -> Result<Arc<Vec<u8>>, String> {
    payload.ok_or_else(|| "the order needs a file".to_string())
}
