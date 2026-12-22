use acloud_core::Cloud;
use acloud_core::mail::{AddressKind, Query, Role};
use app::support::Account;
use bytes::Bytes;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const REPORT: &str = "From: Carol <carol@elsewhere.example>\r\nTo: alice@here.example\r\nSubject: Quarterly report\r\nMessage-ID: <q1@elsewhere.example>\r\nDate: Mon, 14 Dec 2026 10:00:00 +0000\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=\"b1\"\r\n\r\n--b1\r\nContent-Type: multipart/alternative; boundary=\"b2\"\r\n\r\n--b2\r\nContent-Type: text/plain; charset=utf-8\r\n\r\nplain words\r\n--b2\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>html <b>words</b></p><img src=\"https://tracker.example/p.gif\"><script>alert(1)</script>\r\n--b2--\r\n--b1\r\nContent-Type: text/html; name=\"page.html\"\r\nContent-Disposition: attachment; filename=\"page.html\"\r\n\r\n<script>alert(2)</script>\r\n--b1\r\nContent-Type: application/pdf; name=\"report.pdf\"\r\nContent-Disposition: attachment; filename=\"report.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nJVBERi0xLjQK\r\n--b1--\r\n";

pub struct Setup {
    pub cloud: Cloud,
    pub alice: Account,
    pub bob: Account,
    pub inbox: i64,
    pub uid: i64,
    pub thread: i64,
}

pub async fn setup(app: &Application) -> Setup {
    let alice = crate::support::member(app, "alice", false).await;
    let bob = crate::support::member(app, "bob", false).await;
    let cloud = app.resolve::<Cloud>().await;
    let domain = cloud.mail.add_domain("here.example").await.expect("domain");
    for (name, account) in [("alice", &alice), ("bob", &bob)] {
        cloud
            .mail
            .add_address(domain.id, name, account.user.id, AddressKind::Primary)
            .await
            .expect("address");
    }
    cloud
        .mail
        .deliver(&[alice.user.id], Bytes::from(REPORT))
        .await
        .expect("deliver");
    let inbox = cloud
        .mail
        .mailbox_by_role(alice.user.id, Role::Inbox)
        .await
        .expect("inbox")
        .id;
    let found = cloud
        .mail
        .search(alice.user.id, Some(inbox), &Query::default())
        .await
        .expect("search");
    Setup {
        cloud: (*cloud).clone(),
        alice,
        bob,
        inbox,
        uid: found[0].uid,
        thread: found[0].thread_id,
    }
}

pub fn fields(from: &str, to: &str, extra: Value) -> String {
    let mut base = json!({
        "from": from, "to": [to], "cc": [], "bcc": [], "subject": "Hello", "body": "Body text",
        "replyTo": null, "source": null, "keep": [], "fileIds": [], "draft": null
    });
    for (key, value) in extra.as_object().expect("object") {
        base[key] = value.clone();
    }
    base.to_string()
}

pub async fn post_json(
    app: &Application,
    who: &Account,
    path: &str,
    body: Value,
) -> laravel::testing::TestResponse {
    app.post(path).acting_as(who).json(body).await
}

pub async fn box_id(cloud: &Cloud, user: i64, role: Role) -> i64 {
    cloud
        .mail
        .mailbox_by_role(user, role)
        .await
        .expect("mailbox")
        .id
}

pub async fn send_as(
    app: &Application,
    who: &Account,
    from: &str,
    to: &str,
    extra: Value,
) -> laravel::testing::TestResponse {
    app.post("/mail/send")
        .acting_as(who)
        .form([("fields", fields(from, to, extra))])
        .await
}

pub async fn stored(
    cloud: &Cloud,
    user: i64,
    role: Role,
) -> Vec<acloud_core::mail::MailboxMessage> {
    let id = box_id(cloud, user, role).await;
    cloud
        .mail
        .search(user, Some(id), &Query::default())
        .await
        .expect("search")
}
