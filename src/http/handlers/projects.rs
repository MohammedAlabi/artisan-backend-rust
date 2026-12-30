use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::{Project, ProjectPolicy, ProjectUser, Sprint, Task, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreProjectInput {
    #[validate(required, max_length(255))]
    pub name: String,
    pub description: Option<String>,
    #[validate(one_of(["Pending", "In Progress", "Completed", "Canceled"]))]
    pub status: Option<String>,
    pub deadline: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProjectInput {
    #[validate(max_length(255))]
    pub name: Sometimes<String>,
    pub description: Sometimes<Option<String>>,
    #[validate(one_of(["Pending", "In Progress", "Completed", "Canceled"]))]
    pub status: Sometimes<String>,
    pub deadline: Sometimes<Option<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let memberships = ProjectUser::query()
        .filter(ProjectUser::user_id.eq(user.id))
        .get()
        .await?;

    let member_project_ids: Vec<u64> = memberships.iter().map(|m| m.project_id).collect();

    let owned = Project::query()
        .filter(Project::owner_id.eq(user.id))
        .get()
        .await?;

    let mut all = owned;

    if !member_project_ids.is_empty() {
        let joined = Project::query()
            .filter(Project::id.is_in(&member_project_ids))
            .get()
            .await?;

        for project in joined {
            if !all.iter().any(|p| p.id == project.id) {
                all.push(project);
            }
        }
    }

    all.sort_by_key(|a| std::cmp::Reverse(a.id));

    Ok(Json(json!({ "data": all })).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreProjectInput>,
) -> laravel::Result<Response> {
    let project = create!(Project {
        name: input.name,
        description: input.description,
        status: input.status.unwrap_or_else(|| "Pending".to_string()),
        deadline: input.deadline,
        owner_id: user.id,
    })
    .await?;

    create!(ProjectUser {
        user_id: user.id,
        project_id: project.id,
        role: "Owner",
        status: "Active",
    })
    .await?;

    Ok(Created(json!({
        "message": "Project created successfully",
        "data": project,
    }))
    .into_response())
}

pub async fn show(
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

    let owner = User::find(project.owner_id).await?;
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

    let sprints_count = Sprint::query()
        .filter(Sprint::project_id.eq(project.id))
        .count()
        .await?;

    let tasks_count = Task::query()
        .filter(Task::project_id.eq(project.id))
        .count()
        .await?;

    Ok(Json(json!({
        "data": {
            "id": project.id,
            "name": project.name,
            "description": project.description,
            "status": project.status,
            "deadline": project.deadline,
            "owner_id": project.owner_id,
            "created_at": project.created_at,
            "updated_at": project.updated_at,
            "owner": owner,
            "members": members,
            "sprints_count": sprints_count,
            "tasks_count": tasks_count,
        }
    }))
    .into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut project: Project,
    Valid(input): Valid<UpdateProjectInput>,
) -> laravel::Result<Response> {
    if !ProjectPolicy::update(&user, &project) {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only the project owner can update this project" })),
        )
            .into_response());
    }

    if let Sometimes::Present(name) = input.name {
        update!(project { name }).await?;
    }
    if let Sometimes::Present(description) = input.description {
        update!(project { description }).await?;
    }
    if let Sometimes::Present(status) = input.status {
        update!(project { status }).await?;
    }
    if let Sometimes::Present(deadline) = input.deadline {
        update!(project { deadline }).await?;
    }

    Ok(Json(json!({
        "message": "Project updated successfully",
        "data": project,
    }))
    .into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    project: Project,
) -> laravel::Result<Response> {
    if !ProjectPolicy::delete(&user, &project) {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only the project owner can delete this project" })),
        )
            .into_response());
    }

    project.delete().await?;

    Ok(NoContent.into_response())
}
