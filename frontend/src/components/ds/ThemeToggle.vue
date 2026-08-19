<script setup lang="ts">
import { useTheme } from '../../utils/useTheme'

const { activeMode, toggleTheme } = useTheme()
</script>

<template>
  <button
    id="btn-theme-toggle"
    class="theme-toggle-btn"
    :aria-label="`Switch to ${activeMode === 'light' ? 'dark' : 'light'} mode`"
    title="Toggle Light / Dark Mode"
    @click="toggleTheme"
  >
    <!-- Sun icon for Dark Mode (click to go Light) -->
    <svg v-if="activeMode === 'dark'" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="12" cy="12" r="5" />
      <line x1="12" y1="1" x2="12" y2="3" />
      <line x1="12" y1="21" x2="12" y2="23" />
      <line x1="4.22" y1="4.22" x2="5.64" y2="5.64" />
      <line x1="18.36" y1="18.36" x2="19.78" y2="19.78" />
      <line x1="1" y1="12" x2="3" y2="12" />
      <line x1="21" y1="12" x2="23" y2="12" />
      <line x1="4.22" y1="19.78" x2="5.64" y2="18.36" />
      <line x1="18.36" y1="5.64" x2="19.78" y2="4.22" />
    </svg>

    <!-- Moon icon for Light Mode (click to go Dark) -->
    <svg v-else width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
      <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
    </svg>

    <span class="theme-label">{{ activeMode === 'light' ? 'Dark' : 'Light' }}</span>
  </button>
</template>

<style scoped>
.theme-toggle-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.4rem 0.75rem;
  border-radius: var(--radius-md);
  background: var(--surface-card);
  border: 1px solid var(--border-subtle);
  color: var(--text-primary);
  font-size: 0.8125rem;
  font-weight: var(--font-weight-semibold);
  cursor: pointer;
  box-shadow: var(--shadow-sm);
  transition: all var(--transition-fast);
}

.theme-toggle-btn:hover {
  background: var(--surface-card-hover);
  border-color: var(--color-teal-accent);
  transform: translateY(-1px);
}

.theme-label {
  text-transform: capitalize;
}
</style>
