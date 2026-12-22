use sqlx::{Postgres, QueryBuilder};

use super::Mail;
use super::messages::{COLUMNS, FROM, MailboxMessage};
use super::sequence::UidRange;
use crate::{Error, Result};

const MAX_TERM_CHARS: usize = 200;
const DEFAULT_PAGE: i64 = 1000;
const MAX_PAGE: i64 = 100_000;
const MAX_KEYWORD_BYTES: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    #[default]
    UidAscending,
    DateDescending,
}

#[derive(Clone, Debug, Default)]
pub struct Query {
    pub seen: Option<bool>,
    pub answered: Option<bool>,
    pub flagged: Option<bool>,
    pub deleted: Option<bool>,
    pub draft: Option<bool>,
    pub keyword: Option<String>,
    pub without_keyword: Option<String>,
    pub received_since: Option<i64>,
    pub received_before: Option<i64>,
    pub sent_since: Option<i64>,
    pub sent_before: Option<i64>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub cc: Option<String>,
    pub subject: Option<String>,
    pub text: Option<String>,
    pub rfc_message_id: Option<String>,
    pub larger: Option<i64>,
    pub smaller: Option<i64>,
    pub has_attachment: Option<bool>,
    pub thread_id: Option<i64>,
    pub modseq_above: Option<i64>,
    pub uids: Option<Vec<UidRange>>,
    pub order: Order,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

fn contains_pattern(term: &str) -> Result<String> {
    if term.chars().count() > MAX_TERM_CHARS {
        return Err(Error::invalid("search", "the search text is too long"));
    }
    let escaped = term
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    Ok(format!("%{escaped}%"))
}

fn flag_clause<'a>(builder: &mut QueryBuilder<'a, Postgres>, column: &str, wanted: Option<bool>) {
    if let Some(wanted) = wanted {
        builder
            .push(" AND x.")
            .push(column)
            .push(" = ")
            .push_bind(wanted);
    }
}

fn text_clause<'a>(
    builder: &mut QueryBuilder<'a, Postgres>,
    column: &str,
    term: Option<&String>,
) -> Result<()> {
    if let Some(term) = term {
        builder
            .push(" AND m.")
            .push(column)
            .push(" ILIKE ")
            .push_bind(contains_pattern(term)?)
            .push(" ESCAPE '\\'");
    }
    Ok(())
}

fn any_text_clause<'a>(builder: &mut QueryBuilder<'a, Postgres>, term: &str) -> Result<()> {
    let pattern = contains_pattern(term)?;
    builder.push(" AND (");
    for (position, column) in ["subject", "from_text", "to_text", "cc_text", "preview"]
        .iter()
        .enumerate()
    {
        if position > 0 {
            builder.push(" OR ");
        }
        builder
            .push("m.")
            .push(*column)
            .push(" ILIKE ")
            .push_bind(pattern.clone())
            .push(" ESCAPE '\\'");
    }
    builder.push(")");
    Ok(())
}

fn keyword_atom(keyword: &str) -> Result<String> {
    if keyword.is_empty() || keyword.len() > MAX_KEYWORD_BYTES {
        return Err(Error::invalid("keyword", "the keyword is not usable"));
    }
    Ok(keyword.to_ascii_lowercase())
}

impl Query {
    fn build<'a>(&'a self, builder: &mut QueryBuilder<'a, Postgres>) -> Result<()> {
        self.build_flags(builder)?;
        self.build_bounds(builder);
        text_clause(builder, "from_text", self.from.as_ref())?;
        text_clause(builder, "to_text", self.to.as_ref())?;
        text_clause(builder, "cc_text", self.cc.as_ref())?;
        text_clause(builder, "subject", self.subject.as_ref())?;
        if let Some(term) = &self.text {
            any_text_clause(builder, term)?;
        }
        if let Some(ranges) = &self.uids {
            let starts: Vec<i64> = ranges.iter().map(|r| r.start).collect();
            let ends: Vec<i64> = ranges.iter().map(|r| r.end.unwrap_or(i64::MAX)).collect();
            builder
                .push(" AND EXISTS (SELECT 1 FROM unnest(")
                .push_bind(starts)
                .push("::bigint[], ")
                .push_bind(ends)
                .push("::bigint[]) r(s, e) WHERE x.uid BETWEEN r.s AND r.e)");
        }
        Ok(())
    }

    fn build_flags<'a>(&'a self, builder: &mut QueryBuilder<'a, Postgres>) -> Result<()> {
        flag_clause(builder, "is_seen", self.seen);
        flag_clause(builder, "is_answered", self.answered);
        flag_clause(builder, "is_flagged", self.flagged);
        flag_clause(builder, "is_deleted", self.deleted);
        flag_clause(builder, "is_draft", self.draft);
        if let Some(keyword) = &self.keyword {
            builder
                .push(" AND ")
                .push_bind(keyword_atom(keyword)?)
                .push(" = ANY(x.keywords)");
        }
        if let Some(keyword) = &self.without_keyword {
            builder
                .push(" AND NOT (")
                .push_bind(keyword_atom(keyword)?)
                .push(" = ANY(x.keywords))");
        }
        Ok(())
    }

    fn build_bounds<'a>(&'a self, builder: &mut QueryBuilder<'a, Postgres>) {
        let bounds = [
            ("m.internal_date >= ", self.received_since),
            ("m.internal_date < ", self.received_before),
            ("m.sent_at >= ", self.sent_since),
            ("m.sent_at < ", self.sent_before),
            ("m.size > ", self.larger),
            ("m.size < ", self.smaller),
            ("x.modseq > ", self.modseq_above),
            ("m.thread_id = ", self.thread_id),
        ];
        for (clause, value) in bounds {
            if let Some(value) = value {
                builder.push(" AND ").push(clause).push_bind(value);
            }
        }
        if let Some(wanted) = self.has_attachment {
            builder.push(" AND m.has_attachment = ").push_bind(wanted);
        }
        if let Some(id) = &self.rfc_message_id {
            builder
                .push(" AND m.rfc_message_id = ")
                .push_bind(id.trim_matches(['<', '>']).to_lowercase());
        }
    }

    fn finish<'a>(&self, builder: &mut QueryBuilder<'a, Postgres>) {
        builder.push(match self.order {
            Order::UidAscending => " ORDER BY x.mailbox_id, x.uid",
            Order::DateDescending => " ORDER BY m.internal_date DESC, x.mailbox_id, x.uid DESC",
        });
        builder
            .push(" LIMIT ")
            .push_bind(self.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE))
            .push(" OFFSET ")
            .push_bind(self.offset.unwrap_or(0).max(0));
    }
}

impl Mail {
    pub async fn search(
        &self,
        user_id: i64,
        mailbox_id: Option<i64>,
        query: &Query,
    ) -> Result<Vec<MailboxMessage>> {
        if let Some(mailbox_id) = mailbox_id {
            self.require_mailbox(user_id, mailbox_id).await?;
        }
        let mut builder = QueryBuilder::new(format!(
            "SELECT {COLUMNS} {FROM} JOIN mail_mailboxes b ON b.id = x.mailbox_id WHERE b.user_id = "
        ));
        builder.push_bind(user_id);
        if let Some(mailbox_id) = mailbox_id {
            builder.push(" AND x.mailbox_id = ").push_bind(mailbox_id);
        }
        query.build(&mut builder)?;
        query.finish(&mut builder);
        Ok(builder.build_query_as().fetch_all(&self.db).await?)
    }

    pub async fn search_uids(
        &self,
        user_id: i64,
        mailbox_id: i64,
        query: &Query,
    ) -> Result<Vec<i64>> {
        let query = Query {
            limit: Some(query.limit.unwrap_or(MAX_PAGE)),
            ..query.clone()
        };
        Ok(self
            .search(user_id, Some(mailbox_id), &query)
            .await?
            .into_iter()
            .map(|found| found.uid)
            .collect())
    }
}

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct ThreadSummary {
    #[sqlx(flatten)]
    pub latest: MailboxMessage,
    pub thread_count: i64,
    pub thread_unseen: i64,
    pub thread_flagged: bool,
}

impl Mail {
    pub async fn message(&self, user_id: i64, mailbox_id: i64, uid: i64) -> Result<MailboxMessage> {
        let query = Query {
            uids: Some(vec![UidRange::one(uid)]),
            limit: Some(1),
            ..Query::default()
        };
        self.search(user_id, Some(mailbox_id), &query)
            .await?
            .into_iter()
            .next()
            .ok_or(Error::NotFound)
    }

    pub async fn thread_summaries(
        &self,
        user_id: i64,
        mailbox_id: i64,
        query: &Query,
    ) -> Result<Vec<ThreadSummary>> {
        self.require_mailbox(user_id, mailbox_id).await?;
        let mut builder = QueryBuilder::new(format!(
            "SELECT * FROM (SELECT DISTINCT ON (m.thread_id) {COLUMNS}, count(*) OVER w AS thread_count, \
             (count(*) FILTER (WHERE NOT x.is_seen) OVER w) AS thread_unseen, \
             bool_or(x.is_flagged) OVER w AS thread_flagged {FROM} \
             JOIN mail_mailboxes b ON b.id = x.mailbox_id WHERE b.user_id = "
        ));
        builder.push_bind(user_id);
        builder
            .push(" AND x.mailbox_id = ")
            .push_bind(mailbox_id)
            .push(" AND NOT x.is_deleted");
        query.build(&mut builder)?;
        builder.push(
            " WINDOW w AS (PARTITION BY m.thread_id) ORDER BY m.thread_id, m.sent_at DESC, x.uid DESC) latest \
             ORDER BY sent_at DESC, uid DESC LIMIT ",
        );
        builder
            .push_bind(query.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE))
            .push(" OFFSET ")
            .push_bind(query.offset.unwrap_or(0).max(0));
        Ok(builder.build_query_as().fetch_all(&self.db).await?)
    }
}
