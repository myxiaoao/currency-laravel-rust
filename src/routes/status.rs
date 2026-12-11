use laravel::prelude::*;

use crate::http::handlers::{health, home};

pub fn routes(route: &mut Router) {
    // Registered outside the web group so these JSON routes never set a session cookie...
    route.get("/", home::show);
    route.get("/health", health::show);
}
