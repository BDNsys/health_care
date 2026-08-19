# 🦷 DentalCare Pro – Practice Management System

> A high-fidelity, cross-platform dental practice management ecosystem designed for clinical efficiency, role-based workflows, and patient engagement.

---

## 🏛️ Ecosystem & Architecture

DentalCare Pro operates as a unified monorepo supporting **Web**, **Desktop (Windows/macOS/Linux)**, and **Mobile (Android/iOS)** via a dual-mode Rust Tauri shell and a Django Ninja REST API.

```
dental_project/
├── backend/                  # Django Ninja REST API (Python 3.13)
│   ├── config/               # Django settings, CORS & JWT setup
│   ├── users/                # Google OAuth PKCE, JWT services, User model
│   └── manage.py
├── frontend/                 # Vue 3 + TypeScript + Vite SPA
│   ├── src/
│   │   ├── assets/           # "Clinical Clarity" CSS Tokens & Light/Dark themes
│   │   ├── components/       # Design System UI components (Buttons, Cards, Badges)
│   │   ├── pages/            # Role-based pages (Login, Dashboard)
│   │   ├── router/           # Vue Router guards & OAuth callback handler
│   │   └── utils/            # PKCE S256 crypto helpers & Theme switcher
│   ├── public/               # Build output destination for Rust static server
│   └── apps/desktop-mobile/
│       └── src-tauri/        # Rust Tauri Shell (Desktop/Mobile + Axum Web Gateway)
├── AGENTS.md                 # AI Agent instructions & architectural rules
└── README.md
```

---

## ⚡ Tech Stack

| Layer | Technology |
|---|---|
| **Frontend SPA** | Vue 3 (Composition API `<script setup lang="ts">`), Vite, Vue Router, Pinia |
| **Design System** | "Clinical Clarity" CSS Tokens, Public Sans typography, 8px rounded corners |
| **Backend API** | Django 6.1 + Django Ninja REST API (Python 3.13), SimpleJWT |
| **Desktop / Mobile Shell** | Rust + Tauri v2 |
| **Web Gateway (Standalone)**| Axum HTTP Reverse Proxy + `rusqlite` SQLite session cache |
| **Authentication** | Google OAuth 2.0 with **PKCE (S256)** flow |

---

## 🎨 Design System: "Clinical Clarity"

Built specifically for high-stress clinical environments (reception desks and operatory rooms):

- **Primary Color**: Deep Teal (`#0f4c5c`) – Authority, precision, and trust.
- **Accents & Soft Blues**: Medical Accent Teal (`#00a896`), Soft Blue surfaces (`#e8f1f5`).
- **Typography**: `Public Sans` – Neutral, highly readable sans-serif typography.
- **Shape Language**: 8px rounded corners (`--radius-md: 8px`) balancing modern aesthetics with clinical precision.
- **Theme Support**: Seamless **Light Mode** and **Dark Mode** with system preference fallback.

---

## 👥 Role-Based Workflows

### 1. 📋 Receptionist Dashboard
- High-volume patient counters (Total Scheduled, Checked In, In Room, Pending Payment).
- Quick action triggers ("New Patient", "Check-in", "Process Payment").
- Daily timeline with procedure status and operatory room assignments.

### 2. 🩺 Doctor & Nurse Interface
- Deep-dive patient clinical context (primary concerns, allergies, visit history).
- Clinical note-taking editor with live auto-saving draft indicator.
- Operatory queue manager ("In Room" vs. "Waiting" status).

### 3. 👤 Patient Portal
- Personalized patient greeting and dental health status summary.
- Upcoming appointment cards with doctor & suite details.
- Self-service appointment booking and rescheduling requests.

---

## 🔒 Security & OAuth PKCE Flow

Authentication follows the RFC 7636 **PKCE (Proof Key for Code Exchange)** authorization code flow:

1. **Client-side (Vue / Tauri)**: Generates a 128-char `code_verifier`, derives the SHA-256 `code_challenge`, and redirects to Google OAuth.
2. **Callback**: Google redirects to `/auth/callback?code=...&state=...`.
3. **Token Exchange**: Vue POSTs `{ code, code_verifier, redirect_uri }` to Django Ninja `/api/user/auth/google/pkce`.
4. **Backend**: Django exchanges code + verifier + server-side `GOOGLE_CLIENT_SECRET` with Google, verifies the ID token, upserts the user, and issues secure JWTs. No client secrets are exposed to the frontend.

---

## 🚀 Getting Started

### Prerequisites
- **Node.js**: `v20+` and `pnpm`
- **Python**: `3.13+` and `uv` package manager
- **Rust**: `1.80+` (if building Tauri desktop/mobile binary)

### 1. Backend Setup (Django Ninja)

```bash
cd backend

# Create virtual environment & install dependencies
uv sync

# Create backend .env file
cp .env.example .env

# Run database migrations
python manage.py migrate

# Start Django dev server (Port 8000)
python manage.py runserver
```

**Required `backend/.env` variables**:
```env
GOOGLE_CLIENT_ID=your-google-client-id
GOOGLE_CLIENT_SECRET=your-google-client-secret
JWT_SECRET=your-secure-jwt-secret
```

---

### 2. Frontend Setup (Vue 3 + Vite)

```bash
cd frontend

# Install node dependencies
pnpm install

# Create frontend .env file
cp .env.example .env

# Start Vite dev server (Port 8080)
pnpm dev
```

**Required `frontend/.env` variables**:
```env
VITE_GOOGLE_CLIENT_ID=your-google-client-id
VITE_GOOGLE_REDIRECT_URI=http://localhost:8080/auth/callback
```

---

### 3. Desktop / Mobile App (Tauri v2)

```bash
cd frontend

# Run desktop app in development mode
pnpm tauri dev

# Build production bundle (outputs static web files to /public for Tauri)
pnpm build
```

---

## 🤖 AI Agent Guidelines

If you are developing with AI coding assistants (Gemini, Claude, Cursor, Copilot), please consult [`AGENTS.md`](file:///home/nazri/workspace/bdn/dental_project/AGENTS.md) for architectural rules, role mandates, and coding conventions.
