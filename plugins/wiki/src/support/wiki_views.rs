use acloud_api as api;
use acloud_core::wiki::{
    Comment, DraftState, GrantView, Grantee, Hit, PageNode, PageView, PersonRef, RecentPage,
    Restriction, Role, Space, TemplateInfo, TrashEntry, VersionInfo,
};
use serde::de::DeserializeOwned;

use crate::http::{Failure, Result};

pub fn parse_body<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    serde_json::from_slice(bytes)
        .map_err(|error| Failure::invalid("body", format!("invalid:{error}")))
}

pub fn locale(requested: Option<&str>) -> String {
    requested.unwrap_or("en").to_owned()
}

pub fn role(rank: i32) -> api::WikiRole {
    match Role::from_rank(rank) {
        Some(Role::Admin) => api::WikiRole::Admin,
        Some(Role::Edit) => api::WikiRole::Edit,
        Some(Role::Comment) => api::WikiRole::Comment,
        _ => api::WikiRole::View,
    }
}

pub fn grantee(user: Option<i64>, group: Option<i64>) -> Result<Grantee> {
    match (user, group) {
        (Some(id), None) => Ok(Grantee::User(id)),
        (None, Some(id)) => Ok(Grantee::Group(id)),
        _ => Err(Failure::invalid("grantee", "name a person or a group")),
    }
}

pub fn person(found: &PersonRef) -> api::WikiPerson {
    api::WikiPerson {
        id: found.id,
        name: found.name.clone(),
    }
}

pub fn space(found: &Space) -> api::WikiSpaceView {
    api::WikiSpaceView {
        id: found.id,
        key: found.key.clone(),
        name: found.name.clone(),
        description: found.description.clone(),
        emoji: found.emoji.clone(),
        color: found.color.clone(),
        personal: found.kind == "personal",
        archived: found.state == "archived",
        default_role: found.default_role.map(|rank| role(i32::from(rank))),
        home_page_id: found.home_page_id,
        role: role(found.role),
        starred: found.starred,
        watching: found.watching,
    }
}

pub fn node(found: &PageNode) -> api::WikiNode {
    api::WikiNode {
        id: found.id,
        space_id: found.space_id,
        parent_id: found.parent_id,
        title: found.title.clone(),
        emoji: found.emoji.clone(),
        has_children: found.has_children,
        published: found.published,
    }
}

pub fn nodes(found: &[PageNode]) -> Vec<api::WikiNode> {
    found.iter().map(node).collect()
}

pub fn page(found: PageView) -> api::WikiPageView {
    api::WikiPageView {
        id: found.id,
        space_id: found.space_id,
        parent_id: found.parent_id,
        title: found.title,
        emoji: found.emoji,
        cover: found.cover,
        owner: person(&found.owner),
        state: found.state,
        role: role(found.role),
        published: found.published,
        version: found.version,
        model: found.doc,
        created_at: found.created_at,
        last_editor: found.last_editor.as_ref().map(person),
        last_edited_at: found.last_edited_at,
        has_draft: found.has_draft,
        starred: found.starred,
        watching: found.watching,
        labels: found.labels,
        reactions: found
            .reactions
            .into_iter()
            .map(|r| api::WikiReaction {
                emoji: r.emoji,
                count: r.count,
                mine: r.mine,
            })
            .collect(),
        viewers: found.viewers,
        restricted: found.restricted,
        backlinks: nodes(&found.backlinks),
    }
}

pub fn draft(found: DraftState) -> api::WikiDraftView {
    api::WikiDraftView {
        title: found.title,
        model: found.doc,
        base_version: found.base_number,
        version: found.version,
        from_draft: found.from_draft,
        updated_at: found.updated_at,
    }
}

pub fn version(found: &VersionInfo) -> api::WikiVersionView {
    api::WikiVersionView {
        number: found.number,
        title: found.title.clone(),
        author: found
            .author_id
            .zip(found.author.clone())
            .map(|(id, name)| api::WikiPerson { id, name }),
        created_at: found.created_at,
        summary: found.summary.clone(),
    }
}

pub fn comment(found: Comment) -> api::WikiComment {
    api::WikiComment {
        id: found.id,
        parent_id: found.parent_id,
        author: found
            .author_id
            .zip(found.author)
            .map(|(id, name)| api::WikiPerson { id, name }),
        body: found.body,
        anchor: found.anchor,
        resolved_at: found.resolved_at,
        resolved_by: found.resolved_by,
        created_at: found.created_at,
        edited_at: found.edited_at,
    }
}

pub fn grant(found: &GrantView) -> api::WikiGrant {
    api::WikiGrant {
        id: found.id,
        user_id: found.user_id,
        group_id: found.group_id,
        name: found.name.clone(),
        role: role(i32::from(found.role)),
    }
}

pub fn restriction(found: Restriction) -> api::WikiRestriction {
    api::WikiRestriction {
        kind: found.kind,
        user_id: found.user_id,
        group_id: found.group_id,
        name: found.name,
    }
}

pub fn hit(found: Hit) -> api::WikiPageHit {
    api::WikiPageHit {
        id: found.id,
        space_id: found.space_id,
        space_key: found.space_key,
        space_name: found.space_name,
        title: found.title,
        emoji: found.emoji,
        excerpt: found.excerpt,
        last_editor: found.last_editor,
        last_edited_at: found.last_edited_at,
    }
}

pub fn recent(found: RecentPage) -> api::WikiRecent {
    api::WikiRecent {
        id: found.id,
        space_id: found.space_id,
        space_key: found.space_key,
        space_name: found.space_name,
        title: found.title,
        emoji: found.emoji,
        at: found.at,
        editor: found.editor,
    }
}

pub fn template(found: TemplateInfo) -> api::WikiTemplate {
    api::WikiTemplate {
        id: found.id,
        title: found.title,
        emoji: found.emoji,
        description: found.description,
        custom: found.custom,
    }
}

pub fn trash(found: TrashEntry) -> api::WikiTrashEntry {
    api::WikiTrashEntry {
        id: found.id,
        title: found.title,
        emoji: found.emoji,
        at: found.state_at,
    }
}
