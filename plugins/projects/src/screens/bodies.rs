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
