use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct ProjectInvitation {
    pub id: u64,
    pub project_id: u64,
    pub user_id: u64,
    #[default]
    pub role: String,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(ProjectInvitation)]
pub struct ProjectInvitationFactory;

impl ProjectInvitationFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<ProjectInvitation> {
        create!(ProjectInvitation {
            project_id: 1u64,
            user_id: 1u64,
            role: "Member",
            status: "pending",
        })
    }
}
