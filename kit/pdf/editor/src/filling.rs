use crate::comments::Look;
use crate::desk::Desk;
use crate::drawing::{added, lines};
use crate::measures::{Area, Point, area, point};
use crate::orders::{Payload, needed};
use crate::wants::{Wants, Works, limits};
use pdfcraft_engine::{
    Edit, FieldProps, FieldValue, FillMark, NewField, Shape, SignatureImage, field_flags,
    typed_signature_shape,
};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Sign {
    Check,
    Cross,
    Dot,
    Line,
}

#[derive(Deserialize)]
#[serde(tag = "as", rename_all = "camelCase")]
pub enum Kind {
    Text {
        #[serde(default)]
        many: bool,
    },
    Date,
    Check,
    Radio {
        group: Option<String>,
        value: String,
    },
    Choice {
        options: Vec<String>,
        #[serde(default)]
        editable: bool,
    },
    List {
        options: Vec<String>,
        #[serde(default)]
        several: bool,
    },
    Button {
        caption: String,
    },
    Signature,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Traits {
    name: Option<String>,
    hint: Option<String>,
    read_only: Option<bool>,
    needed: Option<bool>,
    many_lines: Option<bool>,
    most: Option<usize>,
    unlimited: bool,
    options: Option<Vec<String>>,
    size: Option<f64>,
    secret: Option<bool>,
    comb: Option<bool>,
    several: Option<bool>,
    editable: Option<bool>,
    value: Option<String>,
    wants: Option<Wants>,
    limits: Option<[Option<f64>; 2]>,
    works: Option<Works>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum FormOrder {
    Write {
        name: String,
        text: String,
    },
    Choose {
        name: String,
        values: Vec<String>,
    },
    Tick {
        name: String,
        to: bool,
    },
    Pick {
        name: String,
        place: usize,
    },
    Reset {
        names: Option<Vec<String>>,
    },
    Add {
        page: usize,
        area: Area,
        kind: Kind,
        name: Option<String>,
    },
    Change {
        name: String,
        traits: Traits,
    },
    Place {
        name: String,
        place: usize,
        page: usize,
        area: Area,
    },
    Remove {
        name: String,
    },
    Type {
        page: usize,
        area: Area,
        text: String,
        size: f64,
        #[serde(default)]
        look: Look,
    },
    Stroke {
        page: usize,
        area: Area,
        sign: Sign,
        #[serde(default)]
        look: Look,
    },
    Sign {
        page: usize,
        strokes: Vec<Vec<Point>>,
        #[serde(default)]
        look: Look,
    },
    SignTyped {
        page: usize,
        at: Point,
        text: String,
        height: f64,
        #[serde(default)]
        look: Look,
    },
    SignPicture {
        page: usize,
        at: Point,
        #[serde(default)]
        short: bool,
    },
    Bake {
        comments: bool,
        fields: bool,
    },
}

impl FormOrder {
    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::Write { name, text } => Edit::SetFieldValue {
                name,
                value: FieldValue::Text(text),
            },
            Self::Choose { name, values } => Edit::SetFieldValue {
                name,
                value: FieldValue::Choice(values),
            },
            Self::Tick { name, to } => Edit::SetFieldValue {
                name,
                value: FieldValue::Check(to),
            },
            Self::Pick { name, place } => Edit::SetFieldValue {
                name,
                value: FieldValue::Widget(place),
            },
            Self::Reset { names } => Edit::ResetForm { names },
            Self::Add {
                page,
                area: place,
                kind,
                name,
            } => Edit::AddField {
                page,
                rect: area(desk.sheet(page)?, place),
                kind: kind.into(),
                name,
            },
            Self::Change { name, mut traits } => {
                let works = traits.works.take();
                let works = works.map(|works| works.read(desk, &name)).transpose()?;
                let mut props = FieldProps::from(traits);
                props.calculate = works;
                Edit::SetFieldProps {
                    name,
                    props: Box::new(props),
                }
            }
            Self::Place {
                name,
                place,
                page,
                area: new,
            } => {
                let rect = Some((place, area(desk.sheet(page)?, new)));
                Edit::SetFieldProps {
                    name,
                    props: Box::new(FieldProps {
                        rect,
                        ..FieldProps::default()
                    }),
                }
            }
            Self::Remove { name } => Edit::DeleteField { name },
            Self::Bake { comments, fields } => Edit::Flatten { comments, fields },
            other => other.written(desk, payload)?,
        })
    }

    fn written(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::Type {
                page,
                area: place,
                text,
                size,
                look,
            } => {
                let shape = Shape::Typewriter {
                    rect: area(desk.sheet(page)?, place),
                    font_size: size.clamp(4.0, 200.0),
                };
                Ok(added(desk, page, shape, look.style(), text))
            }
            Self::Stroke {
                page,
                area: place,
                sign,
                look,
            } => {
                let shape = Shape::Mark {
                    rect: area(desk.sheet(page)?, place),
                    mark: sign.into(),
                };
                Ok(added(desk, page, shape, look.style(), String::new()))
            }
            Self::Sign {
                page,
                strokes,
                look,
            } => {
                let strokes = lines(desk, page, strokes)?;
                Ok(added(
                    desk,
                    page,
                    Shape::Signature { strokes },
                    look.style(),
                    String::new(),
                ))
            }
            other => other.signed(desk, payload),
        }
    }

    fn signed(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::SignTyped {
                page,
                at,
                text,
                height,
                look,
            } => {
                let sheet = desk.sheet(page)?;
                let shape = typed_signature_shape(
                    point(sheet, at),
                    &text,
                    height,
                    i64::from(sheet.rotation),
                )
                .ok_or("the name cannot be written")?;
                Ok(added(desk, page, shape, look.style(), String::new()))
            }
            Self::SignPicture { page, at, short } => {
                let sheet = desk.sheet(page)?;
                let picture = SignatureImage::from_bytes(&needed(payload)?)
                    .map_err(|error| error.to_string())?;
                let edit = picture.edit(page, sheet, point(sheet, at), short, &desk.person);
                edit.ok_or_else(|| "the picture cannot be placed there".to_string())
            }
            _ => Err("the order is not known".into()),
        }
    }
}

impl From<Sign> for FillMark {
    fn from(sign: Sign) -> Self {
        match sign {
            Sign::Check => Self::Check,
            Sign::Cross => Self::Cross,
            Sign::Dot => Self::Dot,
            Sign::Line => Self::Line,
        }
    }
}

impl From<Kind> for NewField {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Text { many } => Self::Text { multiline: many },
            Kind::Date => Self::Date,
            Kind::Check => Self::CheckBox,
            Kind::Radio { group, value } => Self::Radio {
                group,
                export: value,
            },
            Kind::Choice { options, editable } => Self::Combo { options, editable },
            Kind::List { options, several } => Self::List {
                options,
                multi: several,
            },
            Kind::Button { caption } => Self::Button { caption },
            Kind::Signature => Self::Signature,
        }
    }
}

impl From<Traits> for FieldProps {
    fn from(traits: Traits) -> Self {
        let flags = [
            (field_flags::PASSWORD, traits.secret),
            (field_flags::COMB, traits.comb),
            (field_flags::MULTI_SELECT, traits.several),
            (field_flags::EDIT, traits.editable),
        ];
        Self {
            name: traits.name,
            tooltip: traits.hint,
            read_only: traits.read_only,
            required: traits.needed,
            multiline: traits.many_lines,
            max_len: if traits.unlimited {
                Some(None)
            } else {
                traits.most.map(Some)
            },
            options: traits.options,
            font_size: traits.size,
            flags: flags
                .into_iter()
                .filter_map(|(flag, on)| on.map(|on| (flag, on)))
                .collect(),
            default_value: traits.value.map(Some),
            format: traits.wants.map(Into::into),
            validate: traits.limits.map(limits),
            ..Self::default()
        }
    }
}
