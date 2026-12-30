use laravel::http::Created;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{
    AppNotification, Project, ProjectInvitation, ProjectPolicy, ProjectUser, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct InviteMemberInput {
    #[validate(required, email)]
    pub email: String,
    #[validate(one_of(["Manager", "Member"]))]
    pub role: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let invitations = ProjectInvitation::query()
        .filter(ProjectInvitation::user_id.eq(user.id))
        .filter(ProjectInvitation::status.eq("pending"))
        .latest(ProjectInvitation::created_at)
        .get()
        .await?;

    Ok(Json(json!({ "data": invitations })).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    project: Project,
    Valid(input): Valid<InviteMemberInput>,
) -> laravel::Result<Response> {
    if !ProjectPolicy::manage(&user, &project).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only project owners and managers can invite members" })),
        )
            .into_response());
    }

    let Some(target) = User::query()
        .filter(User::email.eq(&input.email))
        .first()
        .await?
    else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "User with this email does not exist" })),
        )
            .into_response());
    };

    let already_member = ProjectUser::query()
        .filter(ProjectUser::project_id.eq(project.id))
        .filter(ProjectUser::user_id.eq(target.id))
        .exists()
        .await?;

    let already_invited = ProjectInvitation::query()
        .filter(ProjectInvitation::project_id.eq(project.id))
        .filter(ProjectInvitation::user_id.eq(target.id))
        .filter(ProjectInvitation::status.eq("pending"))
        .exists()
        .await?;

    if already_member || already_invited {
        return Ok((
            StatusCode::CONFLICT,
            Json(json!({ "message": "User is already a member or has a pending invitation" })),
        )
            .into_response());
    }

    let role = input.role.unwrap_or_else(|| "Member".to_string());

    let invitation = create!(ProjectInvitation {
        project_id: project.id,
        user_id: target.id,
        role: role.clone(),
        status: "pending",
    })
    .await?;

    let payload = json!({
        "project_id": project.id,
        "project_name": project.name,
        "invitation_id": invitation.id,
        "role": role,
    })
    .to_string();

    create!(AppNotification {
        user_id: target.id,
        kind: "project_invitation",
        title: format!("Invitation to {}", project.name),
        message: format!("{} invited you to join {}", user.name, project.name),
        data: Some(payload),
    })
    .await?;

    Ok(Created(json!({
        "message": "Invitation sent successfully",
        "data": invitation,
    }))
    .into_response())
}

pub async fn accept(
    Authenticated(user): Authenticated<User>,
    mut invitation: ProjectInvitation,
) -> laravel::Result<Response> {
    if invitation.user_id != user.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You are not authorized to accept this invitation" })),
        )
            .into_response());
    }

    if invitation.status != "pending" {
        return Ok((
            StatusCode::GONE,
            Json(json!({ "message": "This invitation is no longer available" })),
        )
            .into_response());
    }

    update!(invitation { status: "accepted" }).await?;

    let already_member = ProjectUser::query()
        .filter(ProjectUser::project_id.eq(invitation.project_id))
        .filter(ProjectUser::user_id.eq(user.id))
        .exists()
        .await?;

    if !already_member {
        create!(ProjectUser {
            project_id: invitation.project_id,
            user_id: user.id,
            role: invitation.role.clone(),
            status: "Active",
        })
        .await?;
    }

    Ok(Json(json!({
        "message": "Joined project successfully",
        "data": {
            "project_id": invitation.project_id,
            "invitation": invitation,
        }
    }))
    .into_response())
}

pub async fn decline(
    Authenticated(user): Authenticated<User>,
    mut invitation: ProjectInvitation,
) -> laravel::Result<Response> {
    if invitation.user_id != user.id {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You are not authorized to decline this invitation" })),
        )
            .into_response());
    }

    if invitation.status != "pending" {
        return Ok((
            StatusCode::GONE,
            Json(json!({ "message": "This invitation is no longer available" })),
        )
            .into_response());
    }

    update!(invitation { status: "declined" }).await?;

    Ok(Json(json!({
        "message": "Invitation declined",
        "data": invitation,
    }))
    .into_response())
}
