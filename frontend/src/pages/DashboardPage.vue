<script setup lang="ts">
import { useRouter } from 'vue-router'

const router = useRouter()

function logout() {
  localStorage.removeItem('session_token')
  router.push('/login')
}
</script>

<template>
  <div class="dashboard-root">
    <header class="dash-header">
      <h1>DentalPro Dashboard</h1>
      <button id="btn-logout" class="btn-logout" @click="logout">Sign out</button>
    </header>
    <main class="dash-main">
      <p>Welcome! Your practice data will appear here.</p>
    </main>
  </div>
</template>

<style scoped>
.dashboard-root {
  min-height: 100dvh;
  background: #0a0a12;
  color: #f1f5f9;
  font-family: 'Inter', system-ui, sans-serif;
}
.dash-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 1.25rem 2rem;
  border-bottom: 1px solid rgba(255,255,255,0.08);
  background: rgba(255,255,255,0.03);
}
.dash-header h1 { margin: 0; font-size: 1.25rem; font-weight: 700; }
.btn-logout {
  background: rgba(239,68,68,0.12);
  border: 1px solid rgba(239,68,68,0.3);
  color: #fca5a5;
  padding: 0.5rem 1.25rem;
  border-radius: 8px;
  cursor: pointer;
  font-size: 0.875rem;
  font-weight: 500;
  transition: background 0.2s;
}
.btn-logout:hover { background: rgba(239,68,68,0.22); }
.dash-main { padding: 2rem; color: #64748b; }
</style>
