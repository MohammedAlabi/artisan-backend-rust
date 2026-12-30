# Architecture & Database Design

## Project Structure

```text
├── database/
│   └── migrations/          # Forward-only Rust migrations compiled into the binary
├── docs/                    # API, Frontend, and Architecture documentation
├── src/
│   ├── app.rs               # Application::configure() — auth, routing, middleware
│   ├── http/
│   │   └── handlers/        # Lean resource-oriented HTTP handlers
│   ├── models/              # #[model], #[policy], and #[factory] colocated per domain
│   └── routes/
│       └── api.rs           # All /api/* route registrations
└── tests/                   # End-to-end HTTP feature tests (#[laravel::test])
```

## Entity-Relationship Diagram

```mermaid
erDiagram
    USERS ||--o{ PROJECTS : owns
    USERS ||--o{ PROJECT_USERS : joins
    PROJECTS ||--o{ PROJECT_USERS : has
    PROJECTS ||--o{ PROJECT_INVITATIONS : sends
    USERS ||--o{ PROJECT_INVITATIONS : receives
    PROJECTS ||--o{ SPRINTS : contains
    PROJECTS ||--o{ TASKS : contains
    SPRINTS ||--o{ SPRINT_TASKS : schedules
    TASKS ||--o{ SPRINT_TASKS : assigned_in
    USERS ||--o{ SPRINT_TASKS : assigned_to
    USERS ||--o{ APP_NOTIFICATIONS : receives
```

## Laravel for Rust Best Practices Applied

- **No mass-assignment vulnerabilities:** Every endpoint validates into a typed `#[laravel::input]` struct.
- **Explicit Authorization:** Every protected resource checks `ProjectPolicy`, `SprintPolicy`, `TaskPolicy`, or `SprintTaskPolicy` before reading or mutating data.
- **Forward-only Transactional Migrations:** Every migration runs inside `&mut Transaction<'_>`.
- **Isolated Feature Tests:** Every test uses `#[laravel::test]` with `refresh_database()` on an in-memory SQLite database.
