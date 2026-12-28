import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

/** The server that answers while developing. Another one can be named for a test. */
const target = process.env.LMS_DEV_SERVER ?? 'http://127.0.0.1:4810'
/** The server refuses changes that seem to come from another site, so it has to see this one's host. */
const server = { target, changeOrigin: false }

export default defineConfig({
  plugins: [react()],
  server: {
    port: Number(process.env.LMS_DEV_PORT ?? 5173),
    proxy: { '/api': server, '/health': server },
  },
  build: { outDir: 'dist', assetsDir: 'assets', sourcemap: false },
})
