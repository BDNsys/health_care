<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    variant?: 'primary' | 'secondary' | 'quick-action' | 'ghost' | 'danger'
    size?: 'sm' | 'md' | 'lg'
    disabled?: boolean
    loading?: boolean
  }>(),
  {
    variant: 'primary',
    size: 'md',
    disabled: false,
    loading: false,
  }
)

const classes = computed(() => [
  'btn-base',
  `btn-${props.variant}`,
  `btn-size-${props.size}`,
  { 'btn-loading': props.loading },
])
</script>

<template>
  <button
    :class="classes"
    :disabled="disabled || loading"
    v-bind="$attrs"
  >
    <span v-if="loading" class="spinner" aria-hidden="true" />
    <slot v-else />
  </button>
</template>

<style scoped>
.btn-base {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  font-family: var(--font-family-sans);
  font-weight: var(--font-weight-semibold);
  border-radius: var(--radius-md);
  border: 1px solid transparent;
  cursor: pointer;
  white-space: nowrap;
  transition: all var(--transition-fast);
}

.btn-size-sm { padding: 0.375rem 0.75rem; font-size: 0.8125rem; }
.btn-size-md { padding: 0.625rem 1.25rem; font-size: 0.875rem; }
.btn-size-lg { padding: 0.75rem 1.5rem; font-size: 1rem; }

.btn-primary {
  background-color: var(--color-teal-deep);
  color: #ffffff;
}
.btn-primary:hover:not(:disabled) {
  background-color: var(--color-teal-primary);
  transform: translateY(-1px);
  box-shadow: var(--shadow-md);
}

.btn-secondary {
  background-color: var(--color-soft-blue-100);
  color: var(--color-teal-deep);
  border-color: var(--color-soft-blue-300);
}
.btn-secondary:hover:not(:disabled) {
  background-color: var(--color-soft-blue-200);
  border-color: var(--color-teal-light);
}

.btn-quick-action {
  background: var(--surface-card);
  border-color: var(--border-subtle);
  color: var(--color-teal-deep);
  box-shadow: var(--shadow-sm);
}
.btn-quick-action:hover:not(:disabled) {
  background: var(--color-soft-blue-50);
  border-color: var(--color-teal-accent);
  color: var(--color-teal-primary);
  box-shadow: var(--shadow-md);
}

.btn-ghost {
  background: transparent;
  color: var(--text-secondary);
}
.btn-ghost:hover:not(:disabled) {
  background: var(--surface-card-hover);
  color: var(--text-primary);
}

.btn-danger {
  background-color: var(--color-error);
  color: #ffffff;
}

.btn-base:disabled {
  opacity: 0.6;
  cursor: not-allowed;
  transform: none !important;
  box-shadow: none !important;
}

.spinner {
  width: 1rem;
  height: 1rem;
  border: 2px solid currentColor;
  border-top-color: transparent;
  border-radius: 50%;
  animation: spin 0.6s linear infinite;
}
@keyframes spin { to { transform: rotate(360deg); } }
</style>
