use crate::desk::Desk;
use crate::measures::shown;
use pdfcraft_engine::a11y::{Figure, Finding, Options, Rule, RuleResult, Status};
use pdfcraft_engine::{Document, Edit};
use serde::Deserialize;
use serde_json::{Value, json};

const MOST_PLACES: usize = 100;
const MOST_FIGURES: usize = 300;

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum AccessOrder {
    Tag,
    Language { code: String },
    Title { title: String },
    TabOrder,
    Fields,
    Describe { figure: u32, text: String },
    Decorate { figure: u32 },
}

impl AccessOrder {
    pub fn edit(self, desk: &Desk) -> Result<Edit, String> {
        let document = desk.document()?;
        Ok(match self {
            Self::Tag => tagged(document)?,
            Self::Language { code } => {
                document.accessibility_fix(Rule::PrimaryLanguage, Some(&code))?
            }
            Self::Title { title } => document.accessibility_fix(Rule::Title, Some(&title))?,
            Self::TabOrder => document.accessibility_fix(Rule::TabOrder, None)?,
            Self::Fields => Edit::AutoTagFormFields,
            Self::Describe { figure, text } => Edit::SetAltText {
                figure,
                alt: Some(text),
            },
            Self::Decorate { figure } => Edit::MarkDecorative { figure },
        })
    }
}

fn tagged(document: &Document) -> Result<Edit, String> {
    Ok(Edit::Batch {
        label: "Tag for screen readers".into(),
        edits: vec![
            Edit::AutoTagText,
            document.accessibility_fix(Rule::TabOrder, None)?,
        ],
    })
}

fn placed(document: &Document, page: Option<usize>, area: Option<[f64; 4]>) -> Value {
    let sheet = page.and_then(|page| document.info.pages.get(page));
    json!({
        "page": page,
        "box": sheet.zip(area).map(|(sheet, area)| shown(sheet, area)),
    })
}

fn place(document: &Document, finding: &Finding) -> Value {
    placed(document, finding.page, finding.bbox)
}

fn status(status: Status) -> &'static str {
    match status {
        Status::Passed => "passed",
        Status::Failed => "failed",
        Status::Manual => "manual",
        Status::Skipped => "skipped",
    }
}

fn judged(document: &Document, result: &RuleResult) -> Value {
    let places: Vec<Value> = result
        .findings
        .iter()
        .take(MOST_PLACES)
        .map(|finding| place(document, finding))
        .collect();
    json!({
        "rule": result.rule.id(),
        "status": status(result.status),
        "count": result.findings.len(),
        "places": places,
    })
}

fn figure(document: &Document, figure: &Figure) -> Value {
    let mut told = placed(document, figure.page, figure.bbox);
    told["figure"] = json!(figure.obj.num);
    told["text"] = json!(figure.alt);
    told
}

impl Desk {
    pub(crate) fn access(&self) -> Result<Value, String> {
        let document = self.document()?;
        let options = Options {
            rules: Rule::ALL.into_iter().collect(),
            pages: None,
        };
        let report = document
            .accessibility_check(&options)
            .ok_or("read_only: the file cannot be checked")?;
        let rules: Vec<Value> = report
            .results
            .iter()
            .map(|result| judged(document, result))
            .collect();
        let figures: Vec<Value> = document
            .figures()
            .iter()
            .take(MOST_FIGURES)
            .map(|found| figure(document, found))
            .collect();
        Ok(json!({
            "rules": rules,
            "figures": figures,
            "language": document.initial_view().language,
        }))
    }
}
