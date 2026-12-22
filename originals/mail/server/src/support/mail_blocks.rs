use acloud_api::{
    MailAlign, MailBlock, MailBlockKind, MailBody, MailCell, MailImage, MailLength, MailSpan,
    MailTable,
};
use acloud_mail::web::Part;
use acloud_mail::web::html::{self, Align, Block, BlockKind, Length, Marker, Rgb, Span};

pub struct Origin<'a> {
    pub mailbox_id: i64,
    pub uid: i64,
    pub parts: &'a [Part],
}

fn color(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2)
}

fn length(length: Length) -> MailLength {
    match length {
        Length::Px(value) => MailLength {
            value,
            percent: false,
        },
        Length::Percent(value) => MailLength {
            value: u16::from(value),
            percent: true,
        },
    }
}

fn link(target: Option<&str>) -> Option<String> {
    target
        .filter(|target| {
            !target
                .trim_start()
                .get(..4)
                .is_some_and(|s| s.eq_ignore_ascii_case("cid:"))
        })
        .map(str::to_owned)
}

fn span(span: &Span) -> MailSpan {
    MailSpan {
        text: span.text.clone(),
        bold: span.bold,
        italic: span.italic,
        underline: span.underline,
        strike: span.strike,
        code: span.code,
        link: link(span.link.as_deref()),
        color: span.color.map(color),
        background: span.background.map(color),
        size: span.size,
    }
}

fn align(align: Align) -> MailAlign {
    match align {
        Align::Left => MailAlign::Left,
        Align::Center => MailAlign::Center,
        Align::Right => MailAlign::Right,
    }
}

fn marker(marker: &Marker) -> Option<String> {
    match marker {
        Marker::Bullet => Some("•".to_owned()),
        Marker::Number(number) => Some(format!("{number}.")),
        Marker::Label(label) => Some(label.clone()),
        Marker::None => None,
    }
}

fn local_url(origin: &Origin<'_>, src: &str) -> Option<String> {
    let id = src.trim_start().get(4..)?;
    origin
        .parts
        .iter()
        .find(|part| part.content_id.as_deref() == Some(id))
        .map(|part| {
            format!(
                "/mail/messages/{}/{}/attachments/{}?inline=1",
                origin.mailbox_id, origin.uid, part.index
            )
        })
}

fn image(block: &Block, origin: &Origin<'_>) -> Option<MailBlock> {
    let BlockKind::Image {
        src,
        width,
        height,
        link: target,
        ..
    } = &block.kind
    else {
        return None;
    };
    let alt: String = block.spans.iter().map(|s| s.text.as_str()).collect();
    let (local, remote) = if html::is_embedded(src) {
        (Some(local_url(origin, src)?), None)
    } else if html::is_offered(src, *width, *height) {
        (None, Some(src.clone()))
    } else {
        return None;
    };
    Some(MailBlock {
        image: Some(MailImage {
            local,
            remote,
            alt,
            width: *width,
            height: *height,
            link: link(target.as_deref()),
        }),
        ..plain(block, MailBlockKind::Image)
    })
}

fn plain(block: &Block, kind: MailBlockKind) -> MailBlock {
    MailBlock {
        kind,
        level: 0,
        marker: None,
        quote: block.quote,
        align: align(block.align),
        spans: block.spans.iter().map(span).collect(),
        image: None,
        table: None,
    }
}

fn table(table: &html::Table, origin: &Origin<'_>) -> MailTable {
    MailTable {
        rows: table
            .rows
            .iter()
            .map(|row| {
                row.cells
                    .iter()
                    .filter(|cell| !cell.held)
                    .map(|cell| MailCell {
                        blocks: blocks(&cell.blocks, origin),
                        header: cell.header,
                        colspan: cell.colspan.max(1),
                        rowspan: cell.rowspan.max(1),
                        background: cell.background.map(color),
                        width: cell.width.map(length),
                        padding: cell
                            .padding
                            .map(|room| room.top.max(room.right).max(room.bottom).max(room.left)),
                    })
                    .collect()
            })
            .collect(),
        layout: table.layout,
        border: table.border,
        width: table.width.map(length),
        background: table.background.map(color),
    }
}

fn convert(block: &Block, origin: &Origin<'_>) -> Option<MailBlock> {
    Some(match &block.kind {
        BlockKind::Paragraph => plain(block, MailBlockKind::Paragraph),
        BlockKind::Heading(level) => MailBlock {
            level: *level,
            ..plain(block, MailBlockKind::Heading)
        },
        BlockKind::ListItem {
            marker: found,
            depth,
        } => MailBlock {
            level: *depth,
            marker: marker(found),
            ..plain(block, MailBlockKind::Item)
        },
        BlockKind::Preformatted => plain(block, MailBlockKind::Preformatted),
        BlockKind::Rule => plain(block, MailBlockKind::Rule),
        BlockKind::Image { .. } => return image(block, origin),
        BlockKind::Table(found) => MailBlock {
            table: Some(table(found, origin)),
            ..plain(block, MailBlockKind::Table)
        },
    })
}

fn blocks(found: &[Block], origin: &Origin<'_>) -> Vec<MailBlock> {
    found
        .iter()
        .filter_map(|block| convert(block, origin))
        .collect()
}

fn remote_count(found: &[MailBlock]) -> u32 {
    found
        .iter()
        .map(|block| {
            let own = u32::from(block.image.as_ref().is_some_and(|i| i.remote.is_some()));
            let inside: u32 = block
                .table
                .iter()
                .flat_map(|t| t.rows.iter().flatten())
                .map(|cell| remote_count(&cell.blocks))
                .sum();
            own + inside
        })
        .sum()
}

pub fn body(source: &str, origin: &Origin<'_>) -> MailBody {
    let found = blocks(&html::parse(source), origin);
    MailBody {
        remote_images: remote_count(&found),
        blocks: found,
    }
}

fn collect(found: &[MailBlock], out: &mut Vec<String>) {
    for block in found {
        out.extend(block.image.iter().filter_map(|image| image.remote.clone()));
        for cell in block.table.iter().flat_map(|t| t.rows.iter().flatten()) {
            collect(&cell.blocks, out);
        }
    }
}

pub fn remote_sources(source: &str, origin: &Origin<'_>) -> Vec<String> {
    let mut out = Vec::new();
    collect(&body(source, origin).blocks, &mut out);
    out
}
