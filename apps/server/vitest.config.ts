import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    include: ['test/**/*.test.ts'],
    environment: 'node',
    // Tests that start ffmpeg or hash passwords take far longer on a busy computer.
    testTimeout: 20_000,
    hookTimeout: 30_000,
  },
})
