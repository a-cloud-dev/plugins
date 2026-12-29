import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { zstdDecompressSync } from 'node:zlib'
import { Shelves } from '../worker/shelves.ts'
import { chosen, filter, roots } from './choose.mjs'
import { fontList } from './fonts.mjs'
import { format } from './formats.mjs'
import { definitions, languages } from './hyphens.mjs'
import { laid } from './lay.mjs'
import { joined, mapsOf } from './maps.mjs'
import { packed, shelved, squeezed } from './pack.mjs'
import { packagesOf, wanted } from './tlpdb.mjs'

const [tree, database, programs, letters, into] = process.argv.slice(2)
const FORMATS = ['pdflatex', 'xelatex']
const text = (value) => new TextEncoder().encode(value)
const megabytes = (size) => `${(size / 1e6).toFixed(1)} MB`

const all = packagesOf(database)
const kept = chosen({ all, names: wanted(all, roots(), new Set()), tree })
const { files } = laid({ all, names: kept.names, tree, isLeftOut: filter(kept) })
files.sort((one, other) => (one.from === other.from ? one.path.localeCompare(other.path) : one.from < other.from ? -1 : 1))

const names = new Set(files.map(({ name }) => name))
const has = (name) => names.has(name)
const shelves = await packed({ shelves: shelved(files), into: `${into}/shelves` })
const index = JSON.stringify(shelves.index)
const load = (at) => zstdDecompressSync(readFileSync(`${into}/shelves/${at}.bin`))

const base = new Map([
  ['tex/language.dat', text(languages(all, kept.names, has))],
  ['tex/language.def', text(definitions(all, kept.names, has))],
  ['cnf/cp227.tcx', readFileSync(`${tree}/web2c/cp227.tcx`)],
  ['map/pdftex.map', text(joined(mapsOf(all, kept.names, files), has).text)],
  ['map/kanjix.map', text('')],
])
const parts = { base, pdflatex: new Map(), xelatex: new Map() }
parts.xelatex.set('cnf/fonts.list', text(fontList(files)))
parts.xelatex.set('cnf/icudt68l.dat', readFileSync(letters))

const unicode = `${tree}/tex/generic/unicode-data`
const once = new Map(readdirSync(unicode).map((name) => [`tex/${name}`, readFileSync(`${unicode}/${name}`)]))
await Promise.all(
  FORMATS.map(async (name) => {
    const extra = new Map([...base, ...parts[name], ...once])
    parts[name].set(`fmt/${name}.fmt`, await format({ name, programs, shelves: new Shelves(shelves.index, load), extra }))
  }),
)

mkdirSync(into, { recursive: true })
let size = shelves.total
for (const [name, held] of Object.entries(parts)) {
  let at = 0
  const places = [...held].map(([path, bytes]) => [path, at, (at += bytes.length)])
  const head = text(JSON.stringify(places))
  const length = new Uint8Array(new Uint32Array([head.length]).buffer)
  const bytes = await squeezed(Buffer.concat([length, head, ...held.values()]))
  writeFileSync(`${into}/${name}.bin`, bytes)
  size += bytes.length
}
writeFileSync(`${into}/index.json`, index)
writeFileSync(`${into}/packages.json`, JSON.stringify({ kept: kept.names, fontless: kept.fontless, tooLarge: kept.tooLarge }))
console.log(`${kept.names.length} packages, ${files.length} files, ${shelves.index.length} shelves, ${megabytes(size)}`)
