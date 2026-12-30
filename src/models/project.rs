use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ProjectUser, User};

#[model]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub description: Option<String>,
    #[default]
    pub status: String,
    pub deadline: Option<String>,
    pub owner_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ProjectPolicy;

#[policy]
impl ProjectPolicy {
    pub async fn view(user: &User, project: &Project) -> laravel::Result<bool> {
        if user.id == project.owner_id {
            return Ok(true);
        }

        ProjectUser::query()
            .filter(ProjectUser::project_id.eq(project.id))
            .filter(ProjectUser::user_id.eq(user.id))
            .exists()
            .await
    }

    pub async fn manage(user: &User, project: &Project) -> laravel::Result<bool> {
        if user.id == project.owner_id {
            return Ok(true);
        }

        ProjectUser::query()
            .filter(ProjectUser::project_id.eq(project.id))
            .filter(ProjectUser::user_id.eq(user.id))
            .filter(ProjectUser::role.in_list(["Owner", "Manager"]))
            .exists()
            .await
    }

    pub fn update(user: &User, project: &Project) -> bool {
        user.id == project.owner_id
    }

    pub fn delete(user: &User, project: &Project) -> bool {
        user.id == project.owner_id
    }
}

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            name: fake.sentence(3),
            description: Some(fake.sentence(10)),
            status: "Pending",
            owner_id: 1u64,
        })
    }
}
