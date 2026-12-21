import { existsSync, readdirSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { join } from 'node:path'

const plugins = readdirSync('plugins', { withFileTypes: true })
  .filter(entry => entry.isDirectory())
  .map(entry => join('plugins', entry.name, 'web', 'tsconfig.json'))
  .filter(existsSync)

for (const config of plugins) {
  const result = spawnSync(process.execPath, ['node_modules/typescript/bin/tsc', '--project', config, '--noEmit'], { stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) process.exitCode = 1
}
