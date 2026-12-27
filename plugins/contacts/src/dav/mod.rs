mod books;
mod entries;
mod fault;
mod filters;
mod large;
mod tree;
mod write;

use acloud::http::Response;
use acloud::serve::Served;
use acloud_dav::{CARDDAV, Dav};

pub use large::forget_old as forget_replies;

const METHODS: &str =
    "OPTIONS, GET, HEAD, DELETE, PROPFIND, PUT, PROPPATCH, COPY, MOVE, REPORT, MKCOL";
const LARGEST_QUESTION: usize = 1024 * 1024;

fn server() -> Dav {
    Dav::new("/remote.php/dav/addressbooks/users/")
        .namespace("card", CARDDAV)
        .props(&[
            (entries::DESCRIPTION, true),
            (entries::SUPPORTED_DATA, false),
            (entries::SUPPORTED_COLLATIONS, false),
            (entries::MAX_RESOURCE_SIZE, false),
            (entries::ADDRESS_DATA, false),
            (entries::READ_ONLY, false),
        ])
        .multiget(entries::MULTIGET)
        .largest(LARGEST_QUESTION)
        .methods(METHODS)
}

pub fn answer(request: Served, account: String) -> Response {
    server().answer(request, &tree::Contacts { account })
}
