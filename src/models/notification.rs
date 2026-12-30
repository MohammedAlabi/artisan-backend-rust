use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct AppNotification {
    pub id: u64,
    pub user_id: u64,
    pub kind: String,
    pub title: String,
    pub message: String,
    pub data: Option<String>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(AppNotification)]
pub struct AppNotificationFactory;

impl AppNotificationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AppNotification> {
        create!(AppNotification {
            user_id: 1u64,
            kind: "info",
            title: fake.sentence(3),
            message: fake.sentence(8),
        })
    }
}
