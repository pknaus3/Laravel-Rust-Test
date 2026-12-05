use laravel::{
    errors::Status,
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    str::{self, Uuid},
    time::Timestamp,
};
use thiserror::Error;

use crate::models::{Task, User};

#[model]
pub struct Project {
    pub id: Uuid,
    pub user_id: i64,

    pub name: String,
    pub description: Option<String>,
    pub archived_at: Option<Timestamp>,

    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[has_many]
    pub tasks: HasMany<Task>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

impl Project {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }

    pub async fn archive(&mut self) -> laravel::Result<()> {
        if self.is_archived() {
            return Err(ProjectError::AlreadyArchived.into());
        }

        self.update().archived_at(laravel::now()).await
    }

    pub async fn unarchive(&mut self) -> laravel::Result<()> {
        if !self.is_archived() {
            return Err(ProjectError::NotArchived.into());
        }

        self.update().archived_at(None::<Timestamp>).await
    }
}

#[derive(Debug, Error, Status)]
pub enum ProjectError {
    #[error("This project is not yet archived")]
    #[status(409)]
    NotArchived,

    #[error("This project is already archived")]
    #[status(409)]
    AlreadyArchived,
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            user_id: 1,
            name: fake.name(),
            description: fake.paragraph()
        })
    }
}
