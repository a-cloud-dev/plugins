import { readFileSync, writeFileSync } from 'node:fs'
import { packagesOf } from './tlpdb.mjs'

const [catalogue, chosen, into] = process.argv.slice(2)
const all = packagesOf(catalogue)
const { kept } = JSON.parse(readFileSync(chosen, 'utf8'))
const lines = kept.map((one) => one.name ?? one).filter((name) => all.get(name).files.length > 0).map((name) => {
  const licence = all.get(name).licence || 'stated in its files'
  return `${name}: ${licence}. https://ctan.org/pkg/${name}`
})
const head = `Packages and fonts of TeX Live 2026 that come with this app.
No file of theirs is changed inside, but it is a selection: documentation, sources, large packages and
some fonts are left out, files are packed together, and for some fonts that are left out a similar one
answers under their name. What is left out and which font answers: plugins/latex/engine/shelves.
Each file keeps the notices of its authors. The licence is named as in the catalogue of CTAN;
"other-free", "collection" and "stated in its files" mean that the files state their own free terms.
All of these were read on 2026-12-30: plugins/latex/licences/read.md says what they state.
The sources lie beside the release of this app as latex-engine-sources.tar.xz, and at https://ctan.org and
https://ftp.math.utah.edu/pub/tex/historic/systems/texlive/2026/

`
writeFileSync(into, `${head}${lines.join('\n')}\n`)
console.log(`${lines.length} packages with files`)
