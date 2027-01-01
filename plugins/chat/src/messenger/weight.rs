use acloud::prelude::*;

pub type Weighed<T> = (i64, Timestamp, Option<Json<T>>);

macro_rules! weighed {
    ($order:literal, $rows:expr) => {
        concat!(
            r#"SELECT q."position", q."at", CASE WHEN row_number() OVER w = 1
                OR sum(octet_length(q."entry"::text)) OVER w <= 120000 THEN q."entry" END FROM ("#,
            $rows,
            r#") q WINDOW w AS (ORDER BY "#,
            $order,
            r#" ROWS UNBOUNDED PRECEDING) ORDER BY "#,
            $order
        )
    };
}
pub(super) use weighed;

pub fn fitting<T>(rows: Vec<Weighed<T>>, limit: u32) -> (Vec<(i64, Timestamp, Json<T>)>, bool) {
    let all = rows.len();
    let found: Vec<_> = rows
        .into_iter()
        .take(usize::try_from(limit).unwrap_or(usize::MAX))
        .filter_map(|(position, at, entry)| Some((position, at, entry?)))
        .collect();
    let has_more = found.len() < all;
    (found, has_more)
}
