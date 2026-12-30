# API Reference

Base URL: `http://localhost:8000/api`

All protected routes require:
```http
Authorization: Bearer <token>
Accept: application/json
Content-Type: application/json
```

---

## Response Conventions

- **Success (200 / 201):** `{ "message"?: string, "data": T }`
- **No Content (204):** Empty body (used for `DELETE` and `POST /auth/logout`)
- **Validation Error (422):** `{ "message": string, "errors": Record<string, string[]> }`
- **Auth / Permission Errors:** `401 Unauthorized`, `403 Forbidden`, `404 Not Found`, `409 Conflict`, `410 Gone`

---

## 1. Authentication

### `POST /api/auth/register` (Public)
Creates a new user and returns a personal access token.

**Request Body:**
```json
{
  "name": "Alice",
  "email": "alice@example.com",
  "password": "password123",
  "avatar_index": 3
}
```
- `name`: required, max 255
- `email`: required, valid email, unique
- `password`: required, min 8 characters
- `avatar_index`: optional integer `0..9` (default `0`)

**Response `201 Created`:**
```json
{
  "message": "User registered successfully",
  "data": {
    "user": { "id": 1, "name": "Alice", "email": "alice@example.com", "avatar_index": 3 },
    "token": "artisan_..."
  }
}
```

### `POST /api/auth/login` (Public)
```json
{
  "email": "alice@example.com",
  "password": "password123",
  "device_name": "web-chrome"
}
```
**Response `200 OK`:** Same shape as register (`data.user`, `data.token`).

### `GET /api/auth/me` (Auth)
Returns the authenticated user: `{ "data": User }`.

### `POST /api/auth/logout` (Auth)
Revokes all personal access tokens for the user. Returns `204 No Content`.

---

## 2. Profile

### `GET /api/profile` (Auth)
Returns `{ "data": User }`.

### `PUT /api/profile` (Auth)
Partial update — omit fields you don't want to change.
```json
{
  "name": "Alice Updated",
  "avatar_index": 7
}
```

---

## 3. Projects

### `GET /api/projects` (Auth)
Returns all projects owned or joined by the authenticated user.

### `POST /api/projects` (Auth)
Creates a project and automatically adds the creator as `Owner` in `project_users`.
```json
{
  "name": "Artisan Launch",
  "description": "Backend rewrite",
  "status": "Pending",
  "deadline": "2027-03-01"
}
```
- `status`: `"Pending" | "In Progress" | "Completed" | "Canceled"` (default `"Pending"`)

### `GET /api/projects/{project}` (Auth — Project Member)
Returns project details including `owner`, `members[]`, `sprints_count`, and `tasks_count`.

### `PUT /api/projects/{project}` (Auth — Owner Only)
Partial update of `name`, `description`, `status`, `deadline`.

### `DELETE /api/projects/{project}` (Auth — Owner Only)
Deletes the project and cascades related records. Returns `204 No Content`.

---

## 4. Project Members

### `GET /api/projects/{project}/members` (Auth — Project Member)
Lists all members of the project with their user info, `role`, and `status`.

### `PUT /api/projects/{project}/members/{member}` (Auth — Owner Only)
Updates a member's `role` (`"Manager" | "Member"`) or `status` (`"Active" | "Suspended"`).

### `DELETE /api/projects/{project}/members/{member}` (Auth — Owner Only)
Removes a member from the project. Returns `204 No Content`.

---

## 5. Invitations

### `POST /api/projects/{project}/invitations` (Auth — Owner or Manager)
Invites an existing user by email and creates a `project_invitation` notification.
```json
{
  "email": "bob@example.com",
  "role": "Member"
}
```
- Returns `201 Created`, or `409 Conflict` if already a member or already invited.

### `GET /api/invitations` (Auth)
Lists all `pending` invitations for the authenticated user.

### `POST /api/invitations/{invitation}/accept` (Auth — Invitee Only)
Accepts the invitation and adds the user to `project_users`. Returns `410 Gone` if already processed.

### `POST /api/invitations/{invitation}/decline` (Auth — Invitee Only)
Declines the invitation.

---

## 6. Sprints

### `GET /api/projects/{project}/sprints` (Auth — Project Member)
Returns `{ "data": { "project_id": 1, "project_name": "...", "sprints": Sprint[] } }`.

### `POST /api/sprints` (Auth — Owner or Manager)
```json
{
  "name": "Sprint 1",
  "project_id": 1,
  "description": "Core API",
  "status": "active",
  "must_start_at": "2027-01-10",
  "deadline": "2027-01-24"
}
```
- `status`: `"active" | "finished"` (default `"active"`)

### `GET /api/sprints/{sprint}` (Auth — Project Member)
### `PUT /api/sprints/{sprint}` (Auth — Owner or Manager)
### `DELETE /api/sprints/{sprint}` (Auth — Owner or Manager) -> `204 No Content`

---

## 7. Tasks

### `GET /api/tasks` (Auth)
- Without query params: Returns the authenticated user's assigned tasks grouped by project: `[{ project, tasks }]`.
- With `?project_id={id}`: Returns all tasks in that project (requires project membership).

### `POST /api/tasks` (Auth — Owner or Manager)
```json
{
  "task_name": "Implement Auth",
  "project_id": 1,
  "description": "Personal access tokens",
  "status": "Pending",
  "deadline": "2027-01-20"
}
```

### `GET /api/tasks/{task}` (Auth — Project Member)
Returns `{ "data": { "task": Task, "assignments": SprintTask[] } }`.

### `PUT /api/tasks/{task}` (Auth — Owner or Manager)
### `DELETE /api/tasks/{task}` (Auth — Owner or Manager) -> `204 No Content`

---

## 8. Sprint Tasks (Task Assignments)

### `GET /api/sprint-tasks` (Auth)
Lists sprint task assignments across the user's projects. Supports `?sprint_id={id}`.

### `POST /api/sprint-tasks` (Auth — Owner or Manager)
Assigns a task to a sprint and a project member, and notifies the assignee.
```json
{
  "sprint_id": 1,
  "task_id": 1,
  "assigned_to": 2,
  "comment": "High priority",
  "file_path": null
}
```
- Validates that `sprint` and `task` belong to the same project and `assigned_to` is a project member.

### `GET /api/sprint-tasks/{sprint_task}` (Auth — Project Member)
Returns `{ "data": { "sprint_task", "task", "sprint", "assignee" } }`.

### `PUT /api/sprint-tasks/{sprint_task}` (Auth — Owner or Manager)
### `PUT /api/sprint-tasks/{sprint_task}/status` (Auth — Assignee, Owner, or Manager)
```json
{ "status": "In Progress" }
```
### `DELETE /api/sprint-tasks/{sprint_task}` (Auth — Owner or Manager) -> `204 No Content`

---

## 9. Notifications

### `GET /api/notifications` (Auth)
Returns the user's notifications (`[]` when empty). Each item has `id`, `kind`, `title`, `message`, `data` (parsed JSON), `is_read`, `read_at`, `created_at`.

### `PUT /api/notifications/{notification}/read` (Auth — Recipient Only)
### `PUT /api/notifications/read-all` (Auth)
### `DELETE /api/notifications/{notification}` (Auth — Recipient Only) -> `204 No Content`

---

## TypeScript Interfaces

```ts
export interface User {
  id: number;
  name: string;
  email: string;
  avatar_index: number;
  email_verified_at: string | null;
  created_at: string;
  updated_at: string;
}

export type ProjectStatus = 'Pending' | 'In Progress' | 'Completed' | 'Canceled';
export type SprintStatus = 'active' | 'finished';
export type MemberRole = 'Owner' | 'Manager' | 'Member';
export type MemberStatus = 'Active' | 'Suspended';

export interface Project {
  id: number;
  name: string;
  description: string | null;
  status: ProjectStatus;
  deadline: string | null;
  owner_id: number;
  created_at: string;
  updated_at: string;
}

export interface Sprint {
  id: number;
  name: string;
  description: string | null;
  project_id: number;
  status: SprintStatus;
  must_start_at: string | null;
  finished_at: string | null;
  deadline: string | null;
  created_at: string;
  updated_at: string;
}

export interface Task {
  id: number;
  task_name: string;
  project_id: number;
  description: string | null;
  status: ProjectStatus;
  started_at: string | null;
  finished_at: string | null;
  deadline: string | null;
  created_at: string;
  updated_at: string;
}

export interface SprintTask {
  id: number;
  sprint_id: number;
  task_id: number;
  assigned_to: number;
  file_path: string | null;
  comment: string | null;
  created_at: string;
  updated_at: string;
}

export interface AppNotification {
  id: number;
  kind: 'project_invitation' | 'task_assigned' | string;
  title: string;
  message: string;
  data: Record<string, unknown> | null;
  is_read: boolean;
  read_at: string | null;
  created_at: string;
}
```
