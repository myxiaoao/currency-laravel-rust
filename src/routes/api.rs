use laravel::prelude::*;

use crate::http::handlers::{conversions, rates};

pub fn routes(route: &mut Router) {
    route.get("/latest", rates::index);
    route.get("/convert", conversions::show);
}
