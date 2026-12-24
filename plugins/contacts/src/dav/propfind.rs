use acloud::http::Response;

use super::Call;
use super::books::Book;
use super::multistatus::{Multistatus, Plan};
use super::props::Known;
use super::refusal::{Answer, Refusal};
use super::rows::{BookRow, CardRow, HomeRow};
use crate::shelf;

const AT_ONCE: u32 = 900;
const DEFAULTS: [Known; 12] = [
    Known::ResourceType,
    Known::DisplayName,
    Known::Description,
    Known::GetCtag,
    Known::SyncToken,
    Known::SupportedReportSet,
    Known::CurrentUserPrivilegeSet,
    Known::Owner,
    Known::ETag,
    Known::ContentLength,
    Known::ContentType,
    Known::LastModified,
];

pub fn handle(call: &Call<'_>) -> Answer<Response> {
    let is_deep = match call.header("depth").map(str::trim) {
        Some("0") => false,
        Some("1") => true,
        _ => return Err(Refusal::endless_depth()),
    };
    let plan = Plan::propfind(call, call.question()?.as_ref(), &DEFAULTS)?;
    match call.place().as_slice() {
        [] => home(call, &plan, is_deep),
        [book] => collection(call, &plan, &call.library()?.take(book)?, is_deep),
        [book, card] => single(call, &plan, &call.library()?.take(book)?, card),
        _ => Err(Refusal::not_found()),
    }
}

fn push(call: &Call<'_>, multistatus: &mut Multistatus<'_>, book: &Book) {
    multistatus.push(&BookRow {
        book,
        base: &call.base,
        account: call.who.account,
    });
}

fn home(call: &Call<'_>, plan: &Plan, is_deep: bool) -> Answer<Response> {
    let mut multistatus = Multistatus::new(plan);
    multistatus.push(&HomeRow {
        base: &call.base,
        account: call.who.account,
    });
    if is_deep {
        for book in &call.library()?.0 {
            push(call, &mut multistatus, book);
        }
    }
    multistatus.finish()
}

fn collection(call: &Call<'_>, plan: &Plan, book: &Book, is_deep: bool) -> Answer<Response> {
    let mut multistatus = Multistatus::new(plan);
    push(call, &mut multistatus, book);
    let prefix = call.prefix(&book.segment);
    let mut token = None;
    let mut has_more = is_deep;
    while has_more {
        let round = shelf::changes(&book.shelf, token.as_deref(), AT_ONCE)?;
        let round = round.ok_or_else(Refusal::unknown_token)?;
        for head in &round.heads {
            multistatus.push(&CardRow {
                prefix: &prefix,
                head,
                data: None,
            });
        }
        multistatus.flush()?;
        has_more = round.more;
        token = Some(round.token);
    }
    multistatus.finish()
}

fn single(call: &Call<'_>, plan: &Plan, book: &Book, card: &str) -> Answer<Response> {
    let mut heads = shelf::named(&book.shelf, &[card.to_owned()])?;
    let head = heads.pop().ok_or_else(Refusal::not_found)?;
    let mut multistatus = Multistatus::new(plan);
    multistatus.push(&CardRow {
        prefix: &call.prefix(&book.segment),
        head: &head,
        data: None,
    });
    multistatus.finish()
}
