<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import BaseButton from '../components/ds/BaseButton.vue'
import ClinicalCard from '../components/ds/ClinicalCard.vue'
import StatusBadge from '../components/ds/StatusBadge.vue'
import QuickActionButton from '../components/ds/QuickActionButton.vue'

import ThemeToggle from '../components/ds/ThemeToggle.vue'

const router = useRouter()
const activeRole = ref<'receptionist' | 'doctor' | 'patient'>('receptionist')
const noteDraft = ref('Patient reports mild sensitivity on lower right molar (#30). Recommended x-ray.')
const isSavingNote = ref(false)

function handleSaveNote() {
  isSavingNote.value = true
  setTimeout(() => { isSavingNote.value = false }, 600)
}

function logout() {
  localStorage.removeItem('session_token')
  router.push('/login')
}
</script>

<template>
  <div class="clinical-app-root">
    <!-- Top Navigation Header -->
    <header class="clinical-header">
      <div class="header-left">
        <div class="brand-badge">
          <svg width="24" height="24" viewBox="0 0 40 40" fill="none">
            <rect width="40" height="40" rx="10" fill="#0f4c5c" />
            <path d="M20 8C14.477 8 10 12.477 10 18c0 3.73 2.01 6.99 5 8.74V30a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-3.26C27.99 24.99 30 21.73 30 18c0-5.523-4.477-10-10-10Z" fill="white" />
          </svg>
          <span class="brand-title">DentalCare Pro</span>
        </div>

        <!-- Role Switcher Tabs -->
        <nav class="role-tabs" aria-label="Role views">
          <button
            :class="['tab-item', { active: activeRole === 'receptionist' }]"
            @click="activeRole = 'receptionist'"
          >
            Receptionist
          </button>
          <button
            :class="['tab-item', { active: activeRole === 'doctor' }]"
            @click="activeRole = 'doctor'"
          >
            Doctor / Nurse
          </button>
          <button
            :class="['tab-item', { active: activeRole === 'patient' }]"
            @click="activeRole = 'patient'"
          >
            Patient Portal
          </button>
        </nav>
      </div>

      <div class="header-right">
        <ThemeToggle />
        <BaseButton variant="ghost" size="sm" @click="logout">
          Sign out
        </BaseButton>
      </div>
    </header>

    <!-- Main Content Container -->
    <main class="clinical-container">
      <!-- ================= 1. RECEPTIONIST DASHBOARD ================= -->
      <section v-if="activeRole === 'receptionist'" class="role-section">
        <div class="metrics-grid">
          <ClinicalCard title="Total Scheduled" subtitle="Today's appointments">
            <div class="metric-value">28</div>
          </ClinicalCard>
          <ClinicalCard title="Checked In" subtitle="Awaiting treatment">
            <div class="metric-value text-teal">8</div>
          </ClinicalCard>
          <ClinicalCard title="In Room" subtitle="Active procedures">
            <div class="metric-value text-emerald">5</div>
          </ClinicalCard>
          <ClinicalCard title="Pending Payment" subtitle="Completed visits">
            <div class="metric-value text-amber">3</div>
          </ClinicalCard>
        </div>

        <h3 class="section-title">Quick Actions</h3>
        <div class="quick-actions-grid">
          <QuickActionButton title="New Patient" subtitle="Register & create profile">
            <template #icon>
              <svg width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><path d="M16 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="8.5" cy="7" r="4"/><line x1="20" y1="8" x2="20" y2="14"/><line x1="17" y1="11" x2="23" y2="11"/></svg>
            </template>
          </QuickActionButton>
          <QuickActionButton title="Check-in Patient" subtitle="Mark arrival & assign room">
            <template #icon>
              <svg width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><polyline points="9 11 12 14 22 4"/><path d="M21 12v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11"/></svg>
            </template>
          </QuickActionButton>
          <QuickActionButton title="Process Payment" subtitle="Collect copay & issue receipt">
            <template #icon>
              <svg width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" viewBox="0 0 24 24"><rect x="1" y="4" width="22" height="16" rx="2" ry="2"/><line x1="1" y1="10" x2="23" y2="10"/></svg>
            </template>
          </QuickActionButton>
        </div>

        <h3 class="section-title">Daily Timeline & Operatory Status</h3>
        <ClinicalCard>
          <div class="timeline-list">
            <div class="timeline-row">
              <span class="time-col">09:00 AM</span>
              <div class="patient-col">
                <strong>Michael Torres</strong>
                <span class="sub-info">Root Canal Therapy</span>
              </div>
              <span class="room-col">Operatory 1</span>
              <StatusBadge status="in-room" />
            </div>
            <div class="timeline-row">
              <span class="time-col">09:30 AM</span>
              <div class="patient-col">
                <strong>Sarah Jenkins</strong>
                <span class="sub-info">Routine Cleaning & X-Ray</span>
              </div>
              <span class="room-col">Operatory 3</span>
              <StatusBadge status="waiting" />
            </div>
            <div class="timeline-row">
              <span class="time-col">10:15 AM</span>
              <div class="patient-col">
                <strong>David Miller</strong>
                <span class="sub-info">Crown Fitting</span>
              </div>
              <span class="room-col">Waiting Area</span>
              <StatusBadge status="checked-in" />
            </div>
          </div>
        </ClinicalCard>
      </section>

      <!-- ================= 2. DOCTORS & NURSES VIEW ================= -->
      <section v-else-if="activeRole === 'doctor'" class="role-section">
        <div class="doctor-layout">
          <!-- Patient Clinical Context -->
          <ClinicalCard title="Current Active Patient: Michael Torres" subtitle="DOB: 04/12/1988 · Chart #4920">
            <template #headerAction>
              <StatusBadge status="in-room" />
            </template>

            <div class="context-grid">
              <div class="context-item">
                <span class="label">Primary Concern</span>
                <span class="value text-red">Acute Pain #30 Molar</span>
              </div>
              <div class="context-item">
                <span class="label">Allergies</span>
                <span class="value">Penicillin</span>
              </div>
              <div class="context-item">
                <span class="label">Last Visit</span>
                <span class="value">01/15/2026 (Cleaning)</span>
              </div>
            </div>

            <!-- Notes Interface -->
            <div class="notes-block">
              <div class="notes-header">
                <label for="clinical-note-input" class="notes-label">Clinical Notes (Auto-saving)</label>
                <span v-if="isSavingNote" class="saving-indicator">Saving draft...</span>
              </div>
              <textarea
                id="clinical-note-input"
                v-model="noteDraft"
                class="input-clinical notes-textarea"
                rows="5"
                @input="handleSaveNote"
              />
              <div class="notes-footer">
                <BaseButton variant="primary" size="sm" @click="handleSaveNote">
                  Save & Sign Chart
                </BaseButton>
              </div>
            </div>
          </ClinicalCard>

          <!-- Queue Sidebar -->
          <ClinicalCard title="Operatory Queue" subtitle="Today's lineup">
            <ul class="queue-list">
              <li class="queue-item active">
                <div>
                  <strong>Michael Torres</strong>
                  <p>Operatory 1 · Root Canal</p>
                </div>
                <StatusBadge status="in-room" />
              </li>
              <li class="queue-item">
                <div>
                  <strong>Sarah Jenkins</strong>
                  <p>Operatory 3 · Hygiene</p>
                </div>
                <StatusBadge status="waiting" />
              </li>
            </ul>
          </ClinicalCard>
        </div>
      </section>

      <!-- ================= 3. PATIENT PORTAL ================= -->
      <section v-else class="role-section">
        <ClinicalCard title="Welcome back, Michael!" subtitle="DentalCare Pro Client Portal">
          <p class="greeting-text">Your oral health status is up to date. Next recommended routine exam in 4 months.</p>
        </ClinicalCard>

        <h3 class="section-title">Upcoming Visits</h3>
        <ClinicalCard title="Root Canal Therapy" subtitle="Tomorrow at 09:00 AM · Dr. Aris Thorne">
          <template #headerAction>
            <StatusBadge status="checked-in" label="Confirmed" />
          </template>
          <p class="visit-detail">Location: Downtown Dental Suite 204</p>
          <template #footer>
            <div class="card-footer-buttons">
              <BaseButton variant="secondary" size="sm">Request Reschedule</BaseButton>
              <BaseButton variant="primary" size="sm">Book New Appointment</BaseButton>
            </div>
          </template>
        </ClinicalCard>
      </section>
    </main>
  </div>
</template>

<style scoped>
.clinical-app-root {
  min-height: 100vh;
  background-color: var(--surface-bg);
  color: var(--text-primary);
  font-family: var(--font-family-sans);
}

.clinical-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.875rem 2rem;
  background-color: var(--surface-card);
  border-bottom: 1px solid var(--border-subtle);
  box-shadow: var(--shadow-sm);
}

.header-left {
  display: flex;
  align-items: center;
  gap: 2rem;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 0.875rem;
}

.brand-badge {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.brand-title {
  font-weight: var(--font-weight-bold);
  font-size: 1.125rem;
  color: var(--color-teal-deep);
}

.role-tabs {
  display: flex;
  background: var(--surface-bg);
  padding: 0.25rem;
  border-radius: var(--radius-md);
  border: 1px solid var(--border-subtle);
}

.tab-item {
  padding: 0.375rem 0.875rem;
  font-size: 0.8125rem;
  font-weight: var(--font-weight-semibold);
  color: var(--text-secondary);
  border: none;
  background: transparent;
  border-radius: var(--radius-sm);
  cursor: pointer;
  transition: all var(--transition-fast);
}

.tab-item.active {
  background: var(--surface-card);
  color: var(--color-teal-deep);
  box-shadow: var(--shadow-sm);
}

.clinical-container {
  max-width: 1200px;
  margin: 0 auto;
  padding: 2rem;
}

.section-title {
  font-size: 1.125rem;
  font-weight: var(--font-weight-semibold);
  margin: 1.75rem 0 1rem;
  color: var(--text-primary);
}

.metrics-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 1.25rem;
}

.metric-value {
  font-size: 2.25rem;
  font-weight: var(--font-weight-bold);
  color: var(--text-primary);
}
.text-teal { color: var(--color-teal-deep); }
.text-emerald { color: #059669; }
.text-amber { color: #d97706; }
.text-red { color: var(--color-error); font-weight: var(--font-weight-semibold); }

.quick-actions-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
  gap: 1rem;
}

.timeline-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.timeline-row {
  display: grid;
  grid-template-columns: 100px 1fr 140px 120px;
  align-items: center;
  padding: 0.75rem 1rem;
  border-radius: var(--radius-sm);
  background: var(--surface-bg);
  border: 1px solid var(--border-subtle);
}

.patient-col {
  display: flex;
  flex-direction: column;
}
.sub-info { font-size: 0.75rem; color: var(--text-muted); }
.time-col, .room-col { font-size: 0.8125rem; color: var(--text-secondary); }

.doctor-layout {
  display: grid;
  grid-template-columns: 2fr 1fr;
  gap: 1.5rem;
}

.context-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
  padding: 1rem;
  background: var(--surface-bg);
  border-radius: var(--radius-md);
  margin-bottom: 1.25rem;
}

.context-item { display: flex; flex-direction: column; }
.context-item .label { font-size: 0.75rem; color: var(--text-muted); }
.context-item .value { font-size: 0.875rem; font-weight: var(--font-weight-medium); }

.notes-block { margin-top: 1rem; }
.notes-header { display: flex; justify-content: space-between; margin-bottom: 0.5rem; }
.notes-label { font-size: 0.875rem; font-weight: var(--font-weight-semibold); }
.saving-indicator { font-size: 0.75rem; color: var(--color-teal-accent); }
.notes-textarea { resize: vertical; min-height: 100px; }
.notes-footer { margin-top: 0.75rem; display: flex; justify-content: flex-end; }

.queue-list { list-style: none; padding: 0; margin: 0; display: flex; flex-direction: column; gap: 0.75rem; }
.queue-item { display: flex; justify-content: space-between; align-items: center; padding: 0.75rem; border-radius: var(--radius-sm); border: 1px solid var(--border-subtle); }
.queue-item.active { border-color: var(--color-teal-deep); background: var(--color-soft-blue-50); }
.queue-item p { margin: 0.25rem 0 0; font-size: 0.75rem; color: var(--text-muted); }

.greeting-text { font-size: 0.9375rem; color: var(--text-secondary); }
.visit-detail { font-size: 0.875rem; color: var(--text-muted); }
.card-footer-buttons { display: flex; gap: 0.75rem; justify-content: flex-end; }
</style>
