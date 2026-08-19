import { ref, onMounted } from 'vue'

export type ThemeMode = 'light' | 'dark' | 'system'

const currentTheme = ref<ThemeMode>('system')
const activeMode = ref<'light' | 'dark'>('light')

export function useTheme() {
  function applyTheme(mode: ThemeMode) {
    currentTheme.value = mode
    localStorage.setItem('clinical_theme', mode)

    const root = document.documentElement

    if (mode === 'system') {
      root.removeAttribute('data-theme')
      const systemDark = window.matchMedia('(prefers-color-scheme: dark)').matches
      activeMode.value = systemDark ? 'dark' : 'light'
    } else {
      root.setAttribute('data-theme', mode)
      activeMode.value = mode
    }
  }

  function toggleTheme() {
    if (activeMode.value === 'light') {
      applyTheme('dark')
    } else {
      applyTheme('light')
    }
  }

  onMounted(() => {
    const saved = (localStorage.getItem('clinical_theme') as ThemeMode) || 'system'
    applyTheme(saved)

    // Listen for OS system theme changes
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => {
      if (currentTheme.value === 'system') {
        activeMode.value = e.matches ? 'dark' : 'light'
      }
    })
  })

  return {
    currentTheme,
    activeMode,
    applyTheme,
    toggleTheme,
  }
}
