# Artisan Project Manager — Backend (Laravel for Rust)

A high-performance, type-safe Project Management REST API rewritten from legacy Laravel PHP into **[Laravel for Rust](https://laravel.com/rust)** (`laravel-rust` 0.7), built on **Tokio** and **Axum**.

## Highlights

- **Compile-time safety:** Typed models, typed query columns, typed request validation (`#[laravel::input]`), and explicit authorization policies (`#[policy]`).
- **Token-based API Authentication:** Built-in Personal Access Tokens (`artisan_` prefix) for SPAs, mobile apps, and external clients.
- **Zero-dependency local setup:** Configured for SQLite out of the box, with PostgreSQL support included for production.
- **Complete Frontend Documentation:** Ready-to-use API reference, TypeScript types, and frontend integration guide in `docs/`.

---

## Documentation

| Document | Description |
| --- | --- |
| [`docs/API_REFERENCE.md`](docs/API_REFERENCE.md) | Every endpoint, request/response JSON, status codes, and TypeScript interfaces |
| [`docs/FRONTEND_GUIDE.md`](docs/FRONTEND_GUIDE.md) | Auth flow, typed `fetch` client, error handling, and role-based UI permissions |
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Database schema (ERD), folder layout, and Laravel Rust best practices |

---

## Quick Start

### Prerequisites
- **Rust** `1.99+` (`rustup`)
- **Laravel CLI** (`irm https://laravel.com/install.ps1 | iex` on Windows, or `curl -fsSL https://laravel.com/install.sh | sh` on macOS/Linux)
- **Node.js** LTS (for Vite/Inertia if using the web layer)

### Setup & Run

```bash
# 1. Run database migrations
laravel migrate

# 2. Start the development server
laravel dev
```

The API will be available at `http://localhost:8000/api`.

### Running Tests

```bash
cargo test
```

All tests run against an isolated in-memory SQLite database with automatic transaction rollbacks (`refresh_database()`).

---

## Bugs Fixed from the Legacy PHP Project

1. **Broken `sprint_tasks.assigned_to` Foreign Key Mismatch:** The legacy migration constrained `assigned_to` to `project_users.id`, while `SprintTaskController` validated `exists:users,id` and queried `User::find(...)`, causing FK failures and broken `TaskController::index` lookups. **Fixed:** `assigned_to` now consistently references `users.id` with membership validation.
2. **Missing Authorization on `inviteMember` & `TaskController::store`:** Any authenticated user could invite members or create tasks in any project. **Fixed:** Enforced `ProjectPolicy::manage` (Owner/Manager only).
3. **Global Data Leak in `SprintTaskController::index`:** Previously returned all sprint tasks across all projects in the database. **Fixed:** Scoped strictly to projects the authenticated user belongs to (with optional `?sprint_id=` filter).
4. **`NotificationController::index` Crash on Empty State:** `$data` was uninitialized in PHP, causing a runtime crash when a user had zero notifications. **Fixed:** Always returns `{ "data": [] }` cleanly, plus added `mark_read`, `mark_all_read`, and `destroy` endpoints.
5. **Wrong HTTP Status Codes:** Duplicate invitations returned `404` instead of `409 Conflict`; missing project on sprints returned `302` instead of using a clean RESTful route `GET /api/projects/{project}/sprints`. **Fixed.**
6. **Missing Cross-Project Validation on Sprint Tasks:** Previously allowed attaching a task from Project A to a sprint in Project B, or assigning a non-member. **Fixed:** Validated that sprint and task belong to the same project and the assignee is an active member.
7. **Missing Sprint Status Updates:** `SprintController::update` omitted `status` validation. **Fixed:** Supports updating `status` (`active` | `finished`).
8. **Inconsistent JSON Keys & Response Shapes:** Fixed spaces in JSON keys (`project name` -> `project_name`), typos (`erorrResponse`, `is_readed`), and standardized all responses to `{ "data": ..., "message": ... }`.
