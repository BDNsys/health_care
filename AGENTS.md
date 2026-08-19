# DentalCare Pro – AI Agent Guidelines & Architecture Rules (`AGENTS.md`)

This document serves as the master instruction set for all AI Coding Agents (Frontend, Backend, Desktop/Mobile, and Design System Agents) working on the **DentalCare Pro Appointment System**.

---

## 🏛️ Project Architecture & Ecosystem

```
dental_project/
├── backend/                  # Django Ninja REST API (Python 3.13)
│   ├── config/               # Settings, CORS, JWT config
│   ├── users/                # Auth (Google OAuth PKCE, One Tap), Users model, JWT services
│   └── manage.py
├── frontend/                 # Vue 3 + TypeScript + Vite SPA
│   ├── src/
│   │   ├── assets/           # Design System tokens & CSS ("Clinical Clarity")
│   │   ├── components/       # Reusable UI & Design System components
│   │   ├── pages/            # Role-based pages (Login, Reception, Doctor/Nurse, Patient)
│   │   ├── router/           # Vue Router with auth guards & OAuth callback handlers
│   │   └── utils/            # PKCE crypto helpers, API client
│   ├── public/               # Build output destination for Rust static server
│   └── apps/desktop-mobile/
│       └── src-tauri/        # Rust Tauri Shell (Desktop + Mobile + Axum Web Gateway)
```

---

## 🤖 Agent Roles & Responsibilities

### 1. 🎨 Design System Agent ("Clinical Clarity")
- **Mandate**: Enforce the **"Clinical Clarity"** visual language across all Vue components.
- **Rules**:
  - Primary Color: **Deep Teal (`#0f4c5c`)**.
  - Shape Language: **8px rounded corners (`--radius-md: 8px`)** for clinical precision and warmth.
  - Typography: **Public Sans** font family.
  - Color Tokens: High-contrast surfaces for readability in clinical settings (reception desk & operatory rooms).
  - Micro-animations: Smooth state transitions (`150ms–250ms cubic-bezier`).
  - No inline styles or ad-hoc Tailwind colors; always reference CSS custom properties in `design-system.css`.

### 2. ⚡ Frontend Agent (Vue 3 + Vite + TypeScript)
- **Mandate**: Implement high-fidelity, role-based views and state management.
- **User Roles & Core Features**:
  - **Receptionist**: High-volume patient tracking, quick actions ("New Patient", "Check-in", "Payment"), real-time timeline.
  - **Doctor / Nurse**: Immediate clinical context (patient history, primary concern), quick note-taking with auto-save drafts, "In Room" vs "Waiting" status toggle.
  - **Patient Portal**: Personalized greeting, upcoming appointment cards, rescheduling flow, stream-lined booking.
- **Rules**:
  - Use Vue 3 `<script setup lang="ts">` composition API.
  - PKCE auth flow must generate `code_verifier` and `code_challenge` (S256) client-side before redirecting to Google.
  - Store tokens safely; clear PKCE params from `sessionStorage` after token exchange.

### 3. 🐍 Backend Agent (Django Ninja + Python 3.13)
- **Mandate**: Provide secure, high-performance API endpoints for authentication and clinical data.
- **Rules**:
  - Use `django-ninja` schemas for request/response validation (`GooglePkceIn`, `TokenOut`).
  - `client_secret` stays strictly server-side in `backend/.env`.
  - Always convert `user.id` (UUID) to string (`str(user.id)`) before JSON serialization in JWTs and API payloads.
  - Maintain CORS settings to support both Vite dev server (`http://localhost:8080`) and Rust Axum gateway (`http://localhost:3000`).

### 4. 🦀 Desktop/Mobile Agent (Rust + Tauri v2 + Axum)
- **Mandate**: Maintain dual-mode binary capability (Tauri desktop/mobile shell OR Axum web gateway).
- **Rules**:
  - **Desktop/Mobile Mode**: Handle Tauri IPC commands (`cmd_google_pkce_login`, `cmd_validate_session`).
  - **Web Mode (`WEB_MODE=1`)**: Act as an Axum HTTP reverse proxy forwarding `/api/*` to Django Ninja while serving pre-built `/public` SPA.
  - **Database Cache**: Maintain local SQLite schema migrations (`rusqlite`) for offline appointment caching.

---

## 🔒 Security & Data Integrity Rules

1. **HIPAA & Patient Data**: Never log sensitive patient information or bearer tokens to stdout.
2. **PKCE S256**: All OAuth authentication must use PKCE with `code_challenge_method=S256`.
3. **Secrets Management**:
   - `VITE_GOOGLE_CLIENT_ID` is public.
   - `GOOGLE_CLIENT_SECRET` and `JWT_SECRET` belong exclusively in `backend/.env`.
