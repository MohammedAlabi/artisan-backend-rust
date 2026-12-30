use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register_login_and_update_profile(app: Application) -> laravel::Result<()> {
    let register = app
        .post("/api/auth/register")
        .json(json!({
            "name": "Alice",
            "email": "alice@example.com",
            "password": "password123",
            "avatar_index": 3,
        }))
        .await;

    register.assert_created();
    let token = register.json::<serde_json::Value>()["data"]["token"]
        .as_str()
        .expect("token present")
        .to_string();

    app.get("/api/auth/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.email", "alice@example.com");

    app.put("/api/profile")
        .token(&token)
        .json(json!({
            "name": "Alice Updated",
            "avatar_index": 7,
        }))
        .await
        .assert_ok()
        .assert_json_path("data.name", "Alice Updated")
        .assert_json_path("data.avatar_index", 7);

    app.post("/api/auth/login")
        .json(json!({
            "email": "alice@example.com",
            "password": "wrong-password",
        }))
        .await
        .assert_unauthorized();

    app.post("/api/auth/login")
        .json(json!({
            "email": "alice@example.com",
            "password": "password123",
        }))
        .await
        .assert_ok();

    app.post("/api/auth/logout")
        .token(&token)
        .await
        .assert_no_content();

    Ok(())
}

#[laravel::test]
async fn protected_routes_require_authentication(app: Application) -> laravel::Result<()> {
    let _user = User::factory().create().await?;

    app.get("/api/projects").await.assert_unauthorized();
    app.get("/api/notifications").await.assert_unauthorized();

    Ok(())
}
