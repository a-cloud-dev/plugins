use acloud::http::Response;
use acloud::prelude::*;
use acloud::serve::Served;

use crate::dav::{self, LARGEST_QUESTION, Request};

#[acloud::serve]
fn serve(request: Served) -> Result<Response> {
    let account = me()?.account.ok_or_else(Error::not_found)?;
    let upload = request.upload;
    let is_too_large = upload
        .as_ref()
        .is_some_and(|blob| blob.size > LARGEST_QUESTION as u64);
    let body = match upload {
        Some(blob) if !is_too_large => blob.bytes()?,
        _ => request.body,
    };
    let asked = Request {
        method: request.method,
        path: request.path,
        headers: request.headers,
        body,
        is_too_large,
    };
    Ok(dav::answer(asked, &account))
}
