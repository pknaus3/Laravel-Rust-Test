use crate::models::{Project, ProjectError};
use laravel::{prelude::*, time::Timestamp};

pub async fn index() -> laravel::Result<Json<Vec<Project>>> {
    let archived_projects = Project::query()
        .filter(Project::archived_at.is_not_null())
        .get()
        .await?;

    Ok(Json(archived_projects))
}

pub async fn destroy(mut project: Project) -> laravel::Result<Json<Project>> {
    if !project.is_archived() {
        return Err(ProjectError::NotArchived.into());
    }

    project.update().archived_at(None::<Timestamp>).await?;

    Ok(Json(project))
}
