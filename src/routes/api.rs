use laravel::http::middleware::CacheHeaders;
use laravel::prelude::*;

use crate::http::handlers::{conversions, currencies, rates};

pub fn routes(route: &mut Router) {
    // The rates are polled hourly, so caching for a fraction of that adds little delay...
    let cache = CacheHeaders::new().public().max_age(10.minutes()).etag();

    route.middleware(cache).group(|route| {
        route.get("/latest", rates::index);
        route.get("/convert", conversions::show);
        route.get("/currencies", currencies::index);
    });
}
