use acloud_core::Cloud;
use acloud_core::wiki::{Role, Space, SpaceFields, SpaceStarter, blank_document};
use serde_json::{Value, json};
use sqlx::PgPool;
use tempfile::TempDir;

pub struct World {
    pub cloud: Cloud,
    pub db: PgPool,
    pub _dir: TempDir,
}

pub fn world(db: PgPool) -> World {
    let dir = tempfile::tempdir().expect("tempdir");
    let cloud = Cloud::with_pool(db.clone(), dir.path()).expect("cloud");
    World {
        cloud,
        db,
        _dir: dir,
    }
}

pub async fn user(world: &World, username: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO users (username, display_name, password, created_at) VALUES ($1, $1, 'x', 0) RETURNING id",
    )
    .bind(username)
    .fetch_one(&world.db)
    .await
    .expect("user")
}

pub async fn group(world: &World, name: &str, members: &[i64]) -> i64 {
    let group = world.cloud.groups.create(name).await.expect("group");
    world
        .cloud
        .groups
        .set_members(group.id, members)
        .await
        .expect("members");
    group.id
}

pub fn fields(key: &str, name: &str) -> SpaceFields {
    SpaceFields {
        key: key.to_owned(),
        name: name.to_owned(),
        color: "#1a73e8".to_owned(),
        ..SpaceFields::default()
    }
}

pub async fn space(world: &World, owner: i64, key: &str) -> Space {
    world
        .cloud
        .wiki
        .create_space(owner, &fields(key, key), SpaceStarter::Blank, "en")
        .await
        .expect("space")
}

pub fn doc_with(text: &str) -> Value {
    let mut model = blank_document();
    model["doc"]["content"] =
        json!([{"type": "paragraph", "content": [{"type": "text", "text": text}]}]);
    model
}

pub async fn published(
    world: &World,
    user: i64,
    space: i64,
    parent: Option<i64>,
    title: &str,
    text: &str,
) -> i64 {
    let page = world
        .cloud
        .wiki
        .create_page(user, space, parent, title, None, "en")
        .await
        .expect("page");
    world
        .cloud
        .wiki
        .publish(user, page, None, Some(doc_with(text)), None, "")
        .await
        .expect("publish");
    page
}

pub async fn grant(world: &World, admin: i64, space: i64, user: i64, role: Role) {
    world
        .cloud
        .wiki
        .set_space_grant(
            admin,
            space,
            &acloud_core::wiki::Grantee::User(user),
            Some(role),
        )
        .await
        .expect("grant");
}

pub async fn site_admin(world: &World, username: &str) -> i64 {
    let id = user(world, username).await;
    sqlx::query("UPDATE users SET is_admin = TRUE WHERE id = $1")
        .bind(id)
        .execute(&world.db)
        .await
        .expect("admin");
    id
}

pub async fn set_default_rule(world: &World, admin: i64, enabled: bool) {
    let rules = world.cloud.iam.list_rules(admin).await.expect("rules");
    let rule = rules
        .into_iter()
        .find(|rule| rule.builtin.as_deref() == Some("wiki.restrict-admins-only"))
        .expect("default rule");
    let mut fields = acloud_core::iam::RuleFields {
        name: rule.name,
        description: rule.description,
        effect: rule.effect,
        actions: rule.actions,
        principal: rule.principal,
        scope: rule.scope,
        condition: rule.condition,
        enabled,
    };
    fields.enabled = enabled;
    world
        .cloud
        .iam
        .update_rule(admin, rule.id, &fields)
        .await
        .expect("update");
}
