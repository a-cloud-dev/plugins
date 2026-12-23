use std::fmt::Write;

use acloud::prelude::*;

use crate::dates;
use crate::issue::pack;

const FIRST_DAY: i64 = 25_569;
const HEAD: u8 = 1;
const DATE: u8 = 2;

pub const MEDIA: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

pub enum Cell {
    Text(String),
    Number(f64),
    Day(i64),
    Empty,
}

impl Cell {
    pub fn text(text: &str) -> Self {
        if text.is_empty() {
            Self::Empty
        } else {
            Self::Text(text.to_owned())
        }
    }

    pub fn date(text: Option<&str>) -> Self {
        text.and_then(dates::parse_date)
            .map_or(Self::Empty, Self::Day)
    }
}

pub struct Column {
    pub title: &'static str,
    pub width: u32,
}

const TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;

const ROOT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

const PARTS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="3"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/><xf numFmtId="14" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;

fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' | '\t' => out.push(letter),
            _ if letter.is_control() || matches!(letter, '\u{fffe}' | '\u{ffff}') => {}
            _ => out.push(letter),
        }
    }
    out
}

fn letter(at: usize) -> char {
    char::from(b'A' + u8::try_from(at.min(25)).unwrap_or_default())
}

fn text(out: &mut String, place: &str, style: u8, words: &str) -> std::fmt::Result {
    let words = plain(words);
    write!(
        out,
        r#"<c r="{place}" s="{style}" t="inlineStr"><is><t xml:space="preserve">{words}</t></is></c>"#
    )
}

fn line(out: &mut String, number: usize, cells: &[Cell]) -> std::fmt::Result {
    write!(out, r#"<row r="{number}">"#)?;
    for (at, cell) in cells.iter().enumerate() {
        let place = format!("{}{number}", letter(at));
        match cell {
            Cell::Text(words) => text(out, &place, 0, words)?,
            Cell::Number(value) => write!(out, r#"<c r="{place}"><v>{value}</v></c>"#)?,
            Cell::Day(seconds) => {
                let day = seconds.div_euclid(dates::DAY) + FIRST_DAY;
                write!(out, r#"<c r="{place}" s="{DATE}"><v>{day}</v></c>"#)?;
            }
            Cell::Empty => {}
        }
    }
    out.write_str("</row>")
}

fn sheet<const N: usize>(
    columns: &[Column; N],
    rows: &[[Cell; N]],
) -> std::result::Result<String, std::fmt::Error> {
    let mut out = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A2" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><cols>"#,
    );
    for (at, column) in columns.iter().enumerate() {
        let place = at + 1;
        let width = column.width;
        write!(
            out,
            r#"<col min="{place}" max="{place}" width="{width}" customWidth="1"/>"#
        )?;
    }
    out.write_str(r#"</cols><sheetData><row r="1">"#)?;
    for (at, column) in columns.iter().enumerate() {
        text(&mut out, &format!("{}1", letter(at)), HEAD, column.title)?;
    }
    out.write_str("</row>")?;
    for (at, cells) in rows.iter().enumerate() {
        line(&mut out, at + 2, cells)?;
    }
    let last = letter(N.saturating_sub(1));
    let end = rows.len() + 1;
    write!(
        out,
        r#"</sheetData><autoFilter ref="A1:{last}{end}"/></worksheet>"#
    )?;
    Ok(out)
}

fn book(name: &str) -> String {
    let name = plain(name);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="{name}" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    )
}

pub fn of<const N: usize>(
    name: &str,
    columns: &[Column; N],
    rows: &[[Cell; N]],
) -> Result<Vec<u8>> {
    let sheet = sheet(columns, rows).map_err(|error| Error::internal(error.to_string()))?;
    pack::bytes(&[
        ("[Content_Types].xml", TYPES.to_owned()),
        ("_rels/.rels", ROOT.to_owned()),
        ("xl/workbook.xml", book(name)),
        ("xl/_rels/workbook.xml.rels", PARTS.to_owned()),
        ("xl/styles.xml", STYLES.to_owned()),
        ("xl/worksheets/sheet1.xml", sheet),
    ])
}
