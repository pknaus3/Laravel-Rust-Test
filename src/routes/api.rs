use crate::http::handlers::{projects, projects_archives, users};
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/users", users::index);
    route.get("/projects", projects::index);
    route.get("/projects/archived", projects_archives::index);
    route.delete("/projects/unarchive/{project}", projects_archives::destroy);
}
