use acloud_api as api;
use acloud_core::editing::{Member, Op, Role};

pub const fn permission(role: Role) -> api::OfficePermission {
    match role {
        Role::Edit => api::OfficePermission::Edit,
        Role::View => api::OfficePermission::View,
    }
}

pub fn participant(member: &Member) -> api::CollabParticipant {
    api::CollabParticipant {
        user_id: member.user_id,
        connection: member.connection.clone(),
        name: member.name.clone(),
        color: member.color.clone(),
        avatar: member.avatar.clone(),
        permission: permission(member.role),
        focus: member
            .focus
            .clone()
            .and_then(|value| serde_json::from_value(value).ok()),
    }
}

pub fn op_event(op: Op) -> api::CollabEvent {
    api::CollabEvent::Op {
        seq: op.seq,
        base_seq: op.base_seq,
        client_op_id: op.client_op_id,
        connection: op.connection,
        user_id: op.user_id,
        command: op.command,
        params: op.params,
    }
}

pub trait Core<T> {
    fn core(self) -> laravel::Result<T>;
}

impl<T> Core<T> for acloud_core::Result<T> {
    fn core(self) -> laravel::Result<T> {
        self.map_err(|error| crate::http::Failure::from(error).into())
    }
}
