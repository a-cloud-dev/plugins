use acloud::serde_json::{Value, json};
use mailcraft_html::{
    Align, Block, BlockKind, Insets, Length, Marker, Rgb, Span, Table, is_embedded,
};

const A_PIECE: usize = 48;
const MAX_PADDING: u8 = 40;

pub enum Picture<'a> {
    Inline(&'a str),
    Remote,
}

fn slim(mut value: Value) -> Value {
    if let Value::Object(fields) = &mut value {
        fields.retain(|_, field| {
            !matches!(field, Value::Null | Value::Bool(false)) && *field != json!(0)
        });
    }
    value
}

pub struct Drawing<'a> {
    address: &'a dyn Fn(Picture<'_>) -> Option<Value>,
    room: usize,
    pub cut: bool,
}

pub fn linked(target: &str) -> Option<&str> {
    let target = target.trim();
    let scheme = target.split_once(':')?.0;
    ["http", "https", "mailto"]
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
        .then_some(target)
}

fn color(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.0, rgb.1, rgb.2)
}

fn length(length: Length) -> Value {
    match length {
        Length::Px(value) => json!({ "value": value, "percent": false }),
        Length::Percent(value) => json!({ "value": value, "percent": true }),
    }
}

fn padding(room: Insets) -> Option<[u8; 4]> {
    let sides = [room.top, room.right, room.bottom, room.left];
    room.any().then(|| sides.map(|side| side.min(MAX_PADDING)))
}

fn marker(marker: &Marker) -> Option<String> {
    match marker {
        Marker::Bullet => Some("\u{2022}".to_owned()),
        Marker::Number(number) => Some(format!("{number}.")),
        Marker::Label(label) => Some(label.clone()),
        Marker::None => None,
    }
}

impl<'a> Drawing<'a> {
    pub fn new(address: &'a dyn Fn(Picture<'_>) -> Option<Value>, room: usize) -> Self {
        Self {
            address,
            room,
            cut: false,
        }
    }

    fn take(&mut self, chars: usize) -> bool {
        let needed = chars + A_PIECE;
        self.cut |= needed > self.room;
        self.room = self.room.saturating_sub(needed);
        !self.cut
    }

    fn span(&mut self, span: &Span) -> Option<Value> {
        let link = span.link.as_deref().and_then(linked);
        let beside = A_PIECE + link.map_or(0, str::len);
        let room = self.room.saturating_sub(beside);
        let end = span.text.floor_char_boundary(room);
        if !self.take(span.text.len() + link.map_or(0, str::len)) && (room == 0 || end == 0) {
            return None;
        }
        Some(slim(json!({
            "text": span.text[..end],
            "bold": span.bold,
            "italic": span.italic,
            "underline": span.underline,
            "strike": span.strike,
            "code": span.code,
            "link": link,
            "color": span.color.map(color),
            "background": span.background.map(color),
            "bare": link.is_some() && span.bare,
            "size": span.size,
        })))
    }

    fn image(&mut self, block: &Block) -> Option<Value> {
        let BlockKind::Image {
            src,
            width,
            height,
            link,
            ..
        } = &block.kind
        else {
            return None;
        };
        let picture = if is_embedded(src) {
            src.trim().get(4..).map(Picture::Inline)?
        } else if mailcraft_html::is_offered(src, *width, *height) {
            Picture::Remote
        } else {
            return None;
        };
        let alt: String = block.spans.iter().map(|s| s.text.as_str()).collect();
        let link = link.as_deref().and_then(linked);
        self.take(alt.len() + link.map_or(0, str::len))
            .then_some(())?;
        Some(slim(json!({
            "local": (self.address)(picture),
            "alt": alt,
            "width": width,
            "height": height,
            "link": link,
        })))
    }

    fn table(&mut self, table: &Table) -> Value {
        let mut rows = Vec::new();
        for row in &table.rows {
            if !self.take(0) {
                break;
            }
            let mut cells = Vec::new();
            for cell in row.cells.iter().filter(|cell| !cell.held) {
                if !self.take(0) {
                    break;
                }
                cells.push(slim(json!({
                    "blocks": self.blocks(&cell.blocks),
                    "header": cell.header,
                    "colspan": cell.colspan.max(1),
                    "rowspan": cell.rowspan.max(1),
                    "background": cell.background.map(color),
                    "width": cell.width.map(length),
                    "padding": cell.padding.and_then(padding),
                })));
            }
            rows.push(Value::Array(cells));
        }
        slim(json!({
            "rows": rows,
            "layout": table.layout,
            "border": table.border,
            "width": table.width.map(length),
            "background": table.background.map(color),
        }))
    }

    fn block(&mut self, block: &Block) -> Option<Value> {
        let (kind, level, marked) = match &block.kind {
            BlockKind::Paragraph => ("paragraph", 0, None),
            BlockKind::Heading(level) => ("heading", *level, None),
            BlockKind::ListItem {
                marker: found,
                depth,
            } => ("item", *depth, marker(found)),
            BlockKind::Preformatted => ("preformatted", 0, None),
            BlockKind::Rule => ("rule", 0, None),
            BlockKind::Image { .. } => ("image", 0, None),
            BlockKind::Table(_) => ("table", 0, None),
        };
        if !self.take(0) {
            return None;
        }
        let align = match block.align {
            Align::Left => None,
            Align::Center => Some("center"),
            Align::Right => Some("right"),
        };
        let mut drawn = json!({ "kind": kind, "level": level, "quote": block.quote, "align": align, "rtl": block.rtl });
        match &block.kind {
            BlockKind::Image { .. } => drawn["image"] = self.image(block)?,
            BlockKind::Table(table) => drawn["table"] = self.table(table),
            _ => {
                let spans: Vec<Value> = block.spans.iter().filter_map(|s| self.span(s)).collect();
                drawn["spans"] = Value::Array(spans);
                drawn["marker"] = json!(marked);
            }
        }
        Some(slim(drawn))
    }

    pub fn blocks(&mut self, found: &[Block]) -> Vec<Value> {
        found.iter().filter_map(|block| self.block(block)).collect()
    }
}
