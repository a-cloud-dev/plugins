import '@a-cloud/ui/surface.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import './labels.css'
import { FORMATS, partsOf, pathOf, SHEET, spotOf, type Format } from './parts/label.ts'

export type Labels = { format: string; sheets: string[][]; skipped: number }

const NAMES = 'http://www.w3.org/2000/svg'

function drawn(tag: string, set: Record<string, string | number>, text = ''): SVGElement {
  const element = document.createElementNS(NAMES, tag)
  for (const [name, value] of Object.entries(set)) element.setAttribute(name, String(value))
  if (text !== '') element.textContent = text
  return element
}

function labelOf(format: Format, words: string, at: number): SVGElement {
  const { x, y } = spotOf(format, at)
  const { side, margin, left, letter } = partsOf(format, words)
  const { size, path } = pathOf(words)
  const label = drawn('g', { transform: `translate(${x} ${y})` })
  label.append(
    drawn('rect', { class: 'edge', width: format.wide, height: format.high }),
    drawn('path', { d: path, transform: `translate(${margin} ${margin}) scale(${side / size})` }),
    drawn('text', { x: left, y: format.high / 2, 'font-size': letter }, words),
  )
  return label
}

function sheetOf(format: Format, words: string[], skipped: number): SVGElement {
  const sheet = drawn('svg', { viewBox: `0 0 ${SHEET.wide} ${SHEET.high}` })
  for (let at = 0; at < skipped; at += 1) {
    const { x, y } = spotOf(format, at)
    sheet.append(drawn('rect', { class: 'used', x, y, width: format.wide, height: format.high }))
  }
  sheet.append(...words.map((one, at) => labelOf(format, one, at + skipped)))
  return sheet
}

export default function labels(surface: SurfaceArea<Labels>): void {
  const show = ({ format, sheets, skipped }: Labels) => {
    const known = FORMATS[format]
    if (known) document.body.replaceChildren(...sheets.map((words, at) => sheetOf(known, words, at === 0 ? skipped : 0)))
  }
  show(surface.data)
  surface.onData(show)
  surface.onMessage(({ type }) => {
    if (type === 'print') surface.print()
  })
}
