use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfileInput {
    #[validate(max_length(255))]
    pub name: Sometimes<String>,
    #[validate(min_value(0), max_value(9))]
    pub avatar_index: Sometimes<i32>,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Response {
    Json(json!({ "data": user })).into_response()
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<UpdateProfileInput>,
) -> laravel::Result<Response> {
    if let Sometimes::Present(name) = input.name {
        update!(user { name }).await?;
    }

    if let Sometimes::Present(avatar_index) = input.avatar_index {
        update!(user { avatar_index }).await?;
    }

    Ok(Json(json!({
        "message": "Profile updated successfully",
        "data": user,
    }))
    .into_response())
}
