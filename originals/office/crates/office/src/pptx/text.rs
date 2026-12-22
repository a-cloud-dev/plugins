use super::color::Theme;
use crate::model::{Bullet, SlideParagraph, SlideRun, TextBody};
use crate::xml::Element;

fn flag(element: &Element, key: &str) -> Option<bool> {
    element.attr(key).map(|v| matches!(v, "1" | "true"))
}

fn align_of(value: &str) -> Option<&'static str> {
    match value {
        "l" => Some("left"),
        "ctr" => Some("center"),
        "r" => Some("right"),
        "just" => Some("justify"),
        _ => None,
    }
}

fn bullet_of(properties: &Element) -> Option<Bullet> {
    for child in properties.elements() {
        match child.local_name() {
            "buNone" => return Some(Bullet::None),
            "buChar" => {
                return Some(Bullet::Char {
                    char: child.attr("char")?.to_owned(),
                });
            }
            "buAutoNum" => {
                return Some(Bullet::Auto {
                    scheme: child.attr("type")?.to_owned(),
                });
            }
            _ => {}
        }
    }
    None
}

fn points(properties: &Element, name: &str) -> Option<f64> {
    let value = properties
        .child(name)?
        .child("spcPts")?
        .attr("val")?
        .parse::<f64>()
        .ok()?;
    Some(value / 100.0)
}

fn line_spacing(properties: &Element) -> Option<f64> {
    let percent = properties
        .child("lnSpc")?
        .child("spcPct")?
        .attr("val")?
        .parse::<f64>()
        .ok()?;
    Some(percent / 100_000.0)
}

pub fn read_run(run: &Element, theme: &Theme, links: &dyn Fn(&str) -> Option<String>) -> SlideRun {
    let properties = run.child("rPr");
    let color = properties
        .and_then(|p| p.child("solidFill"))
        .and_then(|f| theme.color_of(f))
        .map(|c| c.0);
    SlideRun::Text {
        text: run.child("t").map(Element::text).unwrap_or_default(),
        bold: properties.and_then(|p| flag(p, "b")),
        italic: properties.and_then(|p| flag(p, "i")),
        underline: properties.and_then(|p| p.attr("u")).map(|u| u != "none"),
        strike: properties
            .and_then(|p| p.attr("strike"))
            .map(|s| s != "noStrike"),
        size: properties
            .and_then(|p| p.attr("sz"))
            .and_then(|v| v.parse::<f64>().ok())
            .map(|v| v / 100.0),
        color,
        font_family: properties
            .and_then(|p| p.child("latin"))
            .and_then(|l| l.attr("typeface"))
            .map(str::to_owned),
        href: properties
            .and_then(|p| p.child("hlinkClick"))
            .and_then(|l| l.attr("id"))
            .and_then(links),
    }
}

pub fn read_paragraph(
    paragraph: &Element,
    theme: &Theme,
    links: &dyn Fn(&str) -> Option<String>,
) -> SlideParagraph {
    let properties = paragraph.child("pPr");
    let runs = paragraph
        .elements()
        .filter_map(|child| match child.local_name() {
            "r" => Some(read_run(child, theme, links)),
            "br" => Some(SlideRun::Break),
            "fld" => Some(SlideRun::Field {
                field: child.attr("type").unwrap_or_default().to_owned(),
                text: child.child("t").map(Element::text).unwrap_or_default(),
            }),
            _ => None,
        })
        .collect();
    SlideParagraph {
        align: properties
            .and_then(|p| p.attr("algn"))
            .and_then(align_of)
            .map(str::to_owned),
        level: properties
            .and_then(|p| p.attr("lvl"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        bullet: properties.and_then(bullet_of),
        space_before: properties.and_then(|p| points(p, "spcBef")),
        space_after: properties.and_then(|p| points(p, "spcAft")),
        line_spacing: properties.and_then(line_spacing),
        runs,
    }
}

pub fn read_body(
    body: &Element,
    theme: &Theme,
    links: &dyn Fn(&str) -> Option<String>,
) -> TextBody {
    let properties = body.child("bodyPr");
    let autofit = properties.and_then(|p| {
        p.elements().find_map(|e| match e.local_name() {
            "noAutofit" => Some("none"),
            "normAutofit" => Some("shrink"),
            "spAutoFit" => Some("resize"),
            _ => None,
        })
    });
    TextBody {
        paragraphs: body
            .elements()
            .filter(|e| e.local_name() == "p")
            .map(|p| read_paragraph(p, theme, links))
            .collect(),
        anchor: properties.and_then(|p| p.attr("anchor")).map(|a| {
            match a {
                "ctr" => "middle",
                "b" => "bottom",
                _ => "top",
            }
            .to_owned()
        }),
        wrap: properties.and_then(|p| p.attr("wrap")).map(|w| w != "none"),
        autofit: autofit.map(str::to_owned),
    }
}
