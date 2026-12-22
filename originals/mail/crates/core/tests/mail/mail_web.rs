use acloud_core::Error;
use acloud_core::mail::{AppendOptions, Order, Query};
use bytes::Bytes;
use sqlx::PgPool;

use crate::support::{inbox, put, user, world};

fn reply(subject: &str, parent: &str) -> Bytes {
    Bytes::from(format!(
        "From: bob@here.example\r\nTo: ann@sender.example\r\nSubject: Re: {subject}\r\nIn-Reply-To: <{parent}>\r\nReferences: <{parent}>\r\nMessage-ID: <{subject}-reply@test.example>\r\nDate: Mon, 14 Dec 2026 11:00:00 +0000\r\n\r\nanswer\r\n"
    ))
}

#[sqlx::test]
async fn threads_collapse_to_one_row_with_counts_of_the_conversation(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let mailbox = inbox(&w, ann).await;
    let first = Bytes::from(
        "From: ann@sender.example\r\nTo: bob@here.example\r\nSubject: Plan\r\nMessage-ID: <plan@test.example>\r\nDate: Mon, 14 Dec 2026 10:00:00 +0000\r\n\r\nhi\r\n",
    );
    for message in [first, reply("Plan", "plan@test.example")] {
        w.cloud
            .mail
            .append(ann, mailbox, message, AppendOptions::default())
            .await
            .unwrap();
    }
    put(&w, ann, mailbox, "Lunch").await;
    let rows = w
        .cloud
        .mail
        .thread_summaries(ann, mailbox, &Query::default())
        .await
        .unwrap();
    assert_eq!(rows.len(), 2);
    let plan = rows
        .iter()
        .find(|row| row.latest.subject == "Re: Plan")
        .unwrap();
    assert_eq!((plan.thread_count, plan.thread_unseen), (2, 2));
    assert!(!plan.thread_flagged);
    let only_lunch = Query {
        text: Some("lunch".to_owned()),
        ..Query::default()
    };
    let found = w
        .cloud
        .mail
        .thread_summaries(ann, mailbox, &only_lunch)
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
}

#[sqlx::test]
async fn a_person_never_reads_the_mailbox_or_message_of_another(db: PgPool) {
    let w = world(db);
    let ann = user(&w, "ann").await;
    let bob = user(&w, "bob").await;
    let secret = inbox(&w, ann).await;
    let appended = put(&w, ann, secret, "private").await;
    let mail = &w.cloud.mail;
    assert!(matches!(
        mail.message(bob, secret, appended.uid).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        mail.thread_summaries(bob, secret, &Query::default()).await,
        Err(Error::NotFound)
    ));
    assert!(matches!(
        mail.search(bob, Some(secret), &Query::default()).await,
        Err(Error::NotFound)
    ));
    let everywhere = Query {
        text: Some("private".to_owned()),
        order: Order::DateDescending,
        ..Query::default()
    };
    assert!(
        mail.search(bob, None, &everywhere)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(mail.message(ann, secret, appended.uid).await.is_ok());
}
