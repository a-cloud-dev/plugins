mod cells;
mod charts;
mod features;
mod filters;
mod refs;
mod sheet_read;
mod strings;
mod styles;
mod theme;
mod validations;
mod view;
mod workbook;

use crate::engine::Opened;
use crate::error::Result;
use crate::limits::Limits;
use crate::model::{KeptContent, OfficeModel, SpreadsheetModel};
use crate::package::Package;
use workbook::{Workbook, read_workbook};

pub fn model_of(workbook: &Workbook) -> SpreadsheetModel {
    let sheets: Vec<_> = workbook.sheets.iter().map(|s| s.model.clone()).collect();
    SpreadsheetModel {
        active_sheet: workbook.active.clone(),
        sheets,
        styles: workbook.styles.clone(),
        defined_names: workbook.defined_names.clone(),
        date1904: workbook.date1904,
    }
}

pub fn open(package: &mut Package, limits: &Limits) -> Result<Opened> {
    let workbook = read_workbook(package, limits)?;
    let kept = kept_content(package, &workbook);
    let read_only = protection(&workbook);
    Ok(Opened {
        model: OfficeModel::Spreadsheet(model_of(&workbook)),
        kept,
        read_only,
        has_macros: false,
    })
}

fn kept_content(package: &Package, workbook: &Workbook) -> Vec<KeptContent> {
    let mut out = Vec::new();
    let names = package.names();
    for (prefix, feature) in [
        ("xl/charts/", "chart"),
        ("xl/drawings/", "drawing"),
        ("xl/media/", "image"),
        ("xl/pivotTables/", "pivot table"),
        ("xl/tables/", "table"),
        ("xl/comments", "comments"),
        ("xl/threadedComments/", "threaded comments"),
        ("xl/vbaProject", "macros"),
        ("xl/chartsheets/", "chart sheet"),
        ("xl/externalLinks/", "external link"),
        ("xl/slicers/", "slicer"),
    ] {
        let found: Vec<&String> = names.iter().filter(|n| n.starts_with(prefix)).collect();
        if let Some(first) = found.first() {
            out.push(KeptContent {
                part: (*first).clone(),
                feature: feature.to_owned(),
                count: found.len() as u64,
            });
        }
    }
    for sheet in &workbook.sheets {
        for (tag, feature) in [
            ("<conditionalFormatting", "conditional formatting"),
            ("<dataValidations", "data validation"),
            ("<autoFilter", "filter"),
            ("<hyperlinks", "hyperlinks"),
            ("<legacyDrawing", "comment drawing"),
        ] {
            let count = sheet.xml.matches(tag).count() as u64;
            if count > 0 {
                out.push(KeptContent {
                    part: sheet.part.clone(),
                    feature: feature.to_owned(),
                    count,
                });
            }
        }
    }
    out
}

fn protection(workbook: &Workbook) -> Option<String> {
    let locked = workbook
        .root
        .child("workbookProtection")
        .is_some_and(|p| matches!(p.attr("lockStructure"), Some("1" | "true")));
    if locked {
        return Some("workbook_protected".to_owned());
    }
    let sheet = workbook.sheets.iter().find(|s| {
        s.xml.contains("<sheetProtection")
            && s.xml.split("<sheetProtection").nth(1).is_some_and(|t| {
                let tag = t.split('>').next().unwrap_or_default();
                !tag.contains("sheet=\"0\"")
                    && !tag.contains("sheet=\"false\"")
                    && tag.contains("sheet=")
            })
    });
    sheet.map(|_| "sheet_protected".to_owned())
}

pub fn blank() -> Result<Vec<u8>> {
    crate::blank::zip_parts(&BLANK_PARTS)
}

const BLANK_PARTS: [(&str, &str); 6] = [
    (
        "[Content_Types].xml",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/></Types>",
    ),
    (
        "_rels/.rels",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>",
    ),
    (
        "xl/workbook.xml",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><bookViews><workbookView activeTab=\"0\"/></bookViews><sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>",
    ),
    (
        "xl/_rels/workbook.xml.rels",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>",
    ),
    (
        "xl/styles.xml",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Arial\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/></cellXfs></styleSheet>",
    ),
    (
        "xl/worksheets/sheet1.xml",
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetViews><sheetView workbookViewId=\"0\" tabSelected=\"1\"/></sheetViews><sheetData></sheetData></worksheet>",
    ),
];
