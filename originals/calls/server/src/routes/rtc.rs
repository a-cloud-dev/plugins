use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::rtc_focus;
use crate::http::middleware::ensure_calls;

pub fn routes(route: &mut Router) {
    route.middleware(ensure_calls).group(|route| {
        route
            .post("/livekit/sfu/get", rtc_focus::store)
            .middleware(Throttle::per_minute(120).bucket("rtc-focus"));
    });
}
