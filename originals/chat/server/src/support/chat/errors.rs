use acloud_matrix::ApiError;

use crate::http::Failure;

pub fn fail(error: &ApiError) -> Failure {
    let status = error.status().as_u16();
    let error = match status {
        403 | 404 | 413 | 429 => laravel::abort(status),
        _ => laravel::abort_with(422, error.errcode()),
    };
    Failure::from(error)
}
