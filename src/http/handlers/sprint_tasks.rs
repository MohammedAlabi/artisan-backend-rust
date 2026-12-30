use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use serde_json::json;

use crate::models::{
    AppNotification, Project, ProjectPolicy, ProjectUser, Sprint, SprintTask, SprintTaskPolicy,
    Task, User,
};

#[laravel::query]
pub struct SprintTaskFilters {
    pub sprint_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSprintTaskInput {
    pub sprint_id: u64,
    pub task_id: u64,
    pub assigned_to: u64,
    pub file_path: Option<String>,
    pub comment: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSprintTaskInput {
    pub assigned_to: Sometimes<u64>,
    pub file_path: Sometimes<Option<String>>,
    pub comment: Sometimes<Option<String>>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSprintTaskStatusInput {
    #[validate(required, one_of(["Pending", "In Progress", "Completed", "Canceled"]))]
    pub status: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<SprintTaskFilters>,
) -> laravel::Result<Response> {
    if let Some(sprint_id) = filters.sprint_id {
        let Some(sprint) = Sprint::find(sprint_id).await? else {
            return Ok((
                StatusCode::NOT_FOUND,
                Json(json!({ "message": "Sprint not found" })),
            )
                .into_response());
        };

        let project = Project::find_or_fail(sprint.project_id).await?;
        if !ProjectPolicy::view(&user, &project).await? {
            return Ok((
                StatusCode::FORBIDDEN,
                Json(json!({ "message": "You do not have access to this sprint" })),
            )
                .into_response());
        }

        let items = SprintTask::query()
            .filter(SprintTask::sprint_id.eq(sprint.id))
            .latest(SprintTask::id)
            .get()
            .await?;

        return Ok(Json(json!({ "data": items })).into_response());
    }

    let memberships = ProjectUser::query()
        .filter(ProjectUser::user_id.eq(user.id))
        .get()
        .await?;

    let project_ids: Vec<u64> = memberships.iter().map(|m| m.project_id).collect();
    if project_ids.is_empty() {
        return Ok(Json(json!({ "data": [] })).into_response());
    }

    let sprints = Sprint::query()
        .filter(Sprint::project_id.is_in(&project_ids))
        .get()
        .await?;

    let sprint_ids: Vec<u64> = sprints.iter().map(|s| s.id).collect();
    if sprint_ids.is_empty() {
        return Ok(Json(json!({ "data": [] })).into_response());
    }

    let items = SprintTask::query()
        .filter(SprintTask::sprint_id.is_in(&sprint_ids))
        .latest(SprintTask::id)
        .get()
        .await?;

    Ok(Json(json!({ "data": items })).into_response())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StoreSprintTaskInput>,
) -> laravel::Result<Response> {
    let Some(sprint) = Sprint::find(input.sprint_id).await? else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Sprint not found" })),
        )
            .into_response());
    };

    let Some(task) = Task::find(input.task_id).await? else {
        return Ok((
            StatusCode::NOT_FOUND,
            Json(json!({ "message": "Task not found" })),
        )
            .into_response());
    };

    if sprint.project_id != task.project_id {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Sprint and task must belong to the same project" })),
        )
            .into_response());
    }

    let project = Project::find_or_fail(sprint.project_id).await?;
    if !ProjectPolicy::manage(&user, &project).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can assign tasks to sprints" })),
        )
            .into_response());
    }

    let assignee_is_member = ProjectUser::query()
        .filter(ProjectUser::project_id.eq(project.id))
        .filter(ProjectUser::user_id.eq(input.assigned_to))
        .exists()
        .await?;

    if !assignee_is_member {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": "Assigned user must be a member of the project" })),
        )
            .into_response());
    }

    let duplicate = SprintTask::query()
        .filter(SprintTask::sprint_id.eq(sprint.id))
        .filter(SprintTask::task_id.eq(task.id))
        .exists()
        .await?;

    if duplicate {
        return Ok((
            StatusCode::CONFLICT,
            Json(json!({ "message": "This task is already assigned to this sprint" })),
        )
            .into_response());
    }

    let sprint_task = create!(SprintTask {
        sprint_id: sprint.id,
        task_id: task.id,
        assigned_to: input.assigned_to,
        file_path: input.file_path,
        comment: input.comment,
    })
    .await?;

    let payload = json!({
        "sprint_task_id": sprint_task.id,
        "sprint_id": sprint.id,
        "task_id": task.id,
        "task_name": task.task_name,
        "project_id": project.id,
    })
    .to_string();

    create!(AppNotification {
        user_id: input.assigned_to,
        kind: "task_assigned",
        title: format!("Assigned to task: {}", task.task_name),
        message: format!("{} assigned you to {} in {}", user.name, task.task_name, sprint.name),
        data: Some(payload),
    })
    .await?;

    Ok(Created(json!({
        "message": "Task assigned to sprint successfully",
        "data": sprint_task,
    }))
    .into_response())
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    sprint_task: SprintTask,
) -> laravel::Result<Response> {
    if !SprintTaskPolicy::view(&user, &sprint_task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You do not have access to this sprint task" })),
        )
            .into_response());
    }

    let task = Task::find(sprint_task.task_id).await?;
    let sprint = Sprint::find(sprint_task.sprint_id).await?;
    let assignee = User::find(sprint_task.assigned_to).await?;

    Ok(Json(json!({
        "data": {
            "sprint_task": sprint_task,
            "task": task,
            "sprint": sprint,
            "assignee": assignee,
        }
    }))
    .into_response())
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut sprint_task: SprintTask,
    Valid(input): Valid<UpdateSprintTaskInput>,
) -> laravel::Result<Response> {
    if !SprintTaskPolicy::manage(&user, &sprint_task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can update sprint tasks" })),
        )
            .into_response());
    }

    if let Sometimes::Present(assigned_to) = input.assigned_to {
        let sprint = Sprint::find_or_fail(sprint_task.sprint_id).await?;
        let is_member = ProjectUser::query()
            .filter(ProjectUser::project_id.eq(sprint.project_id))
            .filter(ProjectUser::user_id.eq(assigned_to))
            .exists()
            .await?;

        if !is_member {
            return Ok((
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({ "message": "Assigned user must be a member of the project" })),
            )
                .into_response());
        }

        update!(sprint_task { assigned_to }).await?;
    }

    if let Sometimes::Present(file_path) = input.file_path {
        update!(sprint_task { file_path }).await?;
    }

    if let Sometimes::Present(comment) = input.comment {
        update!(sprint_task { comment }).await?;
    }

    Ok(Json(json!({
        "message": "Sprint task updated successfully",
        "data": sprint_task,
    }))
    .into_response())
}

pub async fn update_status(
    Authenticated(user): Authenticated<User>,
    sprint_task: SprintTask,
    Valid(input): Valid<UpdateSprintTaskStatusInput>,
) -> laravel::Result<Response> {
    if !SprintTaskPolicy::update_status(&user, &sprint_task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "You are not authorized to update this task status" })),
        )
            .into_response());
    }

    let mut task = Task::find_or_fail(sprint_task.task_id).await?;
    update!(task { status: input.status }).await?;

    Ok(Json(json!({
        "message": "Task status updated successfully",
        "data": task,
    }))
    .into_response())
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    sprint_task: SprintTask,
) -> laravel::Result<Response> {
    if !SprintTaskPolicy::manage(&user, &sprint_task).await? {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({ "message": "Only owners and managers can delete sprint tasks" })),
        )
            .into_response());
    }

    sprint_task.delete().await?;

    Ok(NoContent.into_response())
}
