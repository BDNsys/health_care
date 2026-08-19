<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    status: 'in-room' | 'waiting' | 'checked-in' | 'completed' | 'cancelled' | string
    label?: string
  }>(),
  {
    label: undefined,
  }
)

const badgeClass = computed(() => {
  switch (props.status.toLowerCase()) {
    case 'in-room':
    case 'in room':
      return 'badge-in-room'
    case 'waiting':
      return 'badge-waiting'
    case 'checked-in':
    case 'checked in':
      return 'badge-checked-in'
    case 'completed':
      return 'badge-completed'
    case 'cancelled':
      return 'badge-cancelled'
    default:
      return 'badge-default'
  }
})

const displayLabel = computed(() => {
  if (props.label) return props.label
  switch (props.status.toLowerCase()) {
    case 'in-room': return 'In Room'
    case 'waiting': return 'Waiting'
    case 'checked-in': return 'Checked In'
    case 'completed': return 'Completed'
    case 'cancelled': return 'Cancelled'
    default: return props.status
  }
})
</script>

<template>
  <span :class="['badge-base', badgeClass]">
    <span class="badge-dot" aria-hidden="true" />
    <span>{{ displayLabel }}</span>
  </span>
</template>

<style scoped>
.badge-base {
  display: inline-flex;
  align-items: center;
  gap: 0.375rem;
  font-size: 0.75rem;
  font-weight: var(--font-weight-semibold);
  padding: 0.25rem 0.625rem;
  border-radius: var(--radius-full);
  line-height: 1;
}

.badge-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background-color: currentColor;
}

.badge-in-room {
  background-color: rgba(16, 185, 129, 0.15);
  color: #059669;
}
.badge-waiting {
  background-color: rgba(245, 158, 11, 0.15);
  color: #d97706;
}
.badge-checked-in {
  background-color: rgba(2, 132, 199, 0.15);
  color: #0284c7;
}
.badge-completed {
  background-color: rgba(15, 76, 92, 0.15);
  color: var(--color-teal-deep);
}
.badge-cancelled {
  background-color: rgba(239, 68, 68, 0.15);
  color: #dc2626;
}
.badge-default {
  background-color: var(--surface-overlay);
  color: var(--text-secondary);
}
</style>
