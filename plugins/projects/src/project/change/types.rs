use crate::project::gate::Gate;
use crate::project::layout::Layout;
use crate::secrecy::LevelInput;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ColumnInput {
    pub name: String,
    #[serde(default)]
    pub wip_limit: Option<i32>,
    #[serde(default)]
    pub status_ids: Vec<i64>,
}

#[acloud::data]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ConfigChange {
    Follow {
        #[serde(default)]
        project: Option<String>,
    },
    SetSecurity {
        level: LevelInput,
    },
    DeleteSecurity {
        id: i64,
    },
    AddStatus {
        name: String,
        category: String,
        #[serde(default)]
        at: Option<(f64, f64)>,
    },
    PlaceStatus {
        id: Option<i64>,
        at: (f64, f64),
    },
    RenameStatus {
        id: i64,
        name: String,
        category: String,
    },
    DeleteStatus {
        id: i64,
        #[serde(default)]
        heir: Option<i64>,
    },
    OwnWorkflow {
        type_id: i64,
        own: bool,
    },
    AddTransition {
        name: String,
        #[serde(default)]
        type_id: Option<i64>,
        #[serde(default)]
        from_status_id: Option<i64>,
        to_status_id: i64,
    },
    RemoveTransition {
        id: i64,
    },
    SetGate {
        id: i64,
        gate: Gate,
    },
    SetColumns {
        columns: Vec<ColumnInput>,
        #[serde(default)]
        board: Option<i64>,
    },
    AddType {
        name: String,
        icon: String,
        color: String,
        level: i32,
    },
    EditType {
        id: i64,
        name: String,
        #[serde(default)]
        layout: Layout,
    },
    DeleteType {
        id: i64,
    },
    AddComponent {
        name: String,
    },
    EditComponent {
        id: i64,
        name: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        lead_id: Option<String>,
        #[serde(default)]
        assigns: bool,
    },
    DeleteComponent {
        id: i64,
    },
    AddVersion {
        name: String,
        #[serde(default)]
        start_date: Option<String>,
        #[serde(default)]
        release_date: Option<String>,
        #[serde(default)]
        description: String,
        #[serde(default)]
        team: Option<Team>,
    },
    ReleaseVersion {
        id: i64,
        released: bool,
        #[serde(default)]
        move_to: Option<i64>,
        #[serde(default)]
        release_date: Option<String>,
    },
    DeleteVersion {
        id: i64,
    },
    UpdateVersion {
        id: i64,
        name: String,
        #[serde(default)]
        start_date: Option<String>,
        #[serde(default)]
        release_date: Option<String>,
        description: String,
        #[serde(default)]
        team: Option<Team>,
    },
    ArchiveVersion {
        id: i64,
        archived: bool,
    },
    AddField {
        name: String,
        kind: String,
        #[serde(default)]
        options: Vec<String>,
    },
    EditField {
        id: i64,
        name: String,
        #[serde(default)]
        options: Vec<Renamed>,
    },
    DeleteField {
        id: i64,
    },
}

#[acloud::data]
pub struct Renamed {
    pub name: String,
    #[serde(default)]
    pub was: Option<String>,
}

#[acloud::data]
#[derive(Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Team {
    pub driver_id: Option<String>,
    pub approvers: Vec<String>,
}

impl ConfigChange {
    pub fn is_shared(&self) -> bool {
        matches!(
            self,
            Self::AddStatus { .. }
                | Self::PlaceStatus { .. }
                | Self::RenameStatus { .. }
                | Self::DeleteStatus { .. }
                | Self::OwnWorkflow { .. }
                | Self::AddTransition { .. }
                | Self::RemoveTransition { .. }
                | Self::SetGate { .. }
                | Self::AddType { .. }
                | Self::EditType { .. }
                | Self::DeleteType { .. }
                | Self::AddField { .. }
                | Self::EditField { .. }
                | Self::DeleteField { .. }
        )
    }
}

impl From<crate::project::config::ColumnView> for ColumnInput {
    fn from(column: crate::project::config::ColumnView) -> Self {
        Self {
            name: column.name,
            wip_limit: column.wip_limit,
            status_ids: column.status_ids,
        }
    }
}
