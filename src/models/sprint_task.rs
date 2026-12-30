use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Sprint, SprintPolicy, User};

#[model]
pub struct SprintTask {
    pub id: u64,
    pub sprint_id: u64,
    pub task_id: u64,
    pub assigned_to: u64,
    pub file_path: Option<String>,
    pub comment: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct SprintTaskPolicy;

#[policy]
impl SprintTaskPolicy {
    pub async fn view(user: &User, sprint_task: &SprintTask) -> laravel::Result<bool> {
        let sprint = Sprint::find_or_fail(sprint_task.sprint_id).await?;
        SprintPolicy::view(user, &sprint).await
    }

    pub async fn manage(user: &User, sprint_task: &SprintTask) -> laravel::Result<bool> {
        let sprint = Sprint::find_or_fail(sprint_task.sprint_id).await?;
        SprintPolicy::manage(user, &sprint).await
    }

    pub async fn update_status(user: &User, sprint_task: &SprintTask) -> laravel::Result<bool> {
        if sprint_task.assigned_to == user.id {
            return Ok(true);
        }

        let sprint = Sprint::find_or_fail(sprint_task.sprint_id).await?;
        SprintPolicy::manage(user, &sprint).await
    }
}

#[factory(SprintTask)]
pub struct SprintTaskFactory;

impl SprintTaskFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<SprintTask> {
        create!(SprintTask {
            sprint_id: 1u64,
            task_id: 1u64,
            assigned_to: 1u64,
        })
    }
}
