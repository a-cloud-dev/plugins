use serde_json::{Value, json};

use crate::Lock;
use crate::package::Package;

struct Kind {
    name: &'static str,
    parts: &'static [&'static str],
    marks: &'static [&'static str],
}

const fn kind(
    name: &'static str,
    parts: &'static [&'static str],
    marks: &'static [&'static str],
) -> Kind {
    Kind { name, parts, marks }
}

const TEXT: &[&str] = &["word/document", "word/header", "word/footer", "content.xml"];
const DRAWN: &[&str] = &[
    "xl/drawings/drawing",
    "ppt/slides/slide",
    "word/document",
    "word/header",
    "word/footer",
    "content.xml",
];
const SHEETS: &[&str] = &["xl/worksheets/"];

const KINDS: &[Kind] = &[
    kind(
        "pictures",
        DRAWN,
        &[
            "<xdr:pic>",
            "<xdr:pic ",
            "<p:pic>",
            "<pic:pic",
            "<draw:image ",
        ],
    ),
    kind(
        "shapes",
        DRAWN,
        &[
            "<xdr:sp ",
            "<xdr:sp>",
            "<xdr:cxnSp ",
            "<xdr:cxnSp>",
            "<p:sp>",
            "<p:sp ",
            "<p:cxnSp>",
        ],
    ),
    kind(
        "charts",
        &["xl/charts/chart", "ppt/charts/chart", "word/charts/chart"],
        &["<c:chart>"],
    ),
    kind("pivots", &["xl/pivotTables/"], &["<pivotTableDefinition"]),
    kind("rules", SHEETS, &["<cfRule ", "<x14:cfRule "]),
    kind(
        "checks",
        SHEETS,
        &["<dataValidation ", "<x14:dataValidation "],
    ),
    kind(
        "tables",
        &[
            "xl/tables/",
            "ppt/slides/slide",
            "word/document",
            "content.xml",
        ],
        &["<table ", "<a:tbl>", "<w:tbl>", "<table:table "],
    ),
    kind(
        "comments",
        &[
            "xl/comments",
            "word/comments",
            "ppt/comments/",
            "content.xml",
        ],
        &[
            "<comment ",
            "<w:comment ",
            "<p:cm ",
            "<p188:cm ",
            "<office:annotation ",
        ],
    ),
    kind("equations", TEXT, &["<m:oMath>"]),
    kind(
        "notes",
        TEXT,
        &[
            "<w:footnoteReference ",
            "<w:endnoteReference ",
            "<text:note ",
        ],
    ),
    kind("changes", TEXT, &["<w:ins ", "<w:del "]),
    kind(
        "notesPages",
        &["ppt/notesSlides/notesSlide"],
        &[
            "<p:sp>",
            "<p:sp ",
            "<p:pic>",
            "<p:graphicFrame>",
            "<p:cxnSp>",
        ],
    ),
    kind(
        "slicers",
        &["xl/slicers/", "xl/timelines/"],
        &["<slicer ", "<timeline "],
    ),
    kind("animations", &["ppt/slides/slide"], &["<p:timing"]),
];

const LOCKED: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0];
const CHARTS: &str = "xl/charts/chart";
const PIVOT: &str = "<c:pivotSource>";
const LOOK: &str = "<c:txPr>";
const BESIDES: [&str; 2] = ["macros", "pivotLooks"];
const MACROS: &[&str] = &["vbaProject.bin", "jsaProject.bin"];

fn count(content: &[u8], mark: &str) -> usize {
    let mark = mark.as_bytes();
    let mut found = 0;
    let mut at = 0;
    while let Some(step) = content[at..].iter().position(|byte| *byte == b'<') {
        at += step;
        if content[at..].starts_with(mark) {
            found += 1;
        }
        at += 1;
    }
    found
}

fn counts(bytes: &[u8]) -> Option<Vec<usize>> {
    let mut package = Package::open(bytes)?;
    let mut held = vec![0; KINDS.len() + BESIDES.len()];
    for name in package.names() {
        let path = name.replace('\\', "/");
        if MACROS.iter().any(|end| path.ends_with(end)) {
            held[KINDS.len()] += 1;
        }
        let wanted: Vec<usize> = (0..KINDS.len())
            .filter(|kind| KINDS[*kind].parts.iter().any(|part| path.starts_with(part)))
            .collect();
        if wanted.is_empty() || !path.ends_with(".xml") {
            continue;
        }
        let content = package.read(&name)?;
        if path.starts_with(CHARTS) && count(&content, PIVOT) > 0 {
            held[KINDS.len() + 1] += count(&content, LOOK).min(1);
        }
        for kind in wanted {
            held[kind] += KINDS[kind]
                .marks
                .iter()
                .map(|mark| count(&content, mark))
                .sum::<usize>();
        }
    }
    Some(held)
}

fn dropped(before: &[u8], after: &[u8]) -> Vec<Value> {
    let (Some(before), Some(after)) = (counts(before), counts(after)) else {
        return Vec::new();
    };
    let names = KINDS.iter().map(|kind| kind.name).chain(BESIDES);
    names
        .zip(before.iter().zip(&after))
        .filter(|(_, (before, after))| before > after)
        .map(|(name, (before, after))| json!({ "kind": name, "count": before - after }))
        .collect()
}

pub fn losses(before: &[u8], after: &[u8], lock: Option<&Lock>) -> Value {
    let is_open = before.starts_with(LOCKED) && !after.starts_with(LOCKED);
    let password = is_open.then(|| json!({ "kind": "password", "count": 1 }));
    let plain = |bytes| Lock::again(lock, bytes);
    let others = match (plain(before), plain(after)) {
        (Ok(before), Ok(after)) => dropped(&before, &after),
        _ => Vec::new(),
    };
    others.into_iter().chain(password).collect()
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use zip::ZipWriter;
    use zip::result::ZipResult;
    use zip::write::SimpleFileOptions;

    use super::*;

    fn package(parts: &[(&str, &str)]) -> ZipResult<Vec<u8>> {
        let mut out = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in parts {
            out.start_file(*name, SimpleFileOptions::default())?;
            out.write_all(content.as_bytes())?;
        }
        Ok(out.finish()?.into_inner())
    }

    #[test]
    fn what_a_save_drops_is_named_and_counted() -> ZipResult<()> {
        let drawing = "xl/drawings/drawing1.xml";
        let before = package(&[
            (drawing, "<a><xdr:pic><xdr:pic macro=\"\"/><xdr:sp></a>"),
            ("xl/vbaProject.bin", "x"),
        ])?;
        let after = package(&[(drawing, "<a><xdr:pic></a>")])?;
        assert_eq!(
            losses(&before, &after, None),
            json!([
                { "kind": "pictures", "count": 1 },
                { "kind": "shapes", "count": 1 },
                { "kind": "macros", "count": 1 },
            ])
        );
        assert_eq!(losses(&after, &before, None), json!([]));
        Ok(())
    }

    #[test]
    fn slicers_and_timelines_that_a_save_drops_are_named() -> ZipResult<()> {
        let before = package(&[
            (
                "xl/slicers/slicer1.xml",
                "<slicers><slicer name=\"A\"/></slicers>",
            ),
            (
                "xl/timelines/timeline1.xml",
                "<timelines><timeline name=\"B\"/></timelines>",
            ),
        ])?;
        let after = package(&[("xl/workbook.xml", "<workbook/>")])?;
        assert_eq!(
            losses(&before, &after, None),
            json!([{ "kind": "slicers", "count": 2 }])
        );
        Ok(())
    }

    #[test]
    fn the_look_of_a_pivot_chart_that_is_drawn_anew_is_named() -> ZipResult<()> {
        let part = "xl/charts/chart1.xml";
        let look = "<c:txPr><a:bodyPr/></c:txPr>";
        let pivot = "<c:pivotSource><c:name>P</c:name></c:pivotSource>";
        let formatted = package(&[(part, &format!("<x>{pivot}{look}</x>"))])?;
        let bare = package(&[(part, &format!("<x>{pivot}</x>"))])?;
        assert_eq!(
            losses(&formatted, &bare, None),
            json!([{ "kind": "pivotLooks", "count": 1 }])
        );
        assert_eq!(losses(&formatted, &formatted, None), json!([]));
        let plain = package(&[(part, &format!("<x>{look}</x>"))])?;
        assert_eq!(losses(&plain, &bare, None), json!([]));
        Ok(())
    }

    #[test]
    fn plain_files_and_locked_files_are_told_apart() -> ZipResult<()> {
        let after = package(&[("word/document.xml", "<w:document/>")])?;
        assert_eq!(losses(b"a,b", b"a,b", None), json!([]));
        assert_eq!(
            losses(LOCKED, &after, None),
            json!([{ "kind": "password", "count": 1 }])
        );
        Ok(())
    }

    #[test]
    fn a_lock_hides_no_other_loss() -> Result<(), Box<dyn std::error::Error>> {
        let macros = package(&[("xl/workbook.xml", "<a/>"), ("xl/vbaProject.bin", "x")])?;
        let bare = package(&[("xl/workbook.xml", "<a/>")])?;
        let before = craft_offcrypto::encrypt(&macros, "x")?;
        let (_, lock) = Lock::of(&before, Some("x"))?;
        let after = Lock::on(lock.as_ref(), "a.xlsx", bare)?;
        let told = losses(&before, &after, lock.as_ref());
        assert_eq!(told, json!([{ "kind": "macros", "count": 1 }]));
        Ok(())
    }
}
