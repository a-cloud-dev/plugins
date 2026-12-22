use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn the_six_built_in_templates_create_pages_in_both_languages(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "TPL").await;
    let german = w.cloud.wiki.templates(ann, space.id, "de").await.unwrap();
    let english = w.cloud.wiki.templates(ann, space.id, "en").await.unwrap();
    assert_eq!(german.len(), 6);
    assert!(german.iter().any(|t| t.title == "Besprechungsnotizen"));
    assert!(english.iter().any(|t| t.title == "Meeting notes"));
    for (template, locale) in german
        .iter()
        .map(|t| (t, "de"))
        .chain(english.iter().map(|t| (t, "en")))
    {
        let page = w
            .cloud
            .wiki
            .create_page(ann, space.id, None, "", Some(&template.id), locale)
            .await
            .unwrap();
        let state = w.cloud.wiki.edit_state(ann, page).await.unwrap();
        assert_eq!(state.title, template.title);
        assert!(state.doc["doc"]["content"].as_array().unwrap().len() > 3);
        assert!(
            !has_empty_text(&state.doc["doc"]),
            "{} has an empty text node, which the editor refuses",
            template.title
        );
    }
    assert!(
        w.cloud
            .wiki
            .create_page(ann, space.id, None, "", Some("builtin:nope"), "de")
            .await
            .is_err()
    );
}

#[sqlx::test]
async fn pages_can_become_space_templates_that_are_not_shared_across_spaces(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let one = space(&w, ann, "ONE").await;
    let two = space(&w, ann, "TWO").await;
    let page = published(&w, ann, one.id, None, "Weekly", "agenda items").await;
    let id = w
        .cloud
        .wiki
        .save_as_template(ann, page, "Weekly sync", "every week")
        .await
        .unwrap();
    let list = w.cloud.wiki.templates(ann, one.id, "en").await.unwrap();
    let custom = list.iter().find(|t| t.custom).unwrap();
    assert_eq!(custom.title, "Weekly sync");
    let created = w
        .cloud
        .wiki
        .create_page(ann, one.id, None, "Week 12", Some(&custom.id), "en")
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .edit_state(ann, created)
            .await
            .unwrap()
            .doc
            .to_string()
            .contains("agenda items")
    );
    assert!(
        w.cloud
            .wiki
            .create_page(ann, two.id, None, "x", Some(&custom.id), "en")
            .await
            .is_err()
    );
    w.cloud.wiki.delete_template(ann, one.id, id).await.unwrap();
    assert!(
        w.cloud
            .wiki
            .templates(ann, one.id, "en")
            .await
            .unwrap()
            .iter()
            .all(|t| !t.custom)
    );
}

fn has_empty_text(node: &serde_json::Value) -> bool {
    let empty = node["type"] == "text" && node["text"].as_str().is_none_or(str::is_empty);
    empty
        || node["content"]
            .as_array()
            .is_some_and(|children| children.iter().any(has_empty_text))
}

#[sqlx::test]
async fn space_templates_can_be_renamed_by_editors_only_and_only_inside_their_space(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let bob = user(&w, "bob").await;
    let space = space(&w, ann, "REN").await;
    let other = crate::kit::space(&w, ann, "OTH").await;
    let page = space.home_page_id.unwrap();
    let id = w
        .cloud
        .wiki
        .save_as_template(ann, page, "Old", "")
        .await
        .unwrap();
    w.cloud
        .wiki
        .update_template(ann, space.id, id, "  New name ", "Plain")
        .await
        .unwrap();
    let listed = w.cloud.wiki.templates(ann, space.id, "en").await.unwrap();
    let found = listed.iter().find(|t| t.custom).unwrap();
    assert_eq!(found.title, "New name");
    assert_eq!(found.description, "Plain");
    assert!(
        w.cloud
            .wiki
            .update_template(ann, space.id, id, " ", "")
            .await
            .is_err()
    );
    assert!(
        w.cloud
            .wiki
            .update_template(bob, space.id, id, "Mine", "")
            .await
            .is_err()
    );
    assert!(
        w.cloud
            .wiki
            .update_template(ann, other.id, id, "Moved", "")
            .await
            .is_err()
    );
}
