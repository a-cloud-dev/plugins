import { readFileSync, statSync } from 'node:fs'

const PLACES = [
  ['tex/latex/', 'tex'],
  ['tex/xelatex/', 'tex'],
  ['tex/xetex/', 'tex'],
  ['tex/generic/', 'tex'],
  ['tex/plain/', 'tex'],
  ['fonts/tfm/', 'tfm'],
  ['fonts/vf/', 'vf'],
  ['fonts/type1/', 'type1'],
  ['fonts/enc/', 'enc'],
  ['fonts/map/', 'map'],
  ['fonts/opentype/', 'opentype'],
  ['fonts/truetype/', 'truetype'],
  ['fonts/cmap/', 'cmap'],
  ['fonts/misc/', 'misc'],
  ['fonts/sfd/', 'sfd'],
  ['bibtex/bst/', 'bst'],
  ['bibtex/bib/', 'bib'],
  ['bibtex/csf/', 'csf'],
  ['makeindex/', 'ist'],
  ['dvipdfmx/', 'dvipdfmx'],
]
const NOT = /\.(lua|afm|pro|ps|md|txt|html|sh|py|pl|dtx|ins|mf|mp|log|aux|zip|gz)$/i
const PACKED = /\.(pdf|png|jpe?g|pfb|otf|ttf|ttc|icc|icm)$/i
const FONT = new Set(['tfm', 'vf', 'type1', 'enc', 'map', 'opentype', 'truetype'])

export function placeOf(path) {
  const at = PLACES.findIndex(([start]) => path.startsWith(start))
  return at < 0 || (NOT.test(path) && !/\.(code|def)\.tex$/.test(path)) ? null : { rank: at, kind: PLACES[at][1] }
}

export function laid({ all, names, tree, isLeftOut }) {
  const best = new Map()
  const twice = []
  for (const from of names) {
    for (const path of all.get(from).files) {
      const place = placeOf(path)
      if (!place || isLeftOut(from, path)) continue
      const name = path.slice(path.lastIndexOf('/') + 1)
      const key = `${place.kind}/${name}`
      const other = best.get(key)
      if (other) twice.push([other.path, path])
      if (other && other.rank <= place.rank) continue
      const file = `${tree}/${path}`
      best.set(key, { ...place, name, path, from, file, size: statSync(file).size })
    }
  }
  return { files: [...best.values()], twice }
}

export const isText = (path) => !PACKED.test(path)
export const isFont = (kind) => FONT.has(kind)
export const readOf = ({ file }) => readFileSync(file)
