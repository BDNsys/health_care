import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { resolve } from 'path'

// https://vite.dev/config/
export default defineConfig(({ mode }) => ({
  plugins: [vue()],

  resolve: {
    alias: {
      '@': resolve(import.meta.dirname, 'src'),
    },
  },

  build: {
    // Web build output → root /public so Rust static file server can serve it
    outDir: resolve(import.meta.dirname, '../public'),
    emptyOutDir: true,
    sourcemap: mode === 'development',
  },

  server: {
    port: 8080,
    // Dev proxy: forward API calls to Django Ninja backend (port 8000) or Rust web gateway
    proxy: {
      '/api': {
        target: process.env.VITE_PROXY_TARGET || 'http://127.0.0.1:8000',
        changeOrigin: true,
      },
    },
  },
}))
