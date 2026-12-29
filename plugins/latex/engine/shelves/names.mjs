import { readFileSync, writeFileSync } from 'node:fs'
import { packagesOf } from './tlpdb.mjs'

const [catalogue, chosen, into] = process.argv.slice(2)
const all = packagesOf(catalogue)
const { kept } = JSON.parse(readFileSync(chosen, 'utf8'))
const lines = kept.map((one) => one.name ?? one).filter((name) => all.get(name).files.length > 0).map((name) => {
  const licence = all.get(name).licence || 'stated in its files'
  return `${name}: ${licence}. https://ctan.org/pkg/${name}`
})
const head = `Packages and fonts of TeX Live 2026 that come with this app, unchanged.
Each file keeps the notices of its authors. The licence is named as in the catalogue of CTAN;
"other-free" and "collection" mean that the files of the package state their own free terms.
The sources of all of them: https://ctan.org and https://ftp.math.utah.edu/pub/tex/historic/systems/texlive/2026/

`
writeFileSync(into, `${head}${lines.join('\n')}\n`)
console.log(`${lines.length} packages with files`)
