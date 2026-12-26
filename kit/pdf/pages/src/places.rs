use pdfcraft_render::{DestView, LinkTarget, OpenError, PageInfo};
use serde_json::{Value, json};

pub fn hex(color: [f32; 3]) -> String {
    let [r, g, b] = color.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

pub fn boxed(page: &PageInfo, rect: [f32; 4]) -> [f32; 4] {
    let a = page.user_to_view(rect[0], rect[1]);
    let b = page.user_to_view(rect[2], rect[3]);
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] - b[0]).abs(), (a[1] - b[1]).abs()]
}

pub(crate) fn quad_box(page: &PageInfo, quad: [f32; 8]) -> [f32; 4] {
    let across = [quad[0], quad[2], quad[4], quad[6]];
    let along = [quad[1], quad[3], quad[5], quad[7]];
    let low = |of: [f32; 4]| of.into_iter().fold(f32::INFINITY, f32::min);
    let high = |of: [f32; 4]| of.into_iter().fold(f32::NEG_INFINITY, f32::max);
    boxed(page, [low(across), low(along), high(across), high(along)])
}

pub(crate) fn place(pages: &[PageInfo], page: usize, view: DestView) -> Value {
    let top = match view {
        DestView::Xyz { top, left, .. } => pages.get(page).and_then(|to| {
            let y = to.dest_fraction(left, top, 0)[1]?;
            Some(y * to.height)
        }),
        DestView::FitH { top } => pages.get(page).and_then(|to| {
            let y = to.dest_fraction(None, top, 0)[1]?;
            Some(y * to.height)
        }),
        DestView::FitR { rect } => pages.get(page).map(|to| boxed(to, rect)[1]),
        _ => None,
    };
    json!({ "page": page, "y": top.unwrap_or(0.0) })
}

pub(crate) fn target(pages: &[PageInfo], to: &LinkTarget) -> Value {
    match to {
        LinkTarget::Page(page, view) => place(pages, *page, *view),
        LinkTarget::Uri(address) => json!({ "url": address }),
        LinkTarget::JavaScript(_) => json!({ "refused": "script" }),
        LinkTarget::RemoteGoTo { file, .. } => json!({ "refused": "file", "name": file }),
        LinkTarget::EmbeddedGoTo { .. } => json!({ "refused": "attachment" }),
        LinkTarget::SetLayers { .. } => json!({ "refused": "layers" }),
        LinkTarget::Other(name) => json!({ "refused": "other", "name": name }),
    }
}

pub fn trouble(error: &OpenError) -> String {
    match error {
        OpenError::NeedsPassword => "password_needed".into(),
        OpenError::WrongPassword => "password_wrong".into(),
        _ => format!("damaged: {error}"),
    }
}
