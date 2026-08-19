<script setup lang="ts">
defineProps<{
  title: string
  subtitle?: string
  icon?: string
}>()
</script>

<template>
  <button class="quick-action-card" v-bind="$attrs">
    <div class="action-icon">
      <slot name="icon">
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <line x1="12" y1="5" x2="12" y2="19" />
          <line x1="5" y1="12" x2="19" y2="12" />
        </svg>
      </slot>
    </div>
    <div class="action-text">
      <span class="action-title">{{ title }}</span>
      <span v-if="subtitle" class="action-subtitle">{{ subtitle }}</span>
    </div>
  </button>
</template>

<style scoped>
.quick-action-card {
  display: flex;
  align-items: center;
  gap: 0.875rem;
  width: 100%;
  background: var(--surface-card);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  padding: 0.875rem 1rem;
  cursor: pointer;
  box-shadow: var(--shadow-sm);
  transition: all var(--transition-fast);
  text-align: left;
}

.quick-action-card:hover {
  background: var(--color-soft-blue-50);
  border-color: var(--color-teal-accent);
  box-shadow: var(--shadow-md);
  transform: translateY(-1px);
}

.action-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  border-radius: var(--radius-sm);
  background-color: var(--color-soft-blue-100);
  color: var(--color-teal-deep);
  flex-shrink: 0;
}

.action-text {
  display: flex;
  flex-direction: column;
}

.action-title {
  font-size: 0.9375rem;
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
}

.action-subtitle {
  font-size: 0.75rem;
  color: var(--text-muted);
  margin-top: 0.125rem;
}
</style>
