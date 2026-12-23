import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'

export default defineConfig({
  resolve: { alias: { '@': fileURLToPath(new URL('./surface', import.meta.url)) } },
  test: { include: ['surface/**/*.test.ts', 'page/**/*.test.ts'] },
})
