use laravel::auth::Authenticate;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{
    auth, invitations, notifications, profile, project_members, projects, sprint_tasks, sprints,
    tasks,
};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route.post("/auth/register", auth::register);
    route.post("/auth/login", auth::login);

    route.middleware(Authenticate::default()).group(|route| {
        route.get("/auth/me", auth::me);
        route.post("/auth/logout", auth::logout);

        route.get("/profile", profile::show);
        route.put("/profile", profile::update);

        route.get("/projects", projects::index);
        route.post("/projects", projects::store);
        route.get("/projects/{project}", projects::show);
        route.put("/projects/{project}", projects::update);
        route.delete("/projects/{project}", projects::destroy);

        route.get("/projects/{project}/members", project_members::index);
        route.put("/projects/{project}/members/{project_user}", project_members::update);
        route.delete("/projects/{project}/members/{project_user}", project_members::destroy);

        route.post("/projects/{project}/invitations", invitations::store);
        route.get("/invitations", invitations::index);
        route.post("/invitations/{project_invitation}/accept", invitations::accept);
        route.post("/invitations/{project_invitation}/decline", invitations::decline);

        route.get("/projects/{project}/sprints", sprints::index);
        route.post("/sprints", sprints::store);
        route.get("/sprints/{sprint}", sprints::show);
        route.put("/sprints/{sprint}", sprints::update);
        route.delete("/sprints/{sprint}", sprints::destroy);

        route.get("/tasks", tasks::index);
        route.post("/tasks", tasks::store);
        route.get("/tasks/{task}", tasks::show);
        route.put("/tasks/{task}", tasks::update);
        route.delete("/tasks/{task}", tasks::destroy);

        route.get("/sprint-tasks", sprint_tasks::index);
        route.post("/sprint-tasks", sprint_tasks::store);
        route.get("/sprint-tasks/{sprint_task}", sprint_tasks::show);
        route.put("/sprint-tasks/{sprint_task}", sprint_tasks::update);
        route.put("/sprint-tasks/{sprint_task}/status", sprint_tasks::update_status);
        route.delete("/sprint-tasks/{sprint_task}", sprint_tasks::destroy);

        route.get("/notifications", notifications::index);
        route.put("/notifications/{app_notification}/read", notifications::mark_read);
        route.put("/notifications/read-all", notifications::mark_all_read);
        route.delete("/notifications/{app_notification}", notifications::destroy);
    });
}
