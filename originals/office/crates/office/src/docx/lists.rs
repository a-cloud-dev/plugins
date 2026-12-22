use super::ctx::{Ctx, NewList};
use crate::content_types::ensure_override;
use crate::error::{OfficeError, Result};
use crate::package::Package;
use crate::rels::resolve_target;

const NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const NUMBERING_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml";
const NUMBERING_REL: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering";

fn abstract_num(list: &NewList) -> String {
    let (ordered, id) = (list.ordered, list.id);
    let mut out = format!(
        "<w:abstractNum w:abstractNumId=\"{id}\"><w:multiLevelType w:val=\"hybridMultilevel\"/>"
    );
    for level in 0..9 {
        let start = if i64::from(level) == list.level {
            list.start
        } else {
            1
        };
        let (format, text) = if ordered {
            ("decimal".to_owned(), format!("%{}.", level + 1))
        } else {
            ("bullet".to_owned(), "\u{2022}".to_owned())
        };
        let left = 720 * (level + 1);
        out.push_str(&format!(
            "<w:lvl w:ilvl=\"{level}\"><w:start w:val=\"{start}\"/><w:numFmt w:val=\"{format}\"/><w:lvlText w:val=\"{text}\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"{left}\" w:hanging=\"360\"/></w:pPr></w:lvl>"
        ));
    }
    out.push_str("</w:abstractNum>");
    out
}

fn definitions(lists: &[NewList]) -> (String, String) {
    let abstracts: String = lists.iter().map(abstract_num).collect();
    let nums: String = lists
        .iter()
        .map(|list| {
            let id = list.id;
            format!("<w:num w:numId=\"{id}\"><w:abstractNumId w:val=\"{id}\"/></w:num>")
        })
        .collect();
    (abstracts, nums)
}

pub fn add_lists(package: &mut Package, ctx: &mut Ctx) -> Result<()> {
    if ctx.new_lists.is_empty() {
        return Ok(());
    }
    let (abstracts, nums) = definitions(&ctx.new_lists);
    let existing = ctx
        .rels
        .first_of("numbering")
        .map(|rel| resolve_target(&ctx.part, &rel.target));
    let Some(name) = existing.filter(|name| package.contains(name)) else {
        let part = "word/numbering.xml";
        let xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:numbering xmlns:w=\"{NS}\">{abstracts}{nums}</w:numbering>"
        );
        package.set(part, xml.into_bytes())?;
        ensure_override(package, part, NUMBERING_TYPE)?;
        ctx.rels.internal_id(NUMBERING_REL, "numbering.xml");
        return Ok(());
    };
    let text = package.read_text(&name)?;
    let end = text
        .rfind("</w:numbering>")
        .ok_or_else(|| OfficeError::Package("numbering part".into()))?;
    let first_num = text.find("<w:num ").unwrap_or(end);
    let mut updated = String::new();
    updated.push_str(&text[..first_num]);
    updated.push_str(&abstracts);
    updated.push_str(&text[first_num..end]);
    updated.push_str(&nums);
    updated.push_str(&text[end..]);
    package.set(&name, updated.into_bytes())
}

const DOCUMENT: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><w:body><w:p/><w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>";

const STYLES: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Arial\" w:hAnsi=\"Arial\"/><w:sz w:val=\"22\"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"360\" w:after=\"120\"/><w:outlineLvl w:val=\"0\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"40\"/></w:rPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"280\" w:after=\"80\"/><w:outlineLvl w:val=\"1\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr></w:style><w:style w:type=\"paragraph\" w:styleId=\"Heading3\"><w:name w:val=\"heading 3\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"80\"/><w:outlineLvl w:val=\"2\"/></w:pPr><w:rPr><w:b/><w:sz w:val=\"28\"/></w:rPr></w:style></w:styles>";

pub fn blank_document() -> Result<Vec<u8>> {
    let parts: [(&str, &str); 5] = [
        (
            "[Content_Types].xml",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>",
        ),
        (
            "_rels/.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>",
        ),
        (
            "word/_rels/document.xml.rels",
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>",
        ),
        ("word/document.xml", DOCUMENT),
        ("word/styles.xml", STYLES),
    ];
    crate::blank::zip_parts(&parts)
}
