use laravel::{
    Enum, model::{BelongsTo, Faker, IntoCreate, create, factory, model}, str::{self}, time::{Timestamp, ToSpan},
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::models::project::Project;

#[model]
pub struct Task {
    pub id: str::Uuid,
    pub project_id: str::Uuid,
    pub title: String,
    pub status: TaskStatus,
    pub priority: TaskPriority,
    pub due_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,

    #[belongs_to]
    pub project: BelongsTo<Project>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Todo,
    InProgress,
    Done,
}

#[derive(Serialize, Deserialize, Debug, Error)]
pub enum TaskStatusError {
    #[error("Task is completed, reopen it first before updating information")]
    ChangeStatusWhenCompleted,
    #[error("Invalid operation")]
    InvalidTransition,
}

impl TaskStatus {
    pub fn change_status(self, status: TaskStatus) -> Result<TaskStatus, TaskStatusError> {
        match (self, status) {
            (TaskStatus::Done, _to) => Err(TaskStatusError::ChangeStatusWhenCompleted),
            (_from, _to) => Ok(status),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    Low,
    Normal,
    High,
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            project: Project::factory(),
            title: fake.sentence(),
            status: *fake.pick(&[TaskStatus::Todo, TaskStatus::InProgress]),
            priority: *fake.pick(&[TaskPriority::Low, TaskPriority::Normal, TaskPriority::High]),
            due_at: fake.boolean(70).then(|| fake.future(14.days())),
        })
    }

    pub fn completed(self) -> Self {
        self.state(|task, _| task.status(TaskStatus::Done).completed_at(laravel::now()))
    }
}
