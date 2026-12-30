use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::{Project, ProjectPolicy, Sprint, SprintPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSprintInput {
    #[validate(required, max_length(100))]
    pub name: String,
    pub description: Option<String>,
    pub project_id: u64,
    #[validate(one_of(["active", "finished"]))]
    pub status: Option<String>,
    pub must_start_at: Option<String>,
    pub finished_at: Option<String>,
    pub deadline: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSprintInput {
    #[validate(max_length(100))]
    pub name: Sometimes<String>,
    pub description: Sometimes<Option<String>>,
    #[validate(one_of(["active", "finished"]))]
    pub status: Sometimes<String>,
    pub must_start_at: Sometimes<Option<String>>,
    pub finished_at: Sometimes<Option<String>>,
    pub deadline: Sometimes<Option<String>>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    project: Project,
) -> laravel::Result<Response> {
    if !ProjectPolicy::view(&user, &project).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this project's sprints" })),
        )
            .into_response());
    }

    let sprints = Sprint::query()
        .filter(Sprint::project_id.eq(project.id))
        .latest(Sprint::id)
        .get()
        .await?;

    Ok(Json(json!({
        "data": {
            "project_id": project.id,
            "project_name": project.name,
            "sprints": sprints,
        }
    }))
    .into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreSprintInput>,
) -> laravel::Result<Response> {
    let Some(project) = Project::find(input.project_id).await? else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Project not found" })),
        )
            .into_response());
    };

    if !ProjectPolicy::manage(&user, &project).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can create sprints" })),
        )
            .into_response());
    }

    let sprint = create!(Sprint {
        name: input.name,
        description: input.description,
        project_id: project.id,
        status: input.status.unwrap_or_else(|| "active".to_string()),
        must_start_at: input.must_start_at,
        finished_at: input.finished_at,
        deadline: input.deadline,
    })
    .await?;

    Ok(Created(json!({
        "message": "Sprint created successfully",
        "data": sprint,
    }))
    .into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    sprint: Sprint,
) -> laravel::Result<Response> {
    if !SprintPolicy::view(&user, &sprint).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this sprint" })),
        )
            .into_response());
    }

    Ok(Json(json!({ "data": sprint })).into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut sprint: Sprint,
    Valid(input): Valid<UpdateSprintInput>,
) -> laravel::Result<Response> {
    if !SprintPolicy::manage(&user, &sprint).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can update sprints" })),
        )
            .into_response());
    }

    if let Sometimes::Present(name) = input.name {
        update!(sprint { name }).await?;
    }
    if let Sometimes::Present(description) = input.description {
        update!(sprint { description }).await?;
    }
    if let Sometimes::Present(status) = input.status {
        update!(sprint { status }).await?;
    }
    if let Sometimes::Present(must_start_at) = input.must_start_at {
        update!(sprint { must_start_at }).await?;
    }
    if let Sometimes::Present(finished_at) = input.finished_at {
        update!(sprint { finished_at }).await?;
    }
    if let Sometimes::Present(deadline) = input.deadline {
        update!(sprint { deadline }).await?;
    }

    Ok(Json(json!({
        "message": "Sprint updated successfully",
        "data": sprint,
    }))
    .into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    sprint: Sprint,
) -> laravel::Result<Response> {
    if !SprintPolicy::manage(&user, &sprint).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can delete sprints" })),
        )
            .into_response());
    }

    sprint.delete().await?;

    Ok(NoContent.into_response())
}
