use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, ProjectPolicy, User};

#[model]
pub struct Task {
    pub id: u64,
    pub task_name: String,
    pub project_id: u64,
    pub description: Option<String>,
    #[default]
    pub status: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub deadline: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub async fn view(user: &User, task: &Task) -> laravel::Result<bool> {
        let project = Project::find_or_fail(task.project_id).await?;
        ProjectPolicy::view(user, &project).await
    }

    pub async fn manage(user: &User, task: &Task) -> laravel::Result<bool> {
        let project = Project::find_or_fail(task.project_id).await?;
        ProjectPolicy::manage(user, &project).await
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            task_name: fake.sentence(3),
            project_id: 1u64,
            description: Some(fake.sentence(8)),
            status: "Pending",
        })
    }
}
