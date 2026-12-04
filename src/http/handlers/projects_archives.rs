use crate::models::Project;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Json<Vec<Project>>> {
    let archived_projects = Project::query()
        .filter(Project::archived_at.is_not_null())
        .get()
        .await?;

    Ok(Json(archived_projects))
}

pub async fn store(mut project: Project) -> laravel::Result<Json<Project>> {
    project.archive().await?;

    Ok(Json(project))
}

pub async fn destroy(mut project: Project) -> laravel::Result<Json<Project>> {
    project.unarchive().await?;

    Ok(Json(project))
}
