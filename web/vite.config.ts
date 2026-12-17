import react from '@vitejs/plugin-react'
import { loadEnv } from 'vite'
import { defineConfig } from 'vitest/config'

// The API port lives in the Rust app's `.env` (one level up), so the dev server reads it from
// there instead of repeating it. `API_URL` overrides the whole address; a variable exported in
// the shell wins over the file, like it does for the Rust app.
export default defineConfig(({ mode }) => {
  const env = loadEnv(mode, '..', '')
  const target = env.API_URL || `http://127.0.0.1:${env.API_PORT?.trim() || 3000}`

  return {
    plugins: [react()],
    server: {
      // Same-origin requests: the browser never talks to the API directly, so no CORS.
      proxy: { '/contacts': target },
    },
    test: {
      environment: 'jsdom',
      globals: true,
      setupFiles: ['./src/test-setup.ts'],
    },
  }
})
