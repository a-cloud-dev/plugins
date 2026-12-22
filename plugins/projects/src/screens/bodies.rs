use acloud::serde_json::Value;

use crate::issue::create::Draft;
use crate::issue::movement::MoveTo;
use crate::issue::patch::Patch;
use crate::issue::worklogs::WorklogInput;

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
    pub key: String,
}

#[acloud::data]
pub struct FileBody {
    pub file: i64,
    pub back: String,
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
    pub back: String,
}

#[acloud::data]
pub struct CommentBody {
    pub body: Value,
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
    },
}

#[acloud::data]
pub struct SprintBody {
    pub sprint: SprintOp,
    pub back: String,
}
