use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::{Project, ProjectPolicy, ProjectUser, SprintTask, Task, TaskPolicy, User};

#[laravel::query]
pub struct TaskFilters {
    pub project_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreTaskInput {
    #[validate(required, max_length(255))]
    pub task_name: String,
    pub project_id: u64,
    pub description: Option<String>,
    #[validate(one_of(["Pending", "In Progress", "Completed", "Canceled"]))]
    pub status: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub deadline: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateTaskInput {
    #[validate(max_length(255))]
    pub task_name: Sometimes<String>,
    pub description: Sometimes<Option<String>>,
    #[validate(one_of(["Pending", "In Progress", "Completed", "Canceled"]))]
    pub status: Sometimes<String>,
    pub started_at: Sometimes<Option<String>>,
    pub finished_at: Sometimes<Option<String>>,
    pub deadline: Sometimes<Option<String>>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TaskFilters>,
) -> laravel::Result<Response> {
    if let Some(project_id) = filters.project_id {
        let Some(project) = Project::find(project_id).await? else {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(json!({ "message": "Project not found" })),
            )
                .into_response());
        };

        if !ProjectPolicy::view(&user, &project).await? {
            return Ok((
                StatusCode::FORBIDDEN,
                Json(json!({ "message": "You do not have access to this project" })),
            )
                .into_response());
        }

        let tasks = Task::query()
            .filter(Task::project_id.eq(project.id))
            .latest(Task::id)
            .get()
            .await?;

        return Ok(Json(json!({ "data": tasks })).into_response());
    }

    let memberships = ProjectUser::query()
        .filter(ProjectUser::user_id.eq(user.id))
        .get()
        .await?;

    let project_ids: Vec<u64> = memberships.iter().map(|m| m.project_id).collect();
    if project_ids.is_empty() {
        return Ok(Json(json!({ "data": [] })).into_response());
    }

    let projects = Project::query()
        .filter(Project::id.is_in(&project_ids))
        .get()
        .await?;

    let assigned_links = SprintTask::query()
        .filter(SprintTask::assigned_to.eq(user.id))
        .get()
        .await?;

    let assigned_task_ids: Vec<u64> = assigned_links.iter().map(|st| st.task_id).collect();

    let assigned_tasks = if assigned_task_ids.is_empty() {
        Vec::new()
    } else {
        Task::query()
            .filter(Task::id.is_in(&assigned_task_ids))
            .get()
            .await?
    };

    let grouped: Vec<serde_json::Value> = projects
        .into_iter()
        .map(|project| {
            let tasks: Vec<&Task> = assigned_tasks
                .iter()
                .filter(|t| t.project_id == project.id)
                .collect();

            json!({
                "project": project,
                "tasks": tasks,
            })
        })
        .collect();

    Ok(Json(json!({ "data": grouped })).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreTaskInput>,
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
            Json(json!({ "message": "Only owners and managers can create tasks" })),
        )
            .into_response());
    }

    let task = create!(Task {
        task_name: input.task_name,
        project_id: project.id,
        description: input.description,
        status: input.status.unwrap_or_else(|| "Pending".to_string()),
        started_at: input.started_at,
        finished_at: input.finished_at,
        deadline: input.deadline,
    })
    .await?;

    Ok(Created(json!({
        "message": "Task created successfully",
        "data": task,
    }))
    .into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    task: Task,
) -> laravel::Result<Response> {
    if !TaskPolicy::view(&user, &task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this task" })),
        )
            .into_response());
    }

    let assignments = SprintTask::query()
        .filter(SprintTask::task_id.eq(task.id))
        .get()
        .await?;

    Ok(Json(json!({
        "data": {
            "task": task,
            "assignments": assignments,
        }
    }))
    .into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut task: Task,
    Valid(input): Valid<UpdateTaskInput>,
) -> laravel::Result<Response> {
    if !TaskPolicy::manage(&user, &task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can update tasks" })),
        )
            .into_response());
    }

    if let Sometimes::Present(task_name) = input.task_name {
        update!(task { task_name }).await?;
    }
    if let Sometimes::Present(description) = input.description {
        update!(task { description }).await?;
    }
    if let Sometimes::Present(status) = input.status {
        update!(task { status }).await?;
    }
    if let Sometimes::Present(started_at) = input.started_at {
        update!(task { started_at }).await?;
    }
    if let Sometimes::Present(finished_at) = input.finished_at {
        update!(task { finished_at }).await?;
    }
    if let Sometimes::Present(deadline) = input.deadline {
        update!(task { deadline }).await?;
    }

    Ok(Json(json!({
        "message": "Task updated successfully",
        "data": task,
    }))
    .into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    task: Task,
) -> laravel::Result<Response> {
    if !TaskPolicy::manage(&user, &task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can delete tasks" })),
        )
            .into_response());
    }

    task.delete().await?;

    Ok(NoContent.into_response())
}
