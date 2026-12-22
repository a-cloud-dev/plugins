use acloud_core::Error;
use acloud_core::wiki::{Grantee, RestrictionSet, Role};
use bytes::Bytes;
use sqlx::PgPool;

use crate::kit::*;

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest of a generated test image";

fn chunks(data: &[u8]) -> impl futures_util::Stream<Item = Result<Bytes, std::io::Error>> {
    futures_util::stream::iter(vec![Ok(Bytes::copy_from_slice(data))])
}

async fn upload(w: &World, user: i64, page: i64, name: &str, mime: &str, data: &[u8]) -> i64 {
    w.cloud
        .wiki
        .store_attachment(user, page, name, mime, chunks(data))
        .await
        .expect("attachment")
        .id
}

#[sqlx::test]
async fn editors_attach_files_and_readers_list_and_read_them(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let vic = user(&w, "vic").await;
    let space = space(&w, ann, "ATT").await;
    grant(&w, ann, space.id, vic, Role::View).await;
    let page = published(&w, ann, space.id, None, "Files", "body").await;
    let id = upload(&w, ann, page, "../../logo.png", "image/png", PNG).await;
    let listed = w.cloud.wiki.attachments(vic, page).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name, "logo.png");
    assert_eq!(listed[0].size, i64::try_from(PNG.len()).unwrap());
    assert_eq!(listed[0].mime, "image/png");
    let read = w.cloud.wiki.attachment(vic, id).await.unwrap();
    let bytes: Vec<Bytes> =
        futures_util::TryStreamExt::try_collect(w.cloud.wiki.read_attachment(&read).await.unwrap())
            .await
            .unwrap();
    assert_eq!(bytes.concat(), PNG);
    assert!(matches!(
        w.cloud
            .wiki
            .store_attachment(vic, page, "x.png", "image/png", chunks(PNG))
            .await,
        Err(Error::Forbidden)
    ));
    assert!(matches!(
        w.cloud.wiki.delete_attachment(vic, id).await,
        Err(Error::Forbidden)
    ));
}

#[sqlx::test]
async fn an_image_that_is_not_one_is_never_served_inline_and_oversized_files_are_refused(
    db: PgPool,
) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "MIME").await;
    let page = published(&w, ann, space.id, None, "Files", "body").await;
    let fake = upload(
        &w,
        ann,
        page,
        "evil.png",
        "image/png",
        b"<script>alert(1)</script>",
    )
    .await;
    assert_eq!(
        w.cloud.wiki.attachment(ann, fake).await.unwrap().mime,
        "application/octet-stream"
    );
    let svg = upload(&w, ann, page, "a.svg", "image/svg+xml", b"<svg/>").await;
    assert!(!acloud_core::wiki::is_inline_image(
        &w.cloud.wiki.attachment(ann, svg).await.unwrap().mime
    ));
    let big = vec![0_u8; usize::try_from(acloud_core::wiki::MAX_ATTACHMENT_BYTES).unwrap() + 1];
    assert!(
        w.cloud
            .wiki
            .store_attachment(
                ann,
                page,
                "big.bin",
                "application/octet-stream",
                chunks(&big)
            )
            .await
            .is_err()
    );
}

#[sqlx::test]
async fn strangers_and_restricted_pages_hide_attachments_and_covers_need_an_attached_image(
    db: PgPool,
) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let ben = user(&w, "ben").await;
    let cy = user(&w, "cy").await;
    let space = space(&w, ann, "SEC").await;
    grant(&w, ann, space.id, ben, Role::Edit).await;
    grant(&w, ann, space.id, cy, Role::Edit).await;
    let page = published(&w, ann, space.id, None, "Plan", "plan").await;
    let other = published(&w, ann, space.id, None, "Other", "other").await;
    let id = upload(&w, ann, page, "plan.pdf", "application/pdf", b"%PDF-1.4").await;
    let image = upload(&w, ann, page, "cover.png", "image/png", PNG).await;
    let stranger = user(&w, "stranger").await;
    assert!(matches!(
        w.cloud.wiki.attachment(stranger, id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.attachments(stranger, page).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud.wiki.delete_attachment(stranger, id).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        w.cloud
            .wiki
            .store_attachment(stranger, page, "x", "text/plain", chunks(b"x"))
            .await,
        Err(Error::NotFound)
    ));
    w.cloud
        .wiki
        .set_page_look(ann, page, "", &format!("attachment:{image}"))
        .await
        .unwrap();
    assert!(
        w.cloud
            .wiki
            .set_page_look(ann, other, "", &format!("attachment:{image}"))
            .await
            .is_err()
    );
    assert!(
        w.cloud
            .wiki
            .set_page_look(ann, page, "", &format!("attachment:{id}"))
            .await
            .is_err()
    );
    let only_ann = RestrictionSet {
        view: vec![Grantee::User(ann)],
        edit: vec![],
    };
    w.cloud
        .wiki
        .set_restrictions(ann, page, &only_ann)
        .await
        .unwrap();
    for hidden in [id, image] {
        assert!(matches!(
            w.cloud.wiki.attachment(cy, hidden).await,
            Err(Error::NotFound)
        ));
        assert!(w.cloud.wiki.attachment(ann, hidden).await.is_ok());
    }
    assert!(matches!(
        w.cloud.wiki.attachments(cy, page).await,
        Err(Error::NotFound)
    ));
}

#[sqlx::test]
async fn deleting_clears_the_cover_and_purging_a_page_releases_the_blob(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "DEL").await;
    let page = published(&w, ann, space.id, None, "Plan", "plan").await;
    let image = upload(&w, ann, page, "cover.png", "image/png", PNG).await;
    let blob: String = sqlx::query_scalar("SELECT blob FROM wiki_attachments WHERE id = $1")
        .bind(image)
        .fetch_one(&w.db)
        .await
        .unwrap();
    let live = |w: &World, blob: String| {
        let db = w.db.clone();
        async move {
            sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS (SELECT 1 FROM dead_blobs WHERE blob = $1)",
            )
            .bind(blob)
            .fetch_one(&db)
            .await
            .unwrap()
        }
    };
    assert!(!live(&w, blob.clone()).await);
    w.cloud
        .wiki
        .set_page_look(ann, page, "", &format!("attachment:{image}"))
        .await
        .unwrap();
    w.cloud.wiki.delete_attachment(ann, image).await.unwrap();
    assert_eq!(w.cloud.wiki.page(ann, page).await.unwrap().cover, "");
    assert!(live(&w, blob.clone()).await);
    let again = upload(&w, ann, page, "cover.png", "image/png", PNG).await;
    assert!(!live(&w, blob.clone()).await);
    assert!(again > image);
    w.cloud.wiki.set_state(ann, page, "trashed").await.unwrap();
    w.cloud.wiki.purge_page(ann, page).await.unwrap();
    assert!(live(&w, blob).await);
}

#[sqlx::test]
async fn copying_a_page_copies_its_attachments_and_points_cover_and_body_at_the_copies(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let space = space(&w, ann, "CPY").await;
    let page = published(&w, ann, space.id, None, "Plan", "plan").await;
    let image = upload(&w, ann, page, "cover.png", "image/png", PNG).await;
    let mut doc = doc_with("with picture");
    doc["doc"]["content"][0]["content"] = serde_json::json!([
        {"type": "image", "attrs": {"src": format!("/wiki/attachments/{image}")}}
    ]);
    w.cloud
        .wiki
        .publish(ann, page, None, Some(doc), None, "")
        .await
        .unwrap();
    w.cloud
        .wiki
        .set_page_look(ann, page, "", &format!("attachment:{image}"))
        .await
        .unwrap();
    let copy = w
        .cloud
        .wiki
        .copy_page(ann, page, space.id, None, false, "en")
        .await
        .unwrap();
    let copied = w.cloud.wiki.attachments(ann, copy).await.unwrap();
    assert_eq!(copied.len(), 1);
    assert_ne!(copied[0].id, image);
    let view = w.cloud.wiki.page(ann, copy).await.unwrap();
    assert_eq!(view.cover, format!("attachment:{}", copied[0].id));
    assert!(
        view.doc
            .to_string()
            .contains(&format!("/wiki/attachments/{}\"", copied[0].id))
    );
    w.cloud.wiki.delete_attachment(ann, image).await.unwrap();
    assert!(w.cloud.wiki.attachment(ann, copied[0].id).await.is_ok());
}
