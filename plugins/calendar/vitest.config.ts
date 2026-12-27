import { realpathSync } from 'node:fs'
import { createRequire } from 'node:module'
import { dirname } from 'node:path'
import { fileURLToPath } from 'node:url'
import { defineConfig } from 'vitest/config'

const here = (path: string) => fileURLToPath(new URL(path, import.meta.url))
const reactOfTheKit = dirname(createRequire(realpathSync(here('./node_modules/@a-cloud/ui/package.json'))).resolve('react'))

export default defineConfig({
  resolve: { alias: { '@': here('./page/logic'), react: reactOfTheKit } },
  test: { include: ['page/**/*.test.ts'], env: { TZ: 'UTC' } },
})
