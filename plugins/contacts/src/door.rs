use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;

use crate::dav;

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    let account = me()?.account.ok_or_else(Error::not_found)?;
    Ok(dav::answer(request, account))
}
