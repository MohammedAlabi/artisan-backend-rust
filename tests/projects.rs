use app::models::{Project, ProjectUser, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn owner_can_crud_project_and_non_member_is_forbidden(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;

    let created = app
        .post("/api/projects")
        .acting_as(&owner)
        .json(json!({
            "name": "Artisan Launch",
            "description": "Rewrite backend in Laravel Rust",
            "status": "In Progress",
            "deadline": "2027-03-01",
        }))
        .await;

    created.assert_created();
    let project_id = created.json::<serde_json::Value>()["data"]["id"]
        .as_u64()
        .expect("project id");

    app.get(&format!("/api/projects/{project_id}"))
        .acting_as(&owner)
        .await
        .assert_ok()
        .assert_json_path("data.name", "Artisan Launch");

    app.get(&format!("/api/projects/{project_id}"))
        .acting_as(&outsider)
        .await
        .assert_forbidden();

    app.put(&format!("/api/projects/{project_id}"))
        .acting_as(&outsider)
        .json(json!({ "name": "Hacked" }))
        .await
        .assert_forbidden();

    app.put(&format!("/api/projects/{project_id}"))
        .acting_as(&owner)
        .json(json!({ "status": "Completed" }))
        .await
        .assert_ok()
        .assert_json_path("data.status", "Completed");

    app.delete(&format!("/api/projects/{project_id}"))
        .acting_as(&owner)
        .await
        .assert_no_content();

    assert!(Project::find(project_id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn owner_can_update_and_remove_project_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member_user = User::factory().create().await?;

    let project = create!(Project {
        name: "Team Project",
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

    let membership = create!(ProjectUser {
        project_id: project.id,
        user_id: member_user.id,
        role: "Member",
        status: "Active",
    })
    .await?;

    app.put(&format!("/api/projects/{}/members/{}", project.id, membership.id))
        .acting_as(&owner)
        .json(json!({ "role": "Manager" }))
        .await
        .assert_ok()
        .assert_json_path("data.role", "Manager");

    app.delete(&format!("/api/projects/{}/members/{}", project.id, membership.id))
        .acting_as(&owner)
        .await
        .assert_no_content();

    Ok(())
}
