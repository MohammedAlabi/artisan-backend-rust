use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Project, ProjectPolicy, User};

#[model]
pub struct Sprint {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    pub project_id: u64,
    #[default]
    pub status: String,
    pub must_start_at: Option<String>,
    pub finished_at: Option<String>,
    pub deadline: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct SprintPolicy;

#[policy]
impl SprintPolicy {
    pub async fn view(user: &User, sprint: &Sprint) -> laravel::Result<bool> {
        let project = Project::find_or_fail(sprint.project_id).await?;
        ProjectPolicy::view(user, &project).await
    }

    pub async fn manage(user: &User, sprint: &Sprint) -> laravel::Result<bool> {
        let project = Project::find_or_fail(sprint.project_id).await?;
        ProjectPolicy::manage(user, &project).await
    }
}

#[factory(Sprint)]
pub struct SprintFactory;

impl SprintFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Sprint> {
        create!(Sprint {
            name: fake.sentence(2),
            description: Some(fake.sentence(8)),
            project_id: 1u64,
            status: "active",
        })
    }
}
