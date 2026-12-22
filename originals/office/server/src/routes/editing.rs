use laravel::auth::Authenticate;
use laravel::http::middleware::{LimitBody, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{
    editing_checkpoints, editing_locks, editing_ops, editing_replay, editing_stream,
};
use crate::identity::guard::bound_session;

const PRESENCE_BYTES: usize = 4096;
const CHECKPOINT_MEGABYTES: usize = 96;

pub fn routes(route: &mut Router) {
    route
        .middleware((Authenticate, bound_session))
        .group(members);
}

fn members(route: &mut Router) {
    route
        .get("/editing/{id}/stream", editing_stream::show)
        .middleware(Timeout::none());
    route.post("/editing/{id}/ops", editing_ops::store);
    route.post("/editing/{id}/lock", editing_locks::acquire);
    route.delete("/editing/{id}/lock", editing_locks::release);
    route
        .post("/editing/{id}/presence", editing_ops::presence)
        .middleware(LimitBody::bytes(PRESENCE_BYTES));
    route
        .post("/editing/{id}/checkpoint/replay", editing_replay::store)
        .middleware(Timeout::none());
    route
        .put("/editing/{id}/checkpoint", editing_checkpoints::update)
        .middleware((LimitBody::megabytes(CHECKPOINT_MEGABYTES), Timeout::none()));
}
