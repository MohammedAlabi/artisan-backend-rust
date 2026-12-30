use app::models::{Project, ProjectUser, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn sprints_tasks_and_sprint_assignments_enforce_roles_and_consistency(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;

    let project = create!(Project {
        name: "Core Platform",
        owner_id: owner.id,
    })
    .await?;

    create!(ProjectUser {
        project_id: project.id,
        user_id: owner.id,
        role: "Owner",
        status: "Active",
    })
    .await?;

    create!(ProjectUser {
        project_id: project.id,
        user_id: member.id,
        role: "Member",
        status: "Active",
    })
    .await?;

    app.post("/api/sprints")
        .acting_as(&member)
        .json(json!({
            "name": "Unauthorized Sprint",
            "project_id": project.id,
        }))
        .await
        .assert_forbidden();

    let sprint_res = app
        .post("/api/sprints")
        .acting_as(&owner)
        .json(json!({
            "name": "Sprint 1",
            "project_id": project.id,
            "status": "active",
        }))
        .await;
    sprint_res.assert_created();
    let sprint_id = sprint_res.json::<serde_json::Value>()["data"]["id"]
        .as_u64()
        .expect("sprint id");

    app.get(&format!("/api/projects/{}/sprints", project.id))
        .acting_as(&member)
        .await
        .assert_ok()
        .assert_json_path("data.project_name", "Core Platform");

    let task_res = app
        .post("/api/tasks")
        .acting_as(&owner)
        .json(json!({
            "task_name": "Build Auth API",
            "project_id": project.id,
        }))
        .await;
    task_res.assert_created();
    let task_id = task_res.json::<serde_json::Value>()["data"]["id"]
        .as_u64()
        .expect("task id");

    let assignment_res = app
        .post("/api/sprint-tasks")
        .acting_as(&owner)
        .json(json!({
            "sprint_id": sprint_id,
            "task_id": task_id,
            "assigned_to": member.id,
            "comment": "Please prioritize this",
        }))
        .await;
    assignment_res.assert_created();
    let sprint_task_id = assignment_res.json::<serde_json::Value>()["data"]["id"]
        .as_u64()
        .expect("sprint_task id");

    app.put(&format!("/api/sprint-tasks/{sprint_task_id}/status"))
        .acting_as(&member)
        .json(json!({ "status": "In Progress" }))
        .await
        .assert_ok()
        .assert_json_path("data.status", "In Progress");

    app.get("/api/tasks")
        .acting_as(&member)
        .await
        .assert_ok();

    Ok(())
}
