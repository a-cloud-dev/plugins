import { readFileSync } from 'node:fs'
import { packagesOf } from './tlpdb.mjs'

const [catalogue, chosen] = process.argv.slice(2)
const all = packagesOf(catalogue)
const { kept } = JSON.parse(readFileSync(chosen, 'utf8'))
const WHOLE = new Set(['ec', 'elvish', 'midnight', 'multibib'])
const isWhole = (name) => WHOLE.has(name) || /gpl/.test(all.get(name).licence)
const files = kept.flatMap((name) => {
  const { files: run, docs, sources } = all.get(name)
  return isWhole(name) ? [...run, ...docs, ...sources] : sources
})
const isTex = (path) => !/^(tlpkg|bin|readme|install)/.test(path)
console.log([...new Set(files)].filter(isTex).sort().map((path) => `texmf-dist/${path}`).join('\n'))
