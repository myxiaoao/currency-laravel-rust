use laravel::prelude::*;

use crate::http::handlers::{health, home};

/// Stateless routes outside the `/api` prefix, so they skip the `web` group's sessions and cookies.
pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/health", health::show);
}
