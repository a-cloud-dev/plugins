use super::theme::Palette;
use crate::model::{CfRule, CfStyle, ConditionalFormat};
use crate::xml::Element;

#[derive(Default)]
pub struct Dxfs {
    pub existing: Vec<CfStyle>,
}

impl Dxfs {
    pub fn read(root: &Element, palette: &Palette) -> Self {
        let existing = root
            .child("dxfs")
            .into_iter()
            .flat_map(Element::elements)
            .map(|dxf| dxf_style(dxf, palette))
            .collect();
        Self { existing }
    }

    pub fn style(&self, id: usize) -> Option<&CfStyle> {
        self.existing.get(id)
    }
}

fn dxf_style(dxf: &Element, palette: &Palette) -> CfStyle {
    let font = dxf.child("font");
    let bold = font
        .and_then(|f| f.child("b"))
        .map(|b| !matches!(b.attr("val"), Some("0" | "false")));
    let color = font
        .and_then(|f| f.child("color"))
        .and_then(|c| palette.resolve(c));
    let fill = dxf
        .child("fill")
        .and_then(|f| f.child("patternFill"))
        .and_then(|p| p.child("bgColor").or_else(|| p.child("fgColor")))
        .and_then(|c| palette.resolve(c));
    CfStyle { fill, color, bold }
}

const SUPPORTED_OPERATORS: [&str; 8] = [
    "greaterThan",
    "greaterThanOrEqual",
    "lessThan",
    "lessThanOrEqual",
    "equal",
    "notEqual",
    "between",
    "notBetween",
];

fn rule_of(element: &Element, dxfs: &Dxfs) -> Option<CfRule> {
    let style = element
        .attr("dxfId")
        .and_then(|v| v.parse::<usize>().ok())
        .and_then(|id| dxfs.style(id))
        .cloned()
        .unwrap_or_default();
    let formulas: Vec<String> = element
        .elements()
        .filter(|f| f.local_name() == "formula")
        .map(Element::text)
        .collect();
    match element.attr("type")? {
        "cellIs" => {
            let operator = element.attr("operator")?;
            SUPPORTED_OPERATORS.contains(&operator).then(|| CfRule {
                kind: "cellIs".into(),
                operator: Some(operator.to_owned()),
                formulas,
                text: None,
                style,
            })
        }
        "containsText" => Some(CfRule {
            kind: "containsText".into(),
            operator: None,
            formulas: Vec::new(),
            text: Some(element.attr("text")?.to_owned()),
            style,
        }),
        "duplicateValues" => Some(CfRule {
            kind: "duplicateValues".into(),
            operator: None,
            formulas: Vec::new(),
            text: None,
            style,
        }),
        _ => None,
    }
}

fn block_of(element: &Element, dxfs: &Dxfs) -> Option<ConditionalFormat> {
    let rules: Option<Vec<CfRule>> = element
        .elements()
        .filter(|r| r.local_name() == "cfRule")
        .map(|r| rule_of(r, dxfs))
        .collect();
    let rules = rules.filter(|r| !r.is_empty())?;
    Some(ConditionalFormat {
        range: element.attr("sqref")?.to_owned(),
        rules,
    })
}

pub fn read_conditional_formats(top: &Element, dxfs: &Dxfs) -> Vec<ConditionalFormat> {
    top.elements()
        .filter(|e| e.local_name() == "conditionalFormatting")
        .filter_map(|e| block_of(e, dxfs))
        .collect()
}
