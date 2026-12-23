#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Project,
    Key,
    Type,
    Status,
    StatusCategory,
    Assignee,
    Reporter,
    Priority,
    Labels,
    Component,
    FixVersion,
    Sprint,
    Text,
    Summary,
    Description,
    Created,
    Updated,
    Resolved,
    Due,
    Start,
    Resolution,
    Parent,
    Points,
    Watcher,
    Rank,
    Flagged,
}

impl Field {
    pub fn lookup(name: &str) -> Option<Self> {
        Some(match name.to_lowercase().as_str() {
            "project" => Self::Project,
            "key" | "issuekey" | "id" => Self::Key,
            "type" | "issuetype" => Self::Type,
            "status" => Self::Status,
            "statuscategory" => Self::StatusCategory,
            "assignee" => Self::Assignee,
            "reporter" | "creator" => Self::Reporter,
            "priority" => Self::Priority,
            "label" | "labels" => Self::Labels,
            "component" => Self::Component,
            "fixversion" => Self::FixVersion,
            "sprint" => Self::Sprint,
            "text" => Self::Text,
            "summary" => Self::Summary,
            "description" => Self::Description,
            "created" => Self::Created,
            "updated" => Self::Updated,
            "resolved" => Self::Resolved,
            "due" | "duedate" => Self::Due,
            "start" | "startdate" => Self::Start,
            "resolution" => Self::Resolution,
            "parent" | "epic" | "epiclink" => Self::Parent,
            "points" | "storypoints" => Self::Points,
            "watcher" => Self::Watcher,
            "rank" => Self::Rank,
            "flagged" => Self::Flagged,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Contains,
    NotContains,
    Gt,
    Lt,
    Ge,
    Le,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Func {
    CurrentUser,
    Now,
    StartOfDay,
    EndOfDay,
    StartOfWeek,
    StartOfMonth,
    OpenSprints,
    FutureSprints,
    ClosedSprints,
}

impl Func {
    pub fn lookup(name: &str) -> Option<Self> {
        Some(match name.to_lowercase().as_str() {
            "currentuser" => Self::CurrentUser,
            "now" => Self::Now,
            "startofday" => Self::StartOfDay,
            "endofday" => Self::EndOfDay,
            "startofweek" => Self::StartOfWeek,
            "startofmonth" => Self::StartOfMonth,
            "opensprints" => Self::OpenSprints,
            "futuresprints" => Self::FutureSprints,
            "closedsprints" => Self::ClosedSprints,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Func(Func),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp {
        field: Field,
        op: Op,
        value: Value,
    },
    In {
        field: Field,
        values: Vec<Value>,
        negate: bool,
    },
    Empty {
        field: Field,
        negate: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub field: Field,
    pub descending: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub filter: Option<Expr>,
    pub order: Vec<Order>,
}
