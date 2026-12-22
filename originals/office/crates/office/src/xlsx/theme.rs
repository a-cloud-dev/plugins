use crate::xml::Element;

const INDEXED: [&str; 64] = [
    "000000", "FFFFFF", "FF0000", "00FF00", "0000FF", "FFFF00", "FF00FF", "00FFFF", "000000",
    "FFFFFF", "FF0000", "00FF00", "0000FF", "FFFF00", "FF00FF", "00FFFF", "800000", "008000",
    "000080", "808000", "800080", "008080", "C0C0C0", "808080", "9999FF", "993366", "FFFFCC",
    "CCFFFF", "660066", "FF8080", "0066CC", "CCCCFF", "000080", "FF00FF", "FFFF00", "00FFFF",
    "800080", "800000", "008080", "0000FF", "00CCFF", "CCFFFF", "CCFFCC", "FFFF99", "99CCFF",
    "FF99CC", "CC99FF", "FFCC99", "3366FF", "33CCCC", "99CC00", "FFCC00", "FF9900", "FF6600",
    "666699", "969696", "003366", "339966", "003300", "333300", "993300", "993366", "333399",
    "333333",
];

#[derive(Clone, Debug, Default)]
pub struct Palette {
    colors: Vec<String>,
}

impl Palette {
    pub fn read(theme: Option<&Element>) -> Self {
        let order = [
            "lt1", "dk1", "lt2", "dk2", "accent1", "accent2", "accent3", "accent4", "accent5",
            "accent6", "hlink", "folHlink",
        ];
        let scheme = theme
            .and_then(|t| t.child("themeElements"))
            .and_then(|t| t.child("clrScheme"));
        let colors = order
            .iter()
            .map(|name| {
                scheme
                    .and_then(|s| s.child(name))
                    .and_then(|c| c.elements().next())
                    .and_then(|c| {
                        c.attr("val")
                            .filter(|_| c.local_name() == "srgbClr")
                            .or_else(|| c.attr("lastClr"))
                    })
                    .unwrap_or("000000")
                    .to_owned()
            })
            .collect();
        Self { colors }
    }

    pub fn resolve(&self, color: &Element) -> Option<String> {
        let base = if let Some(rgb) = color.attr("rgb") {
            rgb.get(2..).unwrap_or(rgb).to_owned()
        } else if let Some(theme) = color.attr("theme").and_then(|v| v.parse::<usize>().ok()) {
            self.colors
                .get(theme)
                .cloned()
                .unwrap_or_else(|| "000000".into())
        } else {
            let index = color
                .attr("indexed")
                .and_then(|v| v.parse::<usize>().ok())?;
            INDEXED.get(index)?.to_string()
        };
        let tint = color
            .attr("tint")
            .and_then(|v| v.parse::<f64>().ok())
            .unwrap_or(0.0);
        Some(format!("#{}", apply_tint(&base, tint)))
    }
}

fn apply_tint(hex: &str, tint: f64) -> String {
    if tint == 0.0 || hex.len() != 6 {
        return hex.to_ascii_uppercase();
    }
    let channel =
        |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).unwrap_or(0) as f64;
    let adjust = |value: f64| {
        let shifted = if tint > 0.0 {
            value + (255.0 - value) * tint
        } else {
            value * (1.0 + tint)
        };
        shifted.round().clamp(0.0, 255.0) as u8
    };
    format!(
        "{:02X}{:02X}{:02X}",
        adjust(channel(0..2)),
        adjust(channel(2..4)),
        adjust(channel(4..6))
    )
}
