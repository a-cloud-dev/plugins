use super::features::Dxfs;
use super::sheet_read::{SheetBase, SheetHeader, read_sheet};
use super::strings::SharedStrings;
use super::styles::read_styles;
use super::theme::Palette;
use crate::error::Result;
use crate::limits::Limits;
use crate::model::{CellStyle, DefinedName};
use crate::package::Package;
use crate::rels::{Rels, main_part, resolve_target};
use crate::xml::{Element, container, parse_xml};

pub struct Workbook {
    pub part: String,
    pub rels: Rels,
    pub root: Element,
    pub headers: Vec<SheetHeader>,
    pub palette: Palette,
    pub strings: SharedStrings,
    pub styles_root: Element,
    pub styles: Vec<CellStyle>,
    pub dxfs: Dxfs,
    pub sheets: Vec<SheetBase>,
    pub defined_names: Vec<DefinedName>,
    pub date1904: bool,
    pub active: String,
}

fn part_of(rels: &Rels, workbook: &str, suffix: &str) -> Option<String> {
    rels.first_of(suffix)
        .map(|rel| resolve_target(workbook, &rel.target))
}

pub fn read_workbook(package: &mut Package, limits: &Limits) -> Result<Workbook> {
    let part = main_part(package, limits)?;
    let rels = Rels::read(package, &part, limits)?;
    let xml = package.read_text(&part)?;
    let root = parse_xml(&xml, limits)?;
    container(&xml, &["workbook", "sheets"])?;
    let theme_part = part_of(&rels, &part, "theme");
    let theme = match theme_part.filter(|p| package.contains(p)) {
        Some(name) => Some(parse_xml(&package.read_text(&name)?, limits)?),
        None => None,
    };
    let palette = Palette::read(theme.as_ref());
    let strings_part = part_of(&rels, &part, "sharedStrings").filter(|p| package.contains(p));
    let strings = match &strings_part {
        Some(name) => SharedStrings::read(&parse_xml(&package.read_text(name)?, limits)?, &palette),
        None => SharedStrings::default(),
    };
    let (_, _, styles_root, styles) =
        read_workbook_styles(package, &rels, &part, &palette, limits)?;
    let mut workbook = Workbook {
        part,
        rels,
        root,
        headers: Vec::new(),
        palette,
        strings,
        styles_root,
        dxfs: Dxfs::default(),
        styles,
        sheets: Vec::new(),
        defined_names: Vec::new(),
        date1904: false,
        active: String::new(),
    };
    workbook.dxfs = Dxfs::read(&workbook.styles_root, &workbook.palette);
    read_headers(&mut workbook);
    read_sheets(&mut workbook, package, limits)?;
    read_names(&mut workbook);
    workbook.active = active_sheet(&workbook);
    workbook.date1904 = workbook
        .root
        .child("workbookPr")
        .and_then(|p| p.attr("date1904"))
        .is_some_and(|v| matches!(v, "1" | "true"));
    Ok(workbook)
}

fn read_sheets(workbook: &mut Workbook, package: &mut Package, limits: &Limits) -> Result<()> {
    for header in &workbook.headers {
        let text = package.read_text(&header.part)?;
        let mut base = read_sheet(
            header,
            text,
            &workbook.strings,
            &workbook.palette,
            &workbook.dxfs,
            limits,
        )?;
        base.model.charts = super::charts::read_charts(package, &header.part, limits)?;
        workbook.sheets.push(base);
    }
    Ok(())
}

fn read_workbook_styles(
    package: &mut Package,
    rels: &Rels,
    part: &str,
    palette: &Palette,
    limits: &Limits,
) -> Result<(Option<String>, String, Element, Vec<CellStyle>)> {
    let styles_part = part_of(rels, part, "styles").filter(|p| package.contains(p));
    let (styles_xml, styles_root, styles) = match &styles_part {
        Some(name) => {
            let text = package.read_text(name)?;
            let root = parse_xml(&text, limits)?;
            let styles = read_styles(&root, palette);
            (text, root, styles)
        }
        None => (
            String::new(),
            Element::new("styleSheet"),
            vec![CellStyle::default()],
        ),
    };
    Ok((styles_part, styles_xml, styles_root, styles))
}

fn read_headers(workbook: &mut Workbook) {
    let Some(sheets) = workbook.root.child("sheets") else {
        return;
    };
    for sheet in sheets.elements() {
        let Some(rel) = sheet.attr("id").and_then(|id| workbook.rels.find(id)) else {
            continue;
        };
        if !rel.kind_is("worksheet") {
            continue;
        }
        workbook.headers.push(SheetHeader {
            id: format!("s{}", sheet.attr("sheetId").unwrap_or_default()),
            name: sheet.attr("name").unwrap_or_default().to_owned(),
            state: sheet.attr("state").unwrap_or("visible").to_owned(),
            part: resolve_target(&workbook.part, &rel.target),
        });
    }
}

pub fn sheet_index_ids(workbook: &Workbook) -> Vec<String> {
    workbook
        .root
        .child("sheets")
        .into_iter()
        .flat_map(Element::elements)
        .map(|sheet| format!("s{}", sheet.attr("sheetId").unwrap_or_default()))
        .collect()
}

fn read_names(workbook: &mut Workbook) {
    let ids = sheet_index_ids(workbook);
    let names = workbook
        .root
        .child("definedNames")
        .map(|n| n.elements().cloned().collect::<Vec<_>>())
        .unwrap_or_default();
    workbook.defined_names = names
        .iter()
        .map(|name| DefinedName {
            name: name.attr("name").unwrap_or_default().to_owned(),
            reference: name.text(),
            sheet: name
                .attr("localSheetId")
                .and_then(|v| v.parse::<usize>().ok())
                .and_then(|i| ids.get(i).cloned()),
        })
        .collect();
}

fn active_sheet(workbook: &Workbook) -> String {
    let index = workbook
        .root
        .child("bookViews")
        .and_then(|v| v.child("workbookView"))
        .and_then(|v| v.attr("activeTab"))
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(0);
    let ids = sheet_index_ids(workbook);
    let worksheets: Vec<String> = workbook.headers.iter().map(|h| h.id.clone()).collect();
    ids.get(index)
        .filter(|id| worksheets.contains(id))
        .cloned()
        .or_else(|| worksheets.first().cloned())
        .unwrap_or_default()
}
