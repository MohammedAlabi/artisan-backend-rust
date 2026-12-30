use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::{Project, ProjectPolicy, ProjectUser, User};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMemberInput {
    #[validate(one_of(["Manager", "Member"]))]
    pub role: Sometimes<String>,
    #[validate(one_of(["Active", "Suspended"]))]
    pub status: Sometimes<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    project: Project,
) -> laravel::Result<Response> {
    if !ProjectPolicy::view(&user, &project).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this project" })),
        )
            .into_response());
    }

    let memberships = ProjectUser::query()
        .filter(ProjectUser::project_id.eq(project.id))
        .get()
        .await?;

    let mut members = Vec::with_capacity(memberships.len());
    for membership in memberships {
        if let Some(member_user) = User::find(membership.user_id).await? {
            members.push(json!({
                "id": membership.id,
                "user_id": member_user.id,
                "name": member_user.name,
                "email": member_user.email,
                "avatar_index": member_user.avatar_index,
                "role": membership.role,
                "status": membership.status,
            }));
        }
    }

    Ok(Json(json!({ "data": members })).into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    project: Project,
    mut member: ProjectUser,
    Valid(input): Valid<UpdateMemberInput>,
) -> laravel::Result<Response> {
    if !ProjectPolicy::update(&user, &project) || member.project_id != project.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only the project owner can update member roles" })),
        )
            .into_response());
    }

    if member.user_id == project.owner_id {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({ "message": "Cannot modify the project owner role" })),
        )
            .into_response());
    }

    if let Sometimes::Present(role) = input.role {
        update!(member { role }).await?;
    }
    if let Sometimes::Present(status) = input.status {
        update!(member { status }).await?;
    }

    Ok(Json(json!({
        "message": "Member updated successfully",
        "data": member,
    }))
    .into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    project: Project,
    member: ProjectUser,
) -> laravel::Result<Response> {
    if !ProjectPolicy::update(&user, &project) || member.project_id != project.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only the project owner can remove members" })),
        )
            .into_response());
    }

    if member.user_id == project.owner_id {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({ "message": "Cannot remove the project owner" })),
        )
            .into_response());
    }

    member.delete().await?;

    Ok(NoContent.into_response())
}
