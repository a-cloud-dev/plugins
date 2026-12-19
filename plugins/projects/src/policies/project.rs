use acloud_core::Cloud;
use acloud_core::iam::catalogue::{PROJECT_ADMIN, PROJECT_EDIT, PROJECT_VIEW};
use acloud_core::iam::{Decision, Resource};
use laravel::auth::{Access, policy};

use crate::http::Result;
use crate::support::Account;

pub struct ProjectAccess {
    pub view: Decision,
    pub edit: Decision,
    pub administer: Decision,
}

impl ProjectAccess {
    pub async fn load(cloud: &Cloud, user: i64, project: i64) -> Result<Self> {
        let mut decisions = cloud
            .iam
            .decide_all(
                user,
                &[PROJECT_VIEW, PROJECT_EDIT, PROJECT_ADMIN],
                Resource::project(project),
            )
            .await?
            .into_iter();
        let mut next = || decisions.next().ok_or_else(|| acloud_core::Error::NotFound);
        Ok(Self {
            view: next()?,
            edit: next()?,
            administer: next()?,
        })
    }
}

fn judge(decision: &Decision, refusal: &'static str) -> Access {
    if decision.hidden {
        Access::deny_as_not_found()
    } else if decision.allowed {
        Access::allow()
    } else {
        Access::deny(refusal)
    }
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub fn view(_user: &Account, access: &ProjectAccess) -> Access {
        judge(&access.view, "You may not see this project.")
    }

    pub fn edit(_user: &Account, access: &ProjectAccess) -> Access {
        judge(&access.edit, "Your role in this project is read-only.")
    }

    pub fn administer(_user: &Account, access: &ProjectAccess) -> Access {
        judge(
            &access.administer,
            "Only project administrators may do this.",
        )
    }
}
