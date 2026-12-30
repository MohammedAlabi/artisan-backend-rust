use app::models::{Project, ProjectUser, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn invitation_and_notification_lifecycle(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let invitee = User::factory().create().await?;

    app.get("/api/notifications")
        .acting_as(&invitee)
        .await
        .assert_ok()
        .assert_json(json!({ "data": [] }));

    let project = create!(Project {
        name: "Mobile App",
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

    let invite_res = app
        .post(&format!("/api/projects/{}/invitations", project.id))
        .acting_as(&owner)
        .json(json!({
            "email": invitee.email,
            "role": "Member",
        }))
        .await;
    invite_res.assert_created();
    let invitation_id = invite_res.json::<serde_json::Value>()["data"]["id"]
        .as_u64()
        .expect("invitation id");

    app.post(&format!("/api/projects/{}/invitations", project.id))
        .acting_as(&owner)
        .json(json!({
            "email": invitee.email,
        }))
        .await
        .assert_status(StatusCode::CONFLICT);

    app.post(&format!("/api/invitations/{invitation_id}/accept"))
        .acting_as(&invitee)
        .await
        .assert_ok();

    let notifs = app.get("/api/notifications").acting_as(&invitee).await;
    notifs.assert_ok();
    let notif_id = notifs.json::<serde_json::Value>()["data"][0]["id"]
        .as_u64()
        .expect("notification id");

    app.put(&format!("/api/notifications/{notif_id}/read"))
        .acting_as(&invitee)
        .await
        .assert_ok();

    app.delete(&format!("/api/notifications/{notif_id}"))
        .acting_as(&invitee)
        .await
        .assert_no_content();

    Ok(())
}
