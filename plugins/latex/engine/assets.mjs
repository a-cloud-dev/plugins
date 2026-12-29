import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { squeezed } from './shelves/pack.mjs'

const [programs, bundle, into] = process.argv.slice(2)
rmSync(into, { recursive: true, force: true })
mkdirSync(into, { recursive: true })

let size = 0
const files = {}
const put = (name, bytes) => {
  size += bytes.length
  files[name.replace('.bin', '')] = [bytes.length, createHash('sha256').update(bytes).digest('hex').slice(0, 16)]
  writeFileSync(`${into}/${name}`, bytes)
}
for (const name of readdirSync(programs).filter((one) => one.endsWith('.wasm'))) {
  put(name.replace('.wasm', '.bin'), await squeezed(readFileSync(`${programs}/${name}`)))
}
for (const name of ['base', 'pdflatex', 'xelatex', 'perl']) put(`${name}.bin`, readFileSync(`${bundle}/${name}.bin`))
for (const name of readdirSync(`${bundle}/shelves`)) put(name, readFileSync(`${bundle}/shelves/${name}`))
const index = JSON.stringify({ shelves: JSON.parse(readFileSync(`${bundle}/index.json`, 'utf8')), files })
put('index.bin', await squeezed(Buffer.from(index)))
console.log(`${(size / 1e6).toFixed(1)} MB in ${into}`)
