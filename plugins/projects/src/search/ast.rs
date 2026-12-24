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
    LinkType,
    Watchers,
    Votes,
    Viewed,
    Files,
    Estimate,
    Remaining,
    Spent,
    Ratio,
    LoggedOn,
    LoggedBy,
    LoggedNote,
    Height,
    CategoryChanged,
    Filter,
    Own(usize),
}

impl Field {
    pub fn spelled(name: &str) -> Option<Self> {
        Self::lookup(&name.replace(' ', ""))
    }

    pub fn lookup(name: &str) -> Option<Self> {
        Some(match name.to_lowercase().as_str() {
            "project" => Self::Project,
            "key" | "issuekey" | "issue" | "id" => Self::Key,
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
            "resolved" | "resolutiondate" => Self::Resolved,
            "due" | "duedate" => Self::Due,
            "start" | "startdate" => Self::Start,
            "resolution" => Self::Resolution,
            "level" | "security" => Self::Security,
            "team" => Self::Team,
            "parent" | "epic" | "epiclink" | "parentepic" => Self::Parent,
            "points" | "storypoints" | "storypointestimate" => Self::Points,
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
            "issuelinktype" | "issuelink" => Self::LinkType,
            "watchers" => Self::Watchers,
            "votes" => Self::Votes,
            "lastviewed" => Self::Viewed,
            "attachments" | "attachment" => Self::Files,
            "originalestimate" | "timeoriginalestimate" => Self::Estimate,
            "remainingestimate" | "timeestimate" => Self::Remaining,
            "timespent" => Self::Spent,
            "workratio" => Self::Ratio,
            "worklogdate" => Self::LoggedOn,
            "worklogauthor" => Self::LoggedBy,
            "worklogcomment" => Self::LoggedNote,
            "hierarchylevel" => Self::Height,
            "statuscategorychangeddate" => Self::CategoryChanged,
            "filter" | "savedfilter" | "searchrequest" => Self::Filter,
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
    LatestReleased,
    EarliestUnreleased,
    ComponentsLed,
    SubTaskTypes,
    StandardTypes,
    ProjectsLed,
    ProjectsWithRole,
    UpdatedBy,
    ChildrenOf,
    CascadeOption,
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
            "latestreleasedversion" => Self::LatestReleased,
            "earliestunreleasedversion" => Self::EarliestUnreleased,
            "componentsleadbyuser" => Self::ComponentsLed,
            "subtaskissuetypes" => Self::SubTaskTypes,
            "standardissuetypes" => Self::StandardTypes,
            "projectsleadbyuser" => Self::ProjectsLed,
            "projectswhereuserhasrole" => Self::ProjectsWithRole,
            "updatedby" => Self::UpdatedBy,
            "childissuesof" | "portfoliochildissuesof" => Self::ChildrenOf,
            "cascadeoption" => Self::CascadeOption,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Func(Func, Vec<String>),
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
