use crate::comments::{CommentOrder, State};
use crate::desk::Desk;
use crate::measures::{area, color, point};
use pdfcraft_engine::{Edit, ReviewState};

impl CommentOrder {
    pub(crate) fn changed(self, desk: &Desk) -> Result<Edit, String> {
        let author = desk.person.clone();
        Ok(match self {
            Self::Write { page, index, text } => Edit::SetAnnotationContents { page, index, text },
            Self::Answer { page, index, text } => Edit::ReplyToAnnotation {
                page,
                index,
                text,
                author,
            },
            Self::State { page, index, state } => Edit::SetAnnotationStatus {
                page,
                index,
                state: state.into(),
                author,
            },
            Self::Tick { page, index, to } => Edit::MarkAnnotation {
                page,
                index,
                marked: to,
                author,
            },
            Self::Lock { page, index, to } => Edit::LockAnnotation {
                page,
                index,
                locked: to,
            },
            other => other.moved(desk)?,
        })
    }

    fn moved(self, desk: &Desk) -> Result<Edit, String> {
        Ok(match self {
            Self::Move { page, index, by } => {
                let sheet = desk.sheet(page)?;
                let (from, to) = (point(sheet, [0.0, 0.0]), point(sheet, by));
                Edit::MoveAnnotation {
                    page,
                    index,
                    dx: to[0] - from[0],
                    dy: to[1] - from[1],
                }
            }
            Self::Size {
                page,
                index,
                area: place,
            } => Edit::ResizeAnnotation {
                page,
                index,
                rect: area(desk.sheet(page)?, place),
            },
            Self::Look {
                page,
                index,
                color: tint,
                opacity,
                width,
            } => Edit::StyleAnnotation {
                page,
                index,
                color: tint.as_deref().and_then(color),
                opacity,
                width,
                endings: None,
            },
            Self::Erase {
                page,
                index,
                path,
                radius,
            } => {
                let sheet = desk.sheet(page)?;
                Edit::EraseInk {
                    page,
                    index,
                    path: path.into_iter().map(|at| point(sheet, at)).collect(),
                    radius,
                }
            }
            Self::Remove { page, index } => Edit::DeleteAnnotation { page, index },
            _ => return Err("the order is not a change".into()),
        })
    }
}

impl From<State> for ReviewState {
    fn from(state: State) -> Self {
        match state {
            State::None => Self::None,
            State::Accepted => Self::Accepted,
            State::Rejected => Self::Rejected,
            State::Cancelled => Self::Cancelled,
            State::Completed => Self::Completed,
        }
    }
}
