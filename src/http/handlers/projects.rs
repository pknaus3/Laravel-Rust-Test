use crate::models::{Project, User};
use laravel::{http::Created, model::create, prelude::*};

pub async fn index() -> laravel::Result<Json<Vec<Project>>> {
    let projects = Project::query().filter(Project::archived_at.is_null()).get().await?;

    Ok(Json(projects))
}

#[laravel::input(fills = Project)]
#[validate(authenticated)]
pub struct StoreProject {
    #[validate(required, max_length(255))]
    name: String,
    description: Option<String>,
}

pub async fn store(
    Valid(form): Valid<StoreProject>,
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Created<Project>> {
    let project = create!(Project { user: &user, ..form }).await?;

    Ok(Created(project))
}
