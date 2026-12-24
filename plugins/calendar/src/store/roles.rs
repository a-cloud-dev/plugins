#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Busy,
    View,
    Edit,
    Manage,
    Owner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Full,
    Masked,
    Hidden,
}

const ACTIONS: [&str; 4] = ["busy", "view", "edit", "share"];

const STEPS: [(Role, &str); 4] = [
    (Role::Manage, "share"),
    (Role::Edit, "edit"),
    (Role::View, "view"),
    (Role::Busy, "busy"),
];

impl Role {
    pub fn of(actions: &[String]) -> Option<Self> {
        STEPS
            .iter()
            .find(|(_, action)| actions.iter().any(|held| held == action))
            .map(|(role, _)| *role)
    }

    pub fn actions(self) -> &'static [&'static str] {
        match self {
            Self::Busy => &ACTIONS[..1],
            Self::View => &ACTIONS[..2],
            Self::Edit => &ACTIONS[..3],
            Self::Manage | Self::Owner => &ACTIONS,
        }
    }

    pub fn can_write(self) -> bool {
        self >= Self::Edit
    }

    pub fn can_manage(self) -> bool {
        self >= Self::Manage
    }

    pub fn sees_details(self) -> bool {
        self >= Self::View
    }

    pub fn sight(self, class: &str) -> Sight {
        match (self, class) {
            (Self::Owner, _) => Sight::Full,
            (Self::Busy, _) | (_, "CONFIDENTIAL") => Sight::Masked,
            (_, "PRIVATE") => Sight::Hidden,
            _ => Sight::Full,
        }
    }
}
