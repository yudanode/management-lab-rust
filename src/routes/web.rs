use laravel::prelude::*;

use crate::http::handlers::{item, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/items", item::index);

    route.fallback(async || laravel::abort(404));
}
