use std::fmt::Write;

use acloud::prelude::*;

use super::pack;

pub enum Cell {
    Text(String),
    Number(f64),
}

const MOST_IN_CELL: usize = 32_000;

const BOLD: &str = r#"<c s="1" t="inlineStr"><is><t xml:space="preserve">"#;

const NORMAL: &str = r#"<c t="inlineStr"><is><t xml:space="preserve">"#;

const TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;

const ROOT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

const BOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;

const PARTS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;

const BEGIN: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><sheetFormatPr defaultRowHeight="15" defaultColWidth="22"/><sheetData>"#;

fn plain(out: &mut String, text: &str) {
    let mut rest = text;
    if text.len() > MOST_IN_CELL {
        let end = text.char_indices().nth(MOST_IN_CELL);
        rest = end.map_or(text, |(end, _)| &text[..end]);
    }
    let is_special = |byte: u8| {
        (byte < b' ' && byte != b'\n' && byte != b'\t') || b"&<>\x7f\xef".contains(&byte)
    };
    while let Some(place) = rest.bytes().position(is_special) {
        out.push_str(&rest[..place]);
        let sign = rest[place..].chars().next().unwrap_or_default();
        match sign {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ if sign.is_control() || matches!(sign, '\u{fffe}' | '\u{ffff}') => {}
            _ => out.push(sign),
        }
        rest = &rest[place + sign.len_utf8()..];
    }
    out.push_str(rest);
}

fn text(out: &mut String, begin: &str, words: &str) {
    out.push_str(begin);
    plain(out, words);
    out.push_str("</t></is></c>");
}

pub fn begun(head: &[String]) -> String {
    let mut out = String::from(BEGIN);
    out.push_str("<row>");
    for title in head {
        text(&mut out, BOLD, title);
    }
    out.push_str("</row>");
    out
}

pub fn row(out: &mut String, row: &[Cell]) -> Result<()> {
    out.push_str("<row>");
    for cell in row {
        match cell {
            Cell::Text(words) if words.is_empty() => out.push_str("<c/>"),
            Cell::Text(words) => text(out, NORMAL, words),
            Cell::Number(number) => {
                write!(out, "<c><v>{number}</v></c>").map_err(pack::too_large)?;
            }
        }
    }
    out.push_str("</row>");
    Ok(())
}

pub fn ended(mut drawn: String) -> Result<Vec<u8>> {
    drawn.push_str("</sheetData></worksheet>");
    let parts = [
        ("[Content_Types].xml", TYPES),
        ("_rels/.rels", ROOT),
        ("xl/workbook.xml", BOOK),
        ("xl/_rels/workbook.xml.rels", PARTS),
        ("xl/styles.xml", STYLES),
        ("xl/worksheets/sheet1.xml", &drawn),
    ];
    pack::of(&parts).map_err(pack::too_large)
}
