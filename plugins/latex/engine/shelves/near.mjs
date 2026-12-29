import { readFileSync } from 'node:fs'

const RULES = readFileSync(new URL('./near.txt', import.meta.url), 'utf8')
  .trim()
  .split('\n')
  .map((line) => line.split(' '))
  .map(([asked, given, slant]) => [new RegExp(asked), given, slant])
const PLAIN = /<[-\d.,<>\s]+>\s*(?:s?fixed\s*\*\s*|s\s*\*\s*)?(?:\[[^\]]*\]\s*)?(?:\\[a-z@]+\s*)?([A-Za-z][\w+.-]*)\s*(?=["<}])/gi
const MADE = /((?:<[\d.]+>\s*)+)s?gen(b?)\s*\*\s*(?:\[[^\]]*\]\s*)?([A-Za-z]\w*|#\d)/g
const STEM = /\{([a-z]{4})\}/g
const SIZED = /^(.*?[a-z])(\d{1,2}|\d{4})$/i
const HEAD = 11

function namedIn(path) {
  const bytes = readFileSync(path)
  const names = []
  let at = 3 + bytes[2] + HEAD - 3
  while (bytes[at] >= 243 && bytes[at] <= 246) {
    at += bytes[at] - 242 + 13
    const size = bytes[at] + bytes[at + 1]
    names.push(bytes.toString('latin1', at + 2, at + 2 + size))
    at += 2 + size
  }
  return names
}

function madeIn(text) {
  return [...text.matchAll(MADE)].flatMap(([, sizes, isBig, stem]) => {
    const stems = stem.startsWith('#') ? [...text.matchAll(STEM)].map(([, one]) => one) : [stem]
    const wanted = [...sizes.matchAll(/[\d.]+/g)].map(([one]) => (isBig ? String(Math.round(Number(one) * 100)).padStart(4, '0') : one))
    return stems.flatMap((one) => wanted.map((size) => `${one}${size}`))
  })
}

export function askedFor(files) {
  const asked = new Set()
  for (const { kind, name, file } of files) {
    if (kind === 'vf') for (const one of namedIn(file)) asked.add(one)
    if (!name.endsWith('.fd')) continue
    const text = readFileSync(file, 'latin1').replace(/%.*/g, '')
    for (const one of [...text.matchAll(PLAIN)].map(([, found]) => found).concat(madeIn(text))) asked.add(one)
  }
  return asked
}

export function dropped(files, present) {
  const names = files.filter((path) => path.endsWith('.tfm')).map((path) => path.slice(path.lastIndexOf('/') + 1, -4))
  return names.filter((name) => !present.has(name) && RULES.some(([wanted]) => wanted.test(name)))
}

function sizesOf(present) {
  const by = new Map()
  for (const name of present) {
    const [, stem, size] = SIZED.exec(name) ?? []
    if (stem) by.set(stem, [...(by.get(stem) ?? []), size])
  }
  return (name) => {
    const [, stem, size] = SIZED.exec(name) ?? []
    const [best] = (by.get(stem) ?? []).filter((one) => one.length > 2 === size.length > 2).sort((one, other) => Math.abs(one - size) - Math.abs(other - size))
    return best && `${stem}${best}`
  }
}

export function nearest(asked, present) {
  const found = []
  const missing = []
  const sized = sizesOf(present)
  for (const name of [...asked].sort()) {
    if (present.has(name)) continue
    const rule = RULES.find(([wanted]) => wanted.test(name))
    const other = rule ? name.replace(rule[0], rule[1]) : name
    const given = present.has(other) ? other : sized(other)
    if (given) found.push({ name, given, slant: rule?.[2] })
    else missing.push(name)
  }
  return { found, missing }
}

export function lineOf({ name, given, slant }, lines) {
  const line = lines.get(given)
  if (!line) return undefined
  const [, rest] = /^\s*\S+\s+(.*)$/.exec(line)
  if (!slant) return `${name} ${rest}`
  return rest.includes('"') ? `${name} ${rest.replace(/"\s*/, `"${slant} SlantFont `)}` : `${name} ${rest} "${slant} SlantFont"`
}
