import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { part } from './pack.mjs'

const [stage, into] = process.argv.slice(2)
const left = readFileSync(new URL('./biber-left-out.txt', import.meta.url), 'utf8')
  .split('\n')
  .filter((line) => line !== '')
  .map((line) => new RegExp(line))

const paths = readdirSync(stage, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile())
  .map((entry) => `${entry.parentPath.slice(stage.length)}/${entry.name}`)
  .filter((path) => !left.some((one) => one.test(path)))
  .sort()
const bytes = await part(new Map(paths.map((path) => [path.slice(1), readFileSync(stage + path)])))
writeFileSync(into, bytes)
console.log(`${paths.length} files for Biber, ${(bytes.length / 1e6).toFixed(1)} MB`)
