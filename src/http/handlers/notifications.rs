use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use serde_json::json;

use crate::models::{AppNotification, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let notifications = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .latest(AppNotification::id)
        .get()
        .await?;

    let items: Vec<serde_json::Value> = notifications
        .into_iter()
        .map(|n| {
            let parsed_data = n
                .data
                .as_deref()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok());

            json!({
                "id": n.id,
                "kind": n.kind,
                "title": n.title,
                "message": n.message,
                "data": parsed_data,
                "is_read": n.read_at.is_some(),
                "read_at": n.read_at,
                "created_at": n.created_at,
            })
        })
        .collect();

    Ok(Json(json!({ "data": items })).into_response())
}

pub async fn mark_read(
    Authenticated(user): Authenticated<User>,
    mut notification: AppNotification,
) -> laravel::Result<Response> {
    if notification.user_id != user.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this notification" })),
        )
            .into_response());
    }

    update!(notification { read_at: Some(laravel::now()) }).await?;

    Ok(Json(json!({
        "message": "Notification marked as read",
        "data": notification,
    }))
    .into_response())
}

pub async fn mark_all_read(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let unread = AppNotification::query()
        .filter(AppNotification::user_id.eq(user.id))
        .filter(AppNotification::read_at.is_null())
        .get()
        .await?;

    let now = laravel::now();
    for mut notification in unread {
        update!(notification { read_at: Some(now) }).await?;
    }

    Ok(Json(json!({ "message": "All notifications marked as read" })).into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    notification: AppNotification,
) -> laravel::Result<Response> {
    if notification.user_id != user.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this notification" })),
        )
            .into_response());
    }

    notification.delete().await?;

    Ok(NoContent.into_response())
}
