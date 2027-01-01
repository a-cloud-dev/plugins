import { createHash } from 'node:crypto'
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { part } from './pack.mjs'

const [stage, into, pin] = process.argv.slice(2)
const left = readFileSync(new URL('./biber-left-out.txt', import.meta.url), 'utf8')
  .split('\n')
  .filter((line) => line !== '')
  .map((line) => new RegExp(line))

const paths = readdirSync(stage, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile())
  .map((entry) => `${entry.parentPath.slice(stage.length)}/${entry.name}`)
  .filter((path) => !left.some((one) => one.test(path)))
  .sort()
const PINS = new URL('../programs/perl-files.txt', import.meta.url)
const MADE_HERE = /\/Config(_heavy|_git)?\.p[lm]$/
const sums = paths
  .filter((path) => !MADE_HERE.test(path))
  .map((path) => `${createHash('sha256').update(readFileSync(stage + path)).digest('hex')} ${path}`)
if (pin === 'pin') writeFileSync(PINS, `${sums.join('\n')}\n`)
const known = new Set(existsSync(PINS) ? readFileSync(PINS, 'utf8').split('\n') : [])
const strange = sums.filter((line) => !known.has(line))
if (strange.length > 0) {
  console.error(`${strange.length} files are not the pinned ones:\n${strange.slice(0, 20).join('\n')}`)
  process.exit(1)
}
const timeless = (path) => {
  const bytes = readFileSync(stage + path)
  if (!MADE_HERE.test(path)) return bytes
  const words = bytes.toString('latin1')
  return Buffer.from(words.replace(/^(## (?:Configuration time|Target system) *: ).*/gm, '$1fixed').replace(/^(cf_time|myuname)='.*'$/gm, "$1='fixed'"), 'latin1')
}
const bytes = await part(new Map(paths.map((path) => [path.slice(1), timeless(path)])))
writeFileSync(into, bytes)
console.log(`${paths.length} files for Biber, ${(bytes.length / 1e6).toFixed(1)} MB`)
