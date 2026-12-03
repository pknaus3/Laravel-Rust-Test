use laravel::{
    model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model},
    str::{self, Uuid},
    time::Timestamp,
};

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
    pub task: HasMany<Task>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

impl Project {
    pub fn is_archived(&self) -> bool {
        self.archived_at.is_some()
    }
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
