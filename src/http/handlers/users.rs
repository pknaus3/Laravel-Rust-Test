use crate::models::User;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Json<Vec<User>>> {
    let users = User::all().await?;

    Ok(Json(users))
}
