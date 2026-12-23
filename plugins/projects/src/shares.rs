use acloud::directory;
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource};

use crate::access;
use crate::fail;
use crate::tables::{Dashboard, SavedFilter, SavedPlan};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ShareInput {
    #[serde(default)]
    pub user_id: Option<String>,
    #[serde(default)]
    pub group_id: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ShareView {
    pub id: i64,
    pub user_id: Option<String>,
    pub group_id: Option<String>,
    pub everyone: bool,
    pub name: String,
}

fn owned(kind: &str, id: i64) -> Result<Resource> {
    let person = access::person();
    let found = match kind {
        "filter" => SavedFilter::find(Id::from(id))?
            .filter(|filter| filter.owner_id == person)
            .map(|filter| filter.resource()),
        "dashboard" => Dashboard::find(Id::from(id))?
            .filter(|dashboard| dashboard.owner_id == person)
            .map(|dashboard| dashboard.resource()),
        "plan" => SavedPlan::find(Id::from(id))?
            .filter(|plan| plan.owner_id == person)
            .map(|plan| plan.resource()),
        _ => None,
    };
    found.ok_or_else(fail::not_found)
}

pub fn list(kind: &str, id: i64) -> Result<Vec<ShareView>> {
    let shares = owned(kind, id)?.shares()?;
    let wanted = shares.iter().map(|s| s.grantee.clone());
    let wanted: Vec<Grantee> = wanted.filter(|who| !access::is_everyone(who)).collect();
    let parties = directory::lookup(&wanted)?;
    let named = |grantee: &Grantee| {
        let party = parties.iter().find(|party| party.grantee() == *grantee);
        party.map_or_else(String::new, |party| party.name.clone())
    };
    Ok(shares
        .into_iter()
        .map(|share| {
            let name = named(&share.grantee);
            let (user_id, group_id) = access::party(&share.grantee);
            ShareView {
                id: share.id,
                user_id,
                group_id,
                everyone: access::is_everyone(&share.grantee),
                name,
            }
        })
        .collect())
}

pub fn add(kind: &str, id: i64, input: ShareInput) -> Result<Vec<ShareView>> {
    let thing = owned(kind, id)?;
    let grantee = access::grantee(input.user_id, input.group_id)?;
    if directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
        return Err(fail::invalid(
            "This person or group does not exist.",
            "Diese Person oder Gruppe gibt es nicht.",
        ));
    }
    thing.share(&grantee, &["view"])?;
    list(kind, id)
}

pub fn drop(kind: &str, id: i64, share: i64) -> Result<Vec<ShareView>> {
    if !owned(kind, id)?.shares()?.iter().any(|s| s.id == share) {
        return Err(fail::not_found());
    }
    sharing::revoke(share)?;
    list(kind, id)
}
