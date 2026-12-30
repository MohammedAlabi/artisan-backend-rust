use laravel::auth::{Auth, PersonalAccessToken};
use laravel::hash::Password;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct RegisterInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, unique(User::email))]
    pub email: String,
    #[validate(required, min_length(8))]
    pub password: Password,
    #[validate(min_value(0), max_value(9))]
    pub avatar_index: Option<i32>,
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    pub device_name: Option<String>,
}

pub async fn register(Valid(input): Valid<RegisterInput>) -> laravel::Result<Response> {
    let user = create!(User {
        name: input.name,
        email: input.email,
        password: input.password,
        avatar_index: input.avatar_index.unwrap_or(0),
    })
    .await?;

    let token = PersonalAccessToken::create(&user, "api-token").await?;

    Ok(Created(json!({
        "message": "User registered successfully",
        "data": {
            "user": user,
            "token": token.plain_text(),
        }
    }))
    .into_response())
}

pub async fn login(
    auth: Auth<User>,
    Valid(input): Valid<LoginInput>,
) -> laravel::Result<Response> {
    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        return Ok((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "message": "Invalid credentials" })),
        )
            .into_response());
    };

    let device = input.device_name.as_deref().unwrap_or("api-token");
    let token = PersonalAccessToken::create(&user, device).await?;

    Ok(Json(json!({
        "message": "Logged in successfully",
        "data": {
            "user": user,
            "token": token.plain_text(),
        }
    }))
    .into_response())
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Response {
    Json(json!({
        "data": user,
    }))
    .into_response()
}

pub async fn logout(Authenticated(user): Authenticated<User>) -> laravel::Result<NoContent> {
    PersonalAccessToken::revoke_all(&user).await?;

    Ok(NoContent)
}
