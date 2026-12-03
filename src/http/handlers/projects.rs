use crate::models::Project;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Json<Vec<Project>>> {
    let projects = Project::query().filter(Project::archived_at.is_null()).get().await?;

    Ok(Json(projects))
}
