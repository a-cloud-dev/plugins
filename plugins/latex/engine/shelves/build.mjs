import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { zstdDecompressSync } from 'node:zlib'
import { Shelves } from '../worker/shelves.ts'
import { chosen, filter, roots } from './choose.mjs'
import { fontList } from './fonts.mjs'
import { format } from './formats.mjs'
import { definitions, languages } from './hyphens.mjs'
import { laid } from './lay.mjs'
import { joined, mapsOf } from './maps.mjs'
import { packed, stoodIn, part, shelved } from './pack.mjs'
import { packagesOf, wanted } from './tlpdb.mjs'

const [tree, database, programs, letters, into] = process.argv.slice(2)
const FORMATS = ['pdflatex', 'xelatex']
const text = (value) => new TextEncoder().encode(value)
const megabytes = (size) => `${(size / 1e6).toFixed(1)} MB`

const all = packagesOf(database)
const kept = chosen({ all, names: wanted(all, roots(), new Set()), tree })
const { files: found } = laid({ all, names: kept.names, tree, isLeftOut: filter(kept) })
const KEPT = /^(pzdr|psyro?)\.tfm$/
const present = new Set(found.map(({ name }) => name))
const fonts = joined(mapsOf(all, kept.names, found), (name) => present.has(name))
const isUsable = ({ kind, name }) => {
  if (kind !== 'tfm' || KEPT.test(name) || present.has(name.replace(/tfm$/, 'vf'))) return true
  return fonts.names.has(name.replace(/\.tfm$/, ''))
}
const PATTERNS = /tex\/generic\/(hyph-utf8|hyphen|hyphenex|dehyph|dehyph-exptl|ruhyphen|ukrhyph|omegahyph)\//
const usable = found.filter(isUsable)
const patterns = usable.filter(({ path }) => PATTERNS.test(path))
const files = usable.filter(({ path }) => !PATTERNS.test(path))
files.sort((one, other) => (one.from === other.from ? one.path.localeCompare(other.path) : one.from < other.from ? -1 : 1))

const names = new Set(usable.map(({ name }) => name))
const has = (name) => names.has(name)
const shelves = await packed({ shelves: shelved(files), into: `${into}/shelves` })
const pairs = readFileSync(new URL('./stand-ins.txt', import.meta.url), 'utf8').trim().split('\n').map((line) => line.split(' '))
stoodIn(shelves.index, pairs)
const index = JSON.stringify(shelves.index)
const load = (at) => zstdDecompressSync(readFileSync(`${into}/shelves/${at}.bin`))

const base = new Map([
  ['tex/language.dat', text(languages(all, kept.names, has))],
  ['tex/language.def', text(definitions(all, kept.names, has))],
  ['cnf/cp227.tcx', readFileSync(`${tree}/web2c/cp227.tcx`)],
  ['map/pdftex.map', text(fonts.text)],
  ['map/kanjix.map', text('')],
])
const parts = { base, pdflatex: new Map(), xelatex: new Map() }
parts.xelatex.set('cnf/fonts.list', text(fontList(files)))
parts.xelatex.set('cnf/icudt68l.dat', readFileSync(letters))

const unicode = `${tree}/tex/generic/unicode-data`
const once = new Map([
  ...readdirSync(unicode).map((name) => [`tex/${name}`, readFileSync(`${unicode}/${name}`)]),
  ...patterns.map(({ name, path }) => [`tex/${name}`, readFileSync(`${tree}/${path}`)]),
])
await Promise.all(
  FORMATS.map(async (name) => {
    const extra = new Map([...base, ...parts[name], ...once])
    parts[name].set(`fmt/${name}.fmt`, await format({ name, programs, shelves: new Shelves(shelves.index, load), extra }))
  }),
)

mkdirSync(into, { recursive: true })
let size = shelves.total
for (const [name, held] of Object.entries(parts)) {
  const bytes = await part(held)
  writeFileSync(`${into}/${name}.bin`, bytes)
  size += bytes.length
}
writeFileSync(`${into}/index.json`, index)
writeFileSync(`${into}/packages.json`, JSON.stringify({ kept: kept.names, fontless: kept.fontless, tooLarge: kept.tooLarge }))
console.log(`${kept.names.length} packages, ${files.length} files, ${shelves.index.length} shelves, ${megabytes(size)}`)
