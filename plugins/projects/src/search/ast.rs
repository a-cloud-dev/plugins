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
    AffectedVersion,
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
    Security,
    Team,
    Points,
    Watcher,
    Rank,
    Flagged,
    Archived,
    Voter,
    Comment,
    Pull,
    Build,
    Commit,
    Branch,
    Own(usize),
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
            "affectedversion" => Self::AffectedVersion,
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
            "level" | "security" => Self::Security,
            "team" => Self::Team,
            "parent" | "epic" | "epiclink" => Self::Parent,
            "points" | "storypoints" => Self::Points,
            "watcher" => Self::Watcher,
            "rank" => Self::Rank,
            "flagged" => Self::Flagged,
            "archived" => Self::Archived,
            "voter" => Self::Voter,
            "comment" => Self::Comment,
            "pullrequest" | "mergerequest" => Self::Pull,
            "build" | "pipeline" => Self::Build,
            "commit" => Self::Commit,
            "branch" => Self::Branch,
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
    EndOfWeek,
    StartOfMonth,
    EndOfMonth,
    StartOfYear,
    EndOfYear,
    OpenSprints,
    FutureSprints,
    ClosedSprints,
    ReleasedVersions,
    UnreleasedVersions,
    LinkedIssues,
    WatchedIssues,
    VotedIssues,
    IssueHistory,
}

impl Func {
    pub fn lookup(name: &str) -> Option<Self> {
        Some(match name.to_lowercase().as_str() {
            "currentuser" => Self::CurrentUser,
            "now" => Self::Now,
            "startofday" => Self::StartOfDay,
            "endofday" => Self::EndOfDay,
            "startofweek" => Self::StartOfWeek,
            "endofweek" => Self::EndOfWeek,
            "startofmonth" => Self::StartOfMonth,
            "endofmonth" => Self::EndOfMonth,
            "startofyear" => Self::StartOfYear,
            "endofyear" => Self::EndOfYear,
            "opensprints" => Self::OpenSprints,
            "futuresprints" => Self::FutureSprints,
            "closedsprints" => Self::ClosedSprints,
            "releasedversions" => Self::ReleasedVersions,
            "unreleasedversions" => Self::UnreleasedVersions,
            "linkedissues" => Self::LinkedIssues,
            "watchedissues" => Self::WatchedIssues,
            "votedissues" => Self::VotedIssues,
            "issuehistory" => Self::IssueHistory,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Func(Func, String),
    Empty,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct When {
    pub from: Option<(Value, bool)>,
    pub until: Option<(Value, bool)>,
    pub by: Vec<Value>,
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
    Was {
        field: Field,
        values: Vec<Value>,
        negate: bool,
        when: When,
    },
    Changed {
        field: Field,
        from: Vec<Value>,
        to: Vec<Value>,
        when: When,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Order {
    pub field: Field,
    pub descending: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Query {
    pub own: Vec<String>,
    pub filter: Option<Expr>,
    pub order: Vec<Order>,
}
