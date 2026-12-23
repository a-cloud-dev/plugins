use crate::markup::escape;

pub const SPACES: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" \
xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"";
const HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
const KINDS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
const WORD: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const PAGE: &str = "<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
<w:pgMar w:top=\"1304\" w:right=\"1304\" w:bottom=\"1304\" w:left=\"1304\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr>";
const HEADINGS: [(u8, u8); 6] = [(1, 36), (2, 30), (3, 26), (4, 24), (5, 22), (6, 22)];
const SIGNS: [&str; 3] = ["•", "◦", "▪"];

pub fn types() -> String {
    let part = |name: &str, kind: &str| {
        format!("<Override PartName=\"/word/{name}.xml\" ContentType=\"{WORD}.{kind}+xml\"/>")
    };
    let plain: String = [
        (
            "rels",
            "application/vnd.openxmlformats-package.relationships+xml",
        ),
        ("xml", "application/xml"),
        ("png", "image/png"),
        ("jpeg", "image/jpeg"),
        ("gif", "image/gif"),
    ]
    .iter()
    .map(|(end, kind)| format!("<Default Extension=\"{end}\" ContentType=\"{kind}\"/>"))
    .collect();
    format!(
        "{HEAD}<Types xmlns=\"{PACKAGE}/content-types\">{plain}{}{}{}\
         <Override PartName=\"/docProps/core.xml\" ContentType=\"application/vnd.openxmlformats-package.core-properties+xml\"/></Types>",
        part("document", "document.main"),
        part("styles", "styles"),
        part("numbering", "numbering"),
    )
}

pub fn link(id: usize, kind: &str, target: &str, is_far: bool) -> String {
    let mode = if is_far {
        " TargetMode=\"External\""
    } else {
        ""
    };
    format!(
        "<Relationship Id=\"r{id}\" Type=\"{KINDS}/{kind}\" Target=\"{}\"{mode}/>",
        escape(target)
    )
}

fn links(inside: &str) -> String {
    format!("{HEAD}<Relationships xmlns=\"{PACKAGE}/relationships\">{inside}</Relationships>")
}

pub fn package_links() -> String {
    let core = format!(
        "<Relationship Id=\"r2\" Type=\"{PACKAGE}/relationships/metadata/core-properties\" Target=\"docProps/core.xml\"/>"
    );
    links(&(link(1, "officeDocument", "word/document.xml", false) + &core))
}

pub fn document_links(own: &[String]) -> String {
    let fixed =
        link(1, "styles", "styles.xml", false) + &link(2, "numbering", "numbering.xml", false);
    links(&(fixed + &own.concat()))
}

pub fn document(body: &str) -> String {
    format!("{HEAD}<w:document {SPACES}><w:body>{body}{PAGE}</w:body></w:document>")
}

pub fn core(title: &str) -> String {
    format!(
        "{HEAD}<cp:coreProperties xmlns:cp=\"{PACKAGE}/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title></cp:coreProperties>",
        escape(title)
    )
}

fn style(id: &str, name: &str, shape: &str, look: &str) -> String {
    format!(
        "<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/><w:basedOn w:val=\"Normal\"/><w:pPr>{shape}</w:pPr><w:rPr>{look}</w:rPr></w:style>"
    )
}

pub fn styles(language: &str) -> String {
    let mut all = style(
        "Title",
        "Title",
        "<w:spacing w:after=\"240\"/>",
        "<w:b/><w:sz w:val=\"48\"/>",
    );
    for (level, size) in HEADINGS {
        let shape = format!(
            "<w:keepNext/><w:spacing w:before=\"280\" w:after=\"100\"/><w:outlineLvl w:val=\"{}\"/>",
            level - 1
        );
        let look = format!("<w:b/><w:sz w:val=\"{size}\"/>");
        all += &style(
            &format!("Heading{level}"),
            &format!("heading {level}"),
            &shape,
            &look,
        );
        let shape = format!(
            "<w:spacing w:after=\"40\"/><w:ind w:left=\"{}\"/>",
            240 * u32::from(level - 1)
        );
        all += &style(&format!("TOC{level}"), &format!("toc {level}"), &shape, "");
    }
    all += &style(
        "SourceCode",
        "Source Code",
        "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F6F8FA\"/><w:spacing w:after=\"0\"/>",
        "<w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\" w:cs=\"Consolas\"/><w:noProof/><w:sz w:val=\"19\"/>",
    );
    format!(
        "{HEAD}<w:styles {SPACES}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/><w:lang w:val=\"{language}\"/></w:rPr></w:rPrDefault>\
         <w:pPrDefault><w:pPr><w:spacing w:after=\"140\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>\
         <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
         <w:style w:type=\"character\" w:styleId=\"Hyperlink\"><w:name w:val=\"Hyperlink\"/><w:rPr><w:color w:val=\"0B57D0\"/><w:u w:val=\"single\"/></w:rPr></w:style>{all}</w:styles>"
    )
}

fn level(at: usize, is_numbered: bool) -> String {
    let (kind, sign) = if is_numbered {
        let kind = ["decimal", "lowerLetter", "lowerRoman"][at % 3];
        (kind, format!("%{}.", at + 1))
    } else {
        ("bullet", SIGNS[at % 3].to_owned())
    };
    format!(
        "<w:lvl w:ilvl=\"{at}\"><w:start w:val=\"1\"/><w:numFmt w:val=\"{kind}\"/><w:lvlText w:val=\"{sign}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{}\" w:hanging=\"360\"/></w:pPr></w:lvl>",
        720 + 360 * at
    )
}

pub fn numbering(ordered: usize) -> String {
    let kind = |id: u8, is_numbered: bool| {
        let levels: String = (0..9).map(|at| level(at, is_numbered)).collect();
        format!(
            "<w:abstractNum w:abstractNumId=\"{id}\"><w:multiLevelType w:val=\"multilevel\"/>{levels}</w:abstractNum>"
        )
    };
    let again: String = (0..9)
        .map(|at| {
            format!("<w:lvlOverride w:ilvl=\"{at}\"><w:startOverride w:val=\"1\"/></w:lvlOverride>")
        })
        .collect();
    let lists: String = (2..ordered + 2)
        .map(|id| format!("<w:num w:numId=\"{id}\"><w:abstractNumId w:val=\"1\"/>{again}</w:num>"))
        .collect();
    format!(
        "{HEAD}<w:numbering {SPACES}>{}{}<w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>{lists}</w:numbering>",
        kind(0, false),
        kind(1, true)
    )
}
