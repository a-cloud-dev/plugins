use std::collections::HashMap;

use super::color::Theme;
use super::geometry::{line_points, read_geometry};
use super::text::read_body;
use crate::docx::Opaques;
use crate::model::{Crop, Line, Placeholder, Shape, ShapeBase, TableCell, TableRow, TextBody};
use crate::rels::{Rels, resolve_target};
use crate::xml::{Element, to_xml};

const EMU_PER_POINT: f64 = 12_700.0;
const RASTER: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

pub struct ShapeReader<'a> {
    pub theme: &'a Theme,
    pub rels: &'a Rels,
    pub part: &'a str,
    pub opaques: &'a mut Opaques,
    pub elements: HashMap<String, Element>,
    pub shapes: HashMap<String, Shape>,
}

impl<'a> ShapeReader<'a> {
    pub fn new(theme: &'a Theme, rels: &'a Rels, part: &'a str, opaques: &'a mut Opaques) -> Self {
        Self {
            theme,
            rels,
            part,
            opaques,
            elements: HashMap::new(),
            shapes: HashMap::new(),
        }
    }

    fn link(&self, id: &str) -> Option<String> {
        self.rels
            .find(id)
            .filter(|rel| rel.external)
            .map(|rel| rel.target.clone())
    }

    pub fn read_all(&mut self, tree: &Element) -> Vec<Shape> {
        let mut found = Vec::new();
        for (index, element) in tree.elements().enumerate() {
            if is_shape(element) {
                let shape = self.read_shape(element, index);
                self.elements
                    .insert(shape_id(&shape).to_owned(), element.clone());
                self.shapes
                    .insert(shape_id(&shape).to_owned(), shape.clone());
                found.push(shape);
            }
        }
        found
    }

    fn base(&self, element: &Element, index: usize) -> ShapeBase {
        let properties = c_nv_pr(element);
        let number = properties
            .and_then(|p| p.attr("id"))
            .and_then(|v| v.parse::<u32>().ok());
        ShapeBase {
            id: format!("sh{}", number.unwrap_or(900_000 + index as u32)),
            name: properties
                .and_then(|p| p.attr("name"))
                .unwrap_or_default()
                .to_owned(),
            geometry: read_geometry(element),
            hidden: properties
                .and_then(|p| p.attr("hidden"))
                .filter(|v| *v == "1")
                .map(|_| true),
            alt: properties.and_then(|p| p.attr("descr")).map(str::to_owned),
        }
    }

    fn opaque(&mut self, element: &Element, base: ShapeBase, label: &str) -> Shape {
        let text: String = element.text().chars().take(120).collect();
        Shape::Opaque {
            base,
            label: label.to_owned(),
            reference: self.opaques.add(to_xml(element)),
            text: (!text.trim().is_empty()).then_some(text),
        }
    }

    fn read_shape(&mut self, element: &Element, index: usize) -> Shape {
        let base = self.base(element, index);
        match element.local_name() {
            "sp" => self.text_shape(element, base),
            "pic" => self.picture(element, base),
            "grpSp" => {
                let children = self.read_all(element);
                Shape::Group { base, children }
            }
            "cxnSp" => self.connector(element, base),
            "graphicFrame" => self.frame(element, base),
            other => self.opaque(element, base, other),
        }
    }

    fn text_shape(&mut self, element: &Element, base: ShapeBase) -> Shape {
        let properties = element.child("spPr");
        let placeholder = element
            .child("nvSpPr")
            .and_then(|n| n.child("nvPr"))
            .and_then(|n| n.child("ph"))
            .map(|ph| Placeholder {
                kind: ph.attr("type").unwrap_or("obj").to_owned(),
                idx: ph.attr("idx").and_then(|v| v.parse().ok()),
            });
        let links = |id: &str| self.link(id);
        let text = element
            .child("txBody")
            .map(|body| read_body(body, self.theme, &links))
            .unwrap_or_default();
        let fill = properties.and_then(|p| {
            self.theme
                .fill_of(p, self.opaques, Some((self.rels, self.part)))
        });
        Shape::Text {
            base,
            placeholder,
            preset: properties
                .and_then(|p| p.child("prstGeom"))
                .and_then(|g| g.attr("prst"))
                .map(str::to_owned),
            fill,
            line: properties.and_then(|p| self.read_line(p)),
            shadow: properties
                .and_then(|p| p.child("effectLst"))
                .filter(|effects| effects.child("outerShdw").is_some())
                .map(|_| true),
            text,
        }
    }

    fn read_line(&self, properties: &Element) -> Option<Line> {
        let line = properties.child("ln")?;
        Some(Line {
            color: line
                .child("solidFill")
                .and_then(|f| self.theme.color_of(f))
                .map(|c| c.0),
            width: line
                .attr("w")
                .and_then(|v| v.parse::<f64>().ok())
                .map(|w| w / EMU_PER_POINT),
            dash: line
                .child("prstDash")
                .and_then(|d| d.attr("val"))
                .map(str::to_owned),
        })
    }

    fn picture(&mut self, element: &Element, base: ShapeBase) -> Shape {
        let blip = element.child("blipFill").and_then(|f| f.child("blip"));
        let target = blip
            .and_then(|b| b.attr("embed"))
            .and_then(|id| self.rels.find(id))
            .filter(|rel| !rel.external)
            .map(|rel| resolve_target(self.part, &rel.target));
        let Some(part) = target.filter(|p| RASTER.contains(&extension(p).as_str())) else {
            return self.opaque(element, base, "picture");
        };
        let crop = element
            .child("blipFill")
            .and_then(|f| f.child("srcRect"))
            .map(|r| {
                let side = |key: &str| {
                    r.attr(key)
                        .and_then(|v| v.parse::<f64>().ok())
                        .unwrap_or(0.0)
                        / 100_000.0
                };
                Crop {
                    l: side("l"),
                    t: side("t"),
                    r: side("r"),
                    b: side("b"),
                }
            });
        let line = element.child("spPr").and_then(|p| self.read_line(p));
        Shape::Image {
            base,
            src: format!("media:{part}"),
            crop,
            line,
        }
    }

    fn connector(&mut self, element: &Element, base: ShapeBase) -> Shape {
        let Some(geometry) = base.geometry.clone() else {
            return self.opaque(element, base, "connector");
        };
        let (start, end) = line_points(&geometry);
        let properties = element.child("spPr");
        let ends = properties.and_then(|p| p.child("ln"));
        let arrow = |name: &str| {
            ends.and_then(|l| l.child(name))
                .and_then(|e| e.attr("type"))
                .filter(|t| *t != "none")
                .map(str::to_owned)
        };
        Shape::Line {
            base,
            start,
            end,
            line: properties.and_then(|p| self.read_line(p)),
            head: arrow("headEnd"),
            tail: arrow("tailEnd"),
        }
    }

    fn frame(&mut self, element: &Element, base: ShapeBase) -> Shape {
        let table = element
            .child("graphic")
            .and_then(|g| g.child("graphicData"))
            .and_then(|d| d.child("tbl"));
        match table {
            Some(table) => self.table(table, base),
            None => self.opaque(element, base, "object"),
        }
    }

    fn table(&mut self, table: &Element, base: ShapeBase) -> Shape {
        let columns: Vec<i64> = table
            .child("tblGrid")
            .map(|g| {
                g.elements()
                    .filter_map(|c| c.attr("w")?.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        let rows = table
            .elements()
            .filter(|e| e.local_name() == "tr")
            .enumerate()
            .map(|(index, row)| TableRow {
                id: format!("{}.r{index}", base.id),
                height: row.attr("h").and_then(|v| v.parse().ok()).unwrap_or(0),
                cells: row
                    .elements()
                    .filter(|e| e.local_name() == "tc")
                    .map(|cell| self.cell(cell))
                    .collect(),
            })
            .collect();
        let column_ids = (0..columns.len())
            .map(|index| format!("{}.c{index}", base.id))
            .collect();
        Shape::Table {
            base,
            columns,
            column_ids: Some(column_ids),
            rows,
        }
    }

    fn cell(&mut self, cell: &Element) -> TableCell {
        let links = |id: &str| self.link(id);
        let text: TextBody = cell
            .child("txBody")
            .map(|body| read_body(body, self.theme, &links))
            .unwrap_or_default();
        let number = |key: &str| {
            cell.attr(key)
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(1)
        };
        let fill = cell.child("tcPr").and_then(|p| {
            self.theme
                .fill_of(p, self.opaques, Some((self.rels, self.part)))
        });
        TableCell {
            text,
            colspan: number("gridSpan"),
            rowspan: number("rowSpan"),
            merged: cell.attr("hMerge") == Some("1") || cell.attr("vMerge") == Some("1"),
            fill,
        }
    }
}

pub fn extension(part: &str) -> String {
    part.rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub fn is_shape(element: &Element) -> bool {
    matches!(
        element.local_name(),
        "sp" | "pic" | "grpSp" | "graphicFrame" | "cxnSp" | "contentPart"
    )
}

pub fn c_nv_pr(element: &Element) -> Option<&Element> {
    element.elements().next()?.child("cNvPr")
}

pub fn shape_id(shape: &Shape) -> &str {
    match shape {
        Shape::Text { base, .. }
        | Shape::Image { base, .. }
        | Shape::Table { base, .. }
        | Shape::Group { base, .. }
        | Shape::Line { base, .. }
        | Shape::Opaque { base, .. } => &base.id,
    }
}
