use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{comments, posts};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.get("/posts", posts::index);
    route.post("/posts", posts::store);
    route.get("/posts/{post}", posts::show);
    route.put("/posts/{post}", posts::update_post);
    route.delete("/posts/{post}", posts::destroy);
    route.post("/posts/{post}/comments", comments::store);
    route.put("/posts/{post}/comments/{comment}", comments::update);
    route.delete("/posts/{post}/comments/{comment}", comments::destroy);

    route.fallback(async || laravel::abort(404));
}
