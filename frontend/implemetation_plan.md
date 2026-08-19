# DentalPro – Implementation Plan

> **Stack**: Vue 3 + Vite (frontend) · Tauri 2 + Rust (shell) · SQLite via rusqlite · Axum HTTP · Google OAuth 2.0

---

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────────┐
│                       DentalPro App                             │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              Vue 3 + Vite (Shared Frontend)              │  │
│  │  src/pages/ · src/router/ · src/components/             │  │
│  └──────────────────────┬───────────────────────────────────┘  │
│                         │  Build → /public/                     │
│             ┌───────────┴──────────────┐                       │
│             │                          │                       │
│    ┌────────▼─────────┐    ┌──────────▼────────────────┐      │
│    │  Tauri Shell      │    │   Axum HTTP Server         │      │
│    │  (Desktop/Mobile) │    │   WEB_MODE=1               │      │
│    │                   │    │   Serves /public + /api    │      │
│    │  IPC Commands:    │    │                            │      │
│    │  cmd_*()          │    │  Routes:                   │      │
│    └────────┬──────────┘    │  POST /api/auth/google/..  │      │
│             │               │  GET  /api/auth/validate   │      │
│             └───────┬───────┘  POST /api/auth/logout     │      │
│                     │          GET  /*  (SPA fallback)   │      │
│                     │       └────────────────────────────┘      │
│                     │                                           │
│          ┌──────────▼──────────────────────────────┐          │
│          │          Rust Business Logic              │          │
│          │  services/auth_service.rs                 │          │
│          │  repositories/user_repository.rs          │          │
│          │  repositories/session_repository.rs       │          │
│          │  db/pool.rs · db/migrations.rs            │          │
│          └──────────┬───────────────────────────────┘          │
│                     │                                           │
│          ┌──────────▼──────────┐                               │
│          │   SQLite (bundled)  │                               │
│          │   dental_pro.sqlite │                               │
│          └─────────────────────┘                               │
└─────────────────────────────────────────────────────────────────┘
```

---

## 1 · Project Structure

```
dental_project/
├── public/                        ← Vite build output (web-served root)
│   ├── index.html
│   └── assets/
│
└── frontend/
    ├── .env.example               ← Copy → .env and fill credentials
    ├── vite.config.ts             ← outDir → ../../public
    │
    ├── src/
    │   ├── main.ts                ← createApp + router + pinia
    │   ├── App.vue                ← <RouterView />
    │   ├── router/
    │   │   └── index.ts           ← routes + auth navigation guard
    │   └── pages/
    │       ├── LoginPage.vue      ← Google sign-in (web redirect / Tauri IPC)
    │       └── DashboardPage.vue  ← protected route placeholder
    │
    └── apps/desktop-mobile/
        └── src-tauri/
            ├── Cargo.toml
            └── src/
                ├── main.rs        ← Dual-mode: Tauri OR WEB_MODE Axum
                ├── lib.rs         ← Module wiring, Tauri builder, run_web_server()
                │
                ├── db/
                │   ├── pool.rs        ← Arc<Mutex<Connection>> + init_pool()
                │   └── migrations.rs  ← Versioned SQL migrations
                │
                ├── models/
                │   ├── user.rs        ← User, CreateUserInput
                │   └── session.rs     ← Session, SessionStatus
                │
                ├── repositories/
                │   ├── user_repository.rs     ← CRUD for users table
                │   └── session_repository.rs  ← CRUD for sessions table
                │
                ├── services/
                │   └── auth_service.rs   ← Google code exchange, JWT, logout
                │
                ├── commands/
                │   └── auth.rs   ← Tauri IPC: cmd_exchange_google_code, etc.
                │
                └── routes/
                    └── mod.rs    ← Axum router: /api/* + SPA fallback
```

---

## 2 · Database Schema (SQLite)

| Table | Key columns | Notes |
|---|---|---|
| `schema_versions` | `version`, `applied_at` | Migration tracker |
| `users` | `id` (UUID), `google_sub`, `email`, `display_name`, `avatar_url` | Upserted on Google login |
| `sessions` | `id`, `user_id→users`, `token_hash`, `expires_at` | Hash of JWT, 7-day TTL |
| `patients` | `id`, `clinic_id`, `first_name`, `last_name`, `dob`, `phone` | Core clinical data |
| `appointments` | `id`, `patient_id→patients`, `scheduled_at`, `duration_min`, `status` | Indexed on patient + time |

> Migrations run automatically on startup via `db::migrations::run()`.

---

## 3 · Authentication Flow

### Web (browser)
```
User clicks "Continue with Google"
  → window.location.href = Google OAuth URL (redirect_uri = /auth/callback)
  → Google redirects to /auth/callback?code=xxx
  → Vue onMounted() reads code → POST /api/auth/google/callback
  → Rust: exchanges code with Google, upserts user, mints JWT
  → JWT stored in localStorage → navigate to /dashboard
```

### Desktop / Mobile (Tauri IPC)
```
User clicks "Continue with Google"
  → invoke('cmd_google_login')          [TODO: implement system browser opener]
  → Tauri opens system browser → OAuth flow
  → Deep-link callback delivers code
  → invoke('cmd_exchange_google_code', { code })
  → Same Rust logic: upsert user, mint JWT
  → JWT stored in localStorage (Tauri webview)
```

---

## 4 · Route Map

### Vue Router (`src/router/index.ts`)

| Path | Component | Auth required |
|---|---|---|
| `/` | redirect → `/login` | — |
| `/login` | `LoginPage.vue` | No |
| `/dashboard` | `DashboardPage.vue` | **Yes** |
| `/*` | redirect → `/login` | — |

### Axum HTTP (`routes/mod.rs`)

| Method | Path | Handler |
|---|---|---|
| `POST` | `/api/auth/google/callback` | Exchange code, return JWT |
| `GET` | `/api/auth/validate` | Validate Bearer token |
| `POST` | `/api/auth/logout` | Revoke all user sessions |
| `GET` | `/api/health` | Health check `{"status":"ok"}` |
| `GET` | `/*` | Serve `/public` (SPA fallback to `index.html`) |

---

## 5 · Running the App

### Prerequisites
1. **Rust** ≥ 1.77.2 (`rustup update stable`)
2. **Node.js** ≥ 20 + `pnpm`
3. **Tauri CLI** (`cargo install tauri-cli` or `pnpm add -g @tauri-apps/cli`)
4. Copy `.env.example` → `.env` and set your Google OAuth credentials

### Web (browser only)
```bash
# 1. Build the Vue SPA into /public
cd frontend && pnpm build

# 2. Start Rust web server
cd apps/desktop-mobile/src-tauri
WEB_MODE=1 PORT=3000 cargo run

# Open http://localhost:3000
```

### Desktop (Tauri dev mode)
```bash
cd frontend
pnpm tauri dev
```

### Mobile (Android)
```bash
cd frontend
pnpm tauri android dev
```

---

## 6 · Environment Variables

| Variable | Where | Purpose |
|---|---|---|
| `VITE_GOOGLE_CLIENT_ID` | `.env` (frontend) | Google OAuth client ID for JS |
| `VITE_GOOGLE_REDIRECT_URI` | `.env` (frontend) | OAuth redirect URI |
| `GOOGLE_CLIENT_ID` | `.env` (Rust) | Same, for server-side exchange |
| `GOOGLE_CLIENT_SECRET` | `.env` (Rust) | **Never expose to frontend** |
| `GOOGLE_REDIRECT_URI` | `.env` (Rust) | Must match Google Cloud Console |
| `JWT_SECRET` | `.env` (Rust) | ≥ 32 random chars in production |
| `DATABASE_URL` | `.env` (Rust) | Path to `.sqlite` file |
| `WEB_MODE` | shell | Set to `1` to run Axum instead of Tauri |
| `PORT` | shell | HTTP port (default 3000) |
| `STATIC_DIR` | shell | Path to built SPA (default `public`) |

---

## 7 · Next Steps / TODO

- [ ] **Google Console setup**: Add OAuth 2.0 credentials, set allowed redirect URIs
- [ ] **Tauri deep-link plugin**: Implement system-browser open + custom URI scheme for mobile OAuth (`tauri-plugin-deep-link`)
- [ ] **SHA-256 hashing**: Replace `DefaultHasher` in `auth_service.rs` with `sha2` crate for production-safe token hashing
- [ ] **Patient CRUD**: Add `patient_repository.rs` and corresponding Axum routes + Tauri commands
- [ ] **Appointment CRUD**: Same pattern
- [ ] **Vue stores**: Add Pinia stores for `auth`, `patients`, `appointments`
- [ ] **Dashboard UI**: Build out the clinical dashboard pages
- [ ] **CI / CD**: GitHub Actions matrix for web build + Tauri bundle (Windows, macOS, Linux, Android)
- [ ] **HTTPS**: Add TLS to Axum server for production web deployments
- [ ] **Role-based access**: Extend `users` table with `role` column; add middleware guard

---

## 8 · Key Design Decisions

| Decision | Rationale |
|---|---|
| **Shared Vue frontend** | Single codebase for web, desktop, and mobile |
| **Vite outDir → /public** | Rust Axum `ServeDir` picks up the build automatically |
| **rusqlite bundled** | No system SQLite dependency; works on all platforms including Android |
| **Dual-mode main.rs** | `WEB_MODE=1` → Axum; otherwise → Tauri. Same binary, two runtime modes |
| **Repository pattern** | Isolates DB logic; easy to swap SQLite for PostgreSQL later |
| **JWT + DB session** | Stateless token + stateful revocation via `sessions` table |
| **Arc<Mutex<Connection>>** | Simple thread safety; upgrade to `r2d2` pool when concurrency demands it |
