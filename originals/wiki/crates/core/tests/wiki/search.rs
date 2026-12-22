use acloud_core::secret::unix_now;
use acloud_core::wiki::{HitFilter, Role};
use sqlx::PgPool;

use crate::kit::*;

#[sqlx::test]
async fn search_finds_titles_and_bodies_by_prefix_and_ranks_titles_first(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "S").await;
    published(
        &w,
        ann,
        space.id,
        None,
        "Onboarding checklist",
        "welcome to the company",
    )
    .await;
    published(
        &w,
        ann,
        space.id,
        None,
        "Handbook",
        "the onboarding process takes a week",
    )
    .await;
    published(&w, ann, space.id, None, "Other", "nothing relevant").await;
    let hits = w
        .cloud
        .wiki
        .search(ann, "onboard", &HitFilter::default(), 10)
        .await
        .unwrap();
    assert_eq!(
        hits.iter().map(|h| h.title.as_str()).collect::<Vec<_>>(),
        ["Onboarding checklist", "Handbook"]
    );
    assert!(hits[1].excerpt.contains('\u{1}'));
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "welcome company", &HitFilter::default(), 10)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        w.cloud
            .wiki
            .search(ann, "   ", &HitFilter::default(), 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        w.cloud
            .wiki
            .search(ann, &"x".repeat(300), &HitFilter::default(), 10)
            .await
            .is_err()
    );
    let picked = w.cloud.wiki.find_pages(ann, "hand", 5).await.unwrap();
    assert_eq!(picked.len(), 1);
}

#[sqlx::test]
async fn search_filters_by_space_label_author_and_date_and_ignores_trash_and_drafts(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let one = space(&w, ann, "ONE").await;
    let two = space(&w, ann, "TWO").await;
    grant(&w, ann, one.id, ben, Role::Edit).await;
    grant(&w, ann, two.id, ben, Role::Edit).await;
    let a = published(&w, ann, one.id, None, "Alpha report", "quarterly").await;
    let b = published(&w, ben, two.id, None, "Beta report", "quarterly").await;
    let _ = b;
    w.cloud
        .wiki
        .set_labels(ann, a, &["finance".into()])
        .await
        .unwrap();
    let all = w
        .cloud
        .wiki
        .search(ann, "report", &HitFilter::default(), 10)
        .await
        .unwrap();
    assert_eq!(all.len(), 2);
    let by_space = HitFilter {
        space_id: Some(one.id),
        ..HitFilter::default()
    };
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "report", &by_space, 10)
            .await
            .unwrap()
            .len(),
        1
    );
    let by_label = HitFilter {
        label: Some("finance".into()),
        ..HitFilter::default()
    };
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "report", &by_label, 10)
            .await
            .unwrap()[0]
            .title,
        "Alpha report"
    );
    let by_author = HitFilter {
        author_id: Some(ben),
        ..HitFilter::default()
    };
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "report", &by_author, 10)
            .await
            .unwrap()[0]
            .title,
        "Beta report"
    );
    let future = HitFilter {
        since: Some(unix_now() + 3600),
        ..HitFilter::default()
    };
    assert!(
        w.cloud
            .wiki
            .search(ann, "report", &future, 10)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "", &by_label, 10)
            .await
            .unwrap()
            .len(),
        1
    );
    w.cloud.wiki.set_state(ann, a, "trashed").await.unwrap();
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "report", &HitFilter::default(), 10)
            .await
            .unwrap()
            .len(),
        1
    );
    let draft = w
        .cloud
        .wiki
        .create_page(ann, one.id, None, "Gamma report", None, "en")
        .await
        .unwrap();
    w.cloud
        .wiki
        .save_draft(ann, draft, "Gamma report", &doc_with("report"))
        .await
        .unwrap();
    assert_eq!(
        w.cloud
            .wiki
            .search(ann, "report", &HitFilter::default(), 10)
            .await
            .unwrap()
            .len(),
        1
    );
}

#[sqlx::test]
async fn embedded_issues_and_files_are_searchable_by_their_names(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "S").await;
    let page = w
        .cloud
        .wiki
        .create_page(ann, space.id, None, "Release plan", None, "en")
        .await
        .unwrap();
    let mut model = doc_with("");
    model["doc"]["content"] = serde_json::json!([
        {"type": "issueEmbed", "attrs": {"key": "WEB-12", "title": "Login fails", "href": "/projects/WEB/issues/WEB-12"}},
        {"type": "fileEmbed", "attrs": {"name": "roadmap.pdf", "href": "/files/1"}}
    ]);
    w.cloud
        .wiki
        .publish(ann, page, None, Some(model), None, "")
        .await
        .unwrap();
    for needle in ["login", "roadmap"] {
        let hits = w
            .cloud
            .wiki
            .search(ann, needle, &HitFilter::default(), 10)
            .await
            .unwrap();
        assert_eq!(hits.len(), 1, "{needle}");
    }
}
