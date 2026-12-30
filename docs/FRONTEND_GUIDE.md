# Frontend Integration Guide

This guide gives you everything you need to build a React, Vue, Svelte, Next.js, or Flutter frontend against this API without guesswork.

## 1. Authentication Flow

1. Call `POST /api/auth/register` or `POST /api/auth/login`.
2. Store `response.data.token` (e.g., in memory / `localStorage` / secure storage).
3. Attach `Authorization: Bearer <token>` and `Accept: application/json` to every subsequent request.
4. On app startup, call `GET /api/auth/me` to restore the session. If it returns `401`, clear the token and redirect to `/login`.

## 2. Minimal TypeScript API Client

```ts
const API_BASE = import.meta.env.VITE_API_URL ?? 'http://localhost:8000/api';

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
    public errors?: Record<string, string[]>,
  ) {
    super(message);
  }
}

export async function api<T>(path: string, options: RequestInit = {}): Promise<T> {
  const token = localStorage.getItem('artisan_token');
  const headers: Record<string, string> = {
    Accept: 'application/json',
    'Content-Type': 'application/json',
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(options.headers as Record<string, string> | undefined),
  };

  const res = await fetch(`${API_BASE}${path}`, { ...options, headers });

  if (res.status === 204) {
    return undefined as T;
  }

  const body = await res.json().catch(() => ({}));

  if (!res.ok) {
    throw new ApiError(res.status, body.message ?? 'Request failed', body.errors);
  }

  return body.data as T;
}
```

## 3. Role-Based UI Permissions Matrix

Use the current user's role in `project.members` to show/hide controls:

| Action | Owner | Manager | Member |
| --- | :---: | :---: | :---: |
| View project, sprints, tasks | Yes | Yes | Yes |
| Edit / delete project | Yes | No | No |
| Manage member roles / remove members | Yes | No | No |
| Invite new members | Yes | Yes | No |
| Create / edit / delete sprints | Yes | Yes | No |
| Create / edit / delete tasks | Yes | Yes | No |
| Assign tasks to sprints (`sprint-tasks`) | Yes | Yes | No |
| Update status of own assigned task | Yes | Yes | Yes (if assigned) |

## 4. Recommended Screens

1. **Auth:** Login & Register (with avatar picker `0..9`).
2. **Dashboard / Projects:** List from `GET /api/projects`, Create Project modal.
3. **Project Detail:** Tabs for **Overview & Members** (`GET /api/projects/{id}`), **Sprints** (`GET /api/projects/{id}/sprints`), **Tasks** (`GET /api/tasks?project_id={id}`), and **Invite Member** modal.
4. **My Tasks:** Grouped view from `GET /api/tasks` with quick status toggle (`PUT /api/sprint-tasks/{id}/status`).
5. **Inbox / Notifications & Invitations:** Poll or fetch `GET /api/notifications` and `GET /api/invitations` with Accept/Decline buttons.
