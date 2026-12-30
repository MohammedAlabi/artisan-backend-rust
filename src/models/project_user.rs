use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct ProjectUser {
    pub id: u64,
    pub user_id: u64,
    pub project_id: u64,
    #[default]
    pub role: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ProjectUser)]
pub struct ProjectUserFactory;

impl ProjectUserFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ProjectUser> {
        create!(ProjectUser {
            user_id: 1u64,
            project_id: 1u64,
            role: "Member",
            status: "Active",
        })
    }
}
