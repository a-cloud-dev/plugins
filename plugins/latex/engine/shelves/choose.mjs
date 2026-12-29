import { readFileSync, statSync } from 'node:fs'
import { isFont, isText, placeOf } from './lay.mjs'

const HERE = new URL('./', import.meta.url)
const SQUEEZE = 4.8
const MOST_TEXT = 80_000
const SMALL_FONT = 60_000

const lines = (name) =>
  readFileSync(new URL(name, HERE), 'utf8')
    .split('\n')
    .map((line) => line.split('#')[0].trim())
    .filter((line) => line !== '')

function weighed({ files }, tree) {
  let text = 0
  let font = 0
  for (const path of files) {
    const place = placeOf(path)
    if (!place) continue
    const { size } = statSync(`${tree}/${path}`)
    const weight = isText(path) ? size / SQUEEZE : size
    if (isFont(place.kind)) font += weight
    else text += weight
  }
  return { text, font }
}

export function chosen({ all, names, tree }) {
  const large = new Set(lines('large.txt'))
  const fonts = new Set(lines('fonts.txt'))
  const left = new Set(lines('left-out.txt'))
  const kept = { names: [], withFonts: new Set(), tooLarge: [], fontless: [] }
  for (const name of names) {
    if (left.has(name)) continue
    const weight = weighed(all.get(name), tree)
    if (weight.text > MOST_TEXT && !large.has(name)) {
      kept.tooLarge.push([name, weight.text])
      continue
    }
    const hasFonts = fonts.has(name) || weight.font <= SMALL_FONT
    if (!hasFonts) kept.fontless.push([name, weight.font])
    if (!hasFonts && !large.has(name)) continue
    kept.names.push(name)
    if (hasFonts) kept.withFonts.add(name)
  }
  return kept
}

export function filter({ withFonts }) {
  const left = lines('left-out-files.txt').map((line) => new RegExp(line, 'i'))
  return (from, path) => {
    const place = placeOf(path)
    if (place && isFont(place.kind) && !withFonts.has(from)) return true
    return left.some((one) => one.test(path))
  }
}

export const roots = () => lines('collections.txt').map((name) => `collection-${name}`)
