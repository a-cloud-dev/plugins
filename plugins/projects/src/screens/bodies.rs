use acloud::serde_json::Value;

use crate::dashboard::change::DashboardChange;
use crate::issue::Loaded;
use crate::issue::bulk::Bulk;
use crate::issue::create::Draft;
use crate::issue::movement::MoveTo;
use crate::issue::patch::Patch;
use crate::issue::worklogs::WorklogInput;
use crate::planning::backlog::BacklogAsked;
use crate::planning::setup::BoardInput;
use crate::project::UpdateProject;
use crate::project::change::ConfigChange;
use crate::project::members::SetMember;
use crate::rules::RuleInput;
use crate::search::filters::FilterInput;

#[acloud::data]
pub struct Listing {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub archived: String,
}

#[acloud::data]
pub struct Open {
    #[serde(default)]
    pub issue: String,
}

#[acloud::data]
pub struct BacklogOpen {
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub epic: String,
    #[serde(default)]
    pub version: i64,
    #[serde(default)]
    pub shown: i64,
    #[serde(default)]
    pub keep: String,
}

impl From<&BacklogOpen> for BacklogAsked {
    fn from(open: &BacklogOpen) -> Self {
        Self {
            text: open.text.clone(),
            mine: open.mine,
            epic: open.epic.clone(),
            version: open.version,
            shown: open.shown,
        }
    }
}

#[acloud::data]
pub struct BoardOpen {
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub board: Option<i64>,
    #[serde(default)]
    pub quick: String,
    #[serde(default)]
    pub only: String,
}

#[acloud::data]
pub struct BoardBody {
    pub board: BoardInput,
    #[serde(default)]
    pub back: String,
}

#[acloud::data]
pub struct BoardMade {
    pub id: i64,
}

#[acloud::data]
pub struct Back {
    pub back: String,
}

#[acloud::data]
pub struct Starred {
    pub starred: bool,
    pub back: String,
}

#[acloud::data]
pub struct NewIssueBody {
    pub issue: Draft,
}

#[acloud::data]
pub struct Created {
    pub id: i64,
    pub key: String,
}

#[acloud::data]
pub struct MoveBody {
    pub to: MoveTo,
    pub back: String,
}

#[acloud::data]
pub struct PatchBody {
    pub patch: Patch,
    pub back: String,
}

#[acloud::data]
pub struct Watching {
    pub watching: bool,
    #[serde(default)]
    pub person: Option<String>,
    pub back: String,
}

#[acloud::data]
pub struct Voting {
    pub voted: bool,
    pub back: String,
}

pub fn created(made: &Loaded) -> Created {
    Created {
        id: made.issue.id.get(),
        key: format!("{}-{}", made.project.key, made.issue.number),
    }
}

#[acloud::data]
pub struct Reacting {
    pub sign: String,
    pub given: bool,
    pub back: String,
}

#[acloud::data]
pub struct CommentBody {
    pub body: Value,
    #[serde(default)]
    pub audience: Option<i32>,
    pub back: String,
}

#[acloud::data]
pub struct LinkBody {
    pub issue: String,
    pub kind: String,
    pub back: String,
}

#[acloud::data]
pub struct WorklogBody {
    pub entry: WorklogInput,
    pub back: String,
}

#[acloud::data]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SprintOp {
    Create,
    Rename {
        id: i64,
        name: String,
        goal: String,
        #[serde(default)]
        capacity: Option<f64>,
        #[serde(default, deserialize_with = "crate::input::nullable")]
        span: Option<Option<crate::planning::sprints::Span>>,
    },
    Remove {
        id: i64,
    },
    Start {
        id: i64,
        name: String,
        goal: String,
        starts_at: i64,
        ends_at: i64,
    },
    Complete {
        id: i64,
        #[serde(default)]
        move_to: Option<i64>,
        #[serde(default)]
        into_new: bool,
    },
    Reopen {
        id: i64,
        ends_at: i64,
    },
}

#[acloud::data]
pub struct SprintBody {
    pub sprint: SprintOp,
    pub back: String,
}

#[acloud::data]
pub struct Asked {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub offset: usize,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub export: String,
    #[serde(default)]
    pub keep: String,
}

#[acloud::data]
pub struct Words {
    #[serde(default)]
    pub q: String,
}

#[acloud::data]
pub struct Range {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub sprint: Option<i64>,
    #[serde(default)]
    pub days: Option<i64>,
}

#[acloud::data]
pub struct BulkBody {
    pub bulk: Bulk,
}

#[acloud::data]
pub struct FilterBody {
    pub filter: FilterInput,
}

#[acloud::data]
pub struct DashboardOpen {
    #[serde(default)]
    pub id: Option<i64>,
    #[serde(default)]
    pub wall: bool,
}

#[acloud::data]
pub struct DashboardBody {
    pub change: DashboardChange,
    pub back: String,
}

#[acloud::data]
pub struct ChangeBody {
    pub change: ConfigChange,
    pub back: String,
}

#[acloud::data]
pub struct ProjectBody {
    pub project: UpdateProject,
    pub back: String,
}

#[acloud::data]
pub struct MemberBody {
    pub member: SetMember,
    pub back: String,
}

#[acloud::data]
pub struct RuleBody {
    pub rule: RuleInput,
    pub back: String,
}

#[acloud::data]
pub struct ImportBody {
    pub word: String,
    pub back: String,
}
