use serde_json::Value;

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct SpaceInput {
    #[validate(required.message("required"), max_length(10).message("max_length::max"))]
    pub key: String,
    #[validate(required.message("required"), max_length(120).message("max_length::max"))]
    pub name: String,
    #[validate(max_length(1000).message("max_length::max"))]
    pub description: Option<String>,
    pub emoji: Option<String>,
    pub color: Option<String>,
    pub default_role: Option<String>,
    pub starter: Option<String>,
    pub locale: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct GrantInput {
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
    pub role: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct NewPageInput {
    pub parent_id: Option<i64>,
    #[validate(max_length(200).message("max_length::max"))]
    pub title: Option<String>,
    pub template: Option<String>,
    pub locale: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct DraftInput {
    #[validate(max_length(200).message("max_length::max"))]
    pub title: Option<String>,
    pub model: Value,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct PublishInput {
    #[validate(required.message("required"), max_length(200).message("max_length::max"))]
    pub title: String,
    pub model: Value,
    pub expected_version: Option<i32>,
    #[validate(max_length(300).message("max_length::max"))]
    pub summary: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct LocaleInput {
    #[validate(required.message("required"), max_length(10).message("max_length::max"))]
    pub locale: String,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct LookInput {
    #[validate(max_length(16).message("max_length::max"))]
    pub emoji: Option<String>,
    #[validate(max_length(32).message("max_length::max"))]
    pub cover: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct MoveInput {
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub before_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct CopyInput {
    pub space_id: i64,
    pub parent_id: Option<i64>,
    pub with_children: bool,
    pub locale: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct StateInput {
    #[validate(required.message("required"), one_of("current", "archived", "trashed"))]
    pub state: String,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct LabelsInput {
    pub labels: Vec<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct ToggleInput {
    pub on: bool,
    pub emoji: Option<String>,
}

#[laravel::input]
#[serde(rename_all = "camelCase")]
pub struct GranteeInput {
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct RestrictionsInput {
    pub view: Vec<GranteeInput>,
    pub edit: Vec<GranteeInput>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct CommentInput {
    pub parent_id: Option<i64>,
    #[validate(required.message("required"), max_length(10000).message("max_length::max"))]
    pub body: String,
    pub anchor: Option<Value>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct CommentUpdateInput {
    #[validate(max_length(10000).message("max_length::max"))]
    pub body: Option<String>,
    pub resolved: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct TemplateInput {
    #[validate(required.message("required"), max_length(200).message("max_length::max"))]
    pub title: String,
    #[validate(max_length(500).message("max_length::max"))]
    pub description: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct HomeInput {
    pub page_id: i64,
}
