import { readFileSync } from 'node:fs'

const LINE = /^\s*(?<tfm>\S+)\s/
const NOTE = /^\s*[%*;#]/
const FILE = /<+\[?\s*([^\s"<]+\.(?:pfb|pfa|ttf|otf|enc))/g

const ROMAN = [5, 6, 7, 8, 9, 10, 12, 17]
const STYLES = {
  rm: ['lmr', ROMAN],
  bx: ['lmbx', [5, 6, 7, 8, 9, 10, 12]],
  ti: ['lmri', [7, 8, 9, 10, 12]],
  bi: ['lmbxi', [10]],
  rb: ['lmb', [10]],
  sl: ['lmr', ROMAN, ' .167 SlantFont'],
  bl: ['lmbx', [5, 6, 7, 8, 9, 10, 12], ' .167 SlantFont'],
  cc: ['lmcsc', [10]],
  tt: ['lmtt', [8, 9, 10, 12]],
  it: ['lmtti', [10]],
  st: ['lmtt', [8, 9, 10, 12], ' .167 SlantFont'],
  tc: ['lmtcsc', [10]],
  ss: ['lmss', [8, 9, 10, 12, 17]],
  si: ['lmss', [8, 9, 10, 12, 17], ' .167 SlantFont'],
  sx: ['lmssbx', [10]],
  so: ['lmssbx', [10], ' .167 SlantFont'],
}
const SIZES = ['0500', '0600', '0700', '0800', '0900', '1000', '1095', '1200', '1440', '1728', '2074', '2488', '2986', '3583']
const CODES = [
  ['ec', 'lm-ec.enc', 'enclmec'],
  ['tc', 'lm-ts1.enc', 'enclmts1'],
]

const nearest = (sizes, size) => sizes.reduce((best, one) => (Math.abs(one - size) < Math.abs(best - size) ? one : best))

function latinModern() {
  const lines = []
  for (const [start, file, name] of CODES) {
    for (const [style, [font, sizes, slant = '']] of Object.entries(STYLES)) {
      for (const size of SIZES) {
        const at = nearest(sizes, Number(size) / 100)
        lines.push(`${start}${style}${size} ${font.toUpperCase()}${at} "${slant} ${name} ReEncodeFont " <${file} <${font}${at}.pfb`)
      }
    }
  }
  return lines
}

function stoodIn(line, has) {
  return line
    .replace(/<(sf[a-z]{2})\d{4}\.pfb/, (whole, name) => (has(whole.slice(1)) ? whole : `<${name}1000.pfb`))
    .replace(/"(.*)" (.*)<lm(ro|bxo|sso|tto|ssbo|bo|csco)(\d+)\.pfb/, (whole, how, code, font, size) => {
      if (has(`lm${font}${size}.pfb`)) return whole
      const upright = { ro: 'r', bxo: 'bx', sso: 'ss', tto: 'tt', ssbo: 'ssbx', bo: 'b', csco: 'csc' }[font]
      return `" .167 SlantFont ${how} " ${code}<lm${upright}${size}.pfb`
    })
}

export function mapsOf(all, names, files) {
  const by = new Map(files.filter(({ kind }) => kind === 'map').map((file) => [file.name, file.file]))
  const added = names.flatMap((name) => all.get(name).execute).filter((line) => /^add(?:Mixed)?Map /.test(line))
  return added.map((line) => line.split(' ')[1]).filter((name) => by.has(name)).map((name) => by.get(name))
}

export function joined(paths, has) {
  const lines = new Map()
  const left = []
  const texts = [latinModern(), ...paths.map((path) => readFileSync(path, 'latin1').split('\n'))]
  for (const given of texts.flat()) {
    const line = stoodIn(given, has)
    const tfm = NOTE.test(line) ? undefined : LINE.exec(`${line} `)?.groups?.tfm
    if (!tfm || lines.has(tfm)) continue
    const wanted = [...line.matchAll(FILE)].map(([, name]) => name)
    if (wanted.every(has)) lines.set(tfm, line.trimEnd())
    else left.push(tfm)
  }
  return { text: `${[...lines.values()].join('\n')}\n`, left }
}
