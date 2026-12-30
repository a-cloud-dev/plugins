mod entries;
mod fault;
mod filters;
mod outbox;
mod tree;
mod write;

use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;
use acloud_dav::{CALDAV, Dav, Refusal};

use crate::store;

const METHODS: &str = "OPTIONS, GET, HEAD, DELETE, PROPFIND, PUT, PROPPATCH, COPY, MOVE, REPORT, MKCOL, MKCALENDAR, POST";
const LARGEST_QUESTION: usize = 1024 * 1024;

fn server() -> Dav {
    let largest = LARGEST_QUESTION.max(store::LARGEST_EVENT);
    Dav::new("/remote.php/dav/calendars/")
        .namespace("cal", CALDAV)
        .namespace("ic", entries::IC)
        .props(&[
            (entries::COMPONENTS, true),
            (entries::DESCRIPTION, false),
            (entries::TIMEZONE, false),
            (entries::DATA, false),
            (entries::MAX_RESOURCE_SIZE, false),
            (entries::SHARING_MODES, false),
            (entries::COLOR, false),
            (entries::OWNER_PRINCIPAL, false),
            (entries::READ_ONLY, false),
            (entries::INVITE, false),
        ])
        .multiget(entries::MULTIGET)
        .largest(largest)
        .methods(METHODS)
}

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    let Some(account) = store::my_account()? else {
        return Ok(server().refuse(Refusal::not_found()));
    };
    store::open_all_for_search()
        .unwrap_or_else(|why| acloud::log::warn!("not in the search: {}", why.message()));
    Ok(server().answer(request, &tree::Calendars { account }))
}
