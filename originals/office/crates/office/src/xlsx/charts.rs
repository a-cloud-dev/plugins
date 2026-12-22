use crate::error::Result;
use crate::limits::Limits;
use crate::model::{Chart, ChartAnchor, ChartSeries};
use crate::package::Package;
use crate::rels::{Rels, resolve_target};
use crate::xml::{Element, parse_xml};

fn descendant<'a>(element: &'a Element, name: &str) -> Option<&'a Element> {
    element.elements().find_map(|child| {
        if child.local_name() == name {
            Some(child)
        } else {
            descendant(child, name)
        }
    })
}

fn number(element: Option<&Element>, name: &str) -> u32 {
    element
        .and_then(|e| e.child(name))
        .and_then(|e| e.text().trim().parse().ok())
        .unwrap_or(0)
}

fn anchor_of(element: Option<&Element>) -> ChartAnchor {
    ChartAnchor {
        col: number(element, "col"),
        row: number(element, "row"),
    }
}

fn text_of(element: &Element) -> String {
    let mut out = String::new();
    collect_text(element, &mut out);
    out
}

fn collect_text(element: &Element, out: &mut String) {
    for child in element.elements() {
        if child.local_name() == "t" {
            out.push_str(&child.text());
        } else {
            collect_text(child, out);
        }
    }
}

fn series_of(ser: &Element) -> Option<ChartSeries> {
    let values = ser
        .child("val")
        .and_then(|v| descendant(v, "f"))
        .map(Element::text)?;
    let name = ser.child("tx").and_then(|tx| {
        tx.child("v")
            .map(Element::text)
            .or_else(|| descendant(tx, "v").map(Element::text))
    });
    Some(ChartSeries { name, values })
}

fn chart_of(root: &Element, id: String, from: ChartAnchor, to: ChartAnchor) -> Option<Chart> {
    let chart = root.child("chart")?;
    let plot = chart.child("plotArea")?;
    let mut kinds = plot
        .elements()
        .filter(|e| e.local_name().ends_with("Chart"));
    let group = kinds.next()?;
    if kinds.next().is_some() {
        return None;
    }
    let kind = match group.local_name() {
        "barChart" => "bar",
        "lineChart" => "line",
        _ => return None,
    };
    let sers: Vec<&Element> = group
        .elements()
        .filter(|e| e.local_name() == "ser")
        .collect();
    let series: Option<Vec<ChartSeries>> = sers.iter().map(|s| series_of(s)).collect();
    let categories = sers
        .first()
        .and_then(|s| s.child("cat"))
        .and_then(|c| descendant(c, "f"))
        .map(Element::text);
    let title = chart.child("title").map(text_of).filter(|t| !t.is_empty());
    let axis_title = |name: &str| {
        plot.elements()
            .find(|e| e.local_name() == name)
            .and_then(|axis| axis.child("title"))
            .map(text_of)
            .filter(|t| !t.is_empty())
    };
    Some(Chart {
        id,
        kind: kind.into(),
        title,
        x_title: axis_title("catAx"),
        y_title: axis_title("valAx"),
        categories,
        series: series?,
        from,
        to,
    })
}

pub fn read_charts(package: &mut Package, sheet_part: &str, limits: &Limits) -> Result<Vec<Chart>> {
    let rels = Rels::read(package, sheet_part, limits)?;
    let Some(rel) = rels.first_of("drawing") else {
        return Ok(Vec::new());
    };
    let drawing_part = resolve_target(sheet_part, &rel.target);
    if !package.contains(&drawing_part) {
        return Ok(Vec::new());
    }
    let drawing = parse_xml(&package.read_text(&drawing_part)?, limits)?;
    let drawing_rels = Rels::read(package, &drawing_part, limits)?;
    let mut out = Vec::new();
    for anchor in drawing
        .elements()
        .filter(|a| a.local_name() == "twoCellAnchor")
    {
        let Some(rid) = descendant(anchor, "chart").and_then(|c| c.attr("id")) else {
            continue;
        };
        let Some(target) = drawing_rels.find(rid) else {
            continue;
        };
        let part = resolve_target(&drawing_part, &target.target);
        if !package.contains(&part) {
            continue;
        }
        let root = parse_xml(&package.read_text(&part)?, limits)?;
        let from = anchor_of(anchor.child("from"));
        let to = anchor_of(anchor.child("to"));
        out.extend(chart_of(&root, part, from, to));
    }
    Ok(out)
}
