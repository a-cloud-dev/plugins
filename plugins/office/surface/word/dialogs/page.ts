import type { Words } from '../../core/words.ts'
import type { Params } from '../../core/session.ts'
import { send, sendAll, type Make } from './send.ts'

const length = (key: string, words: Words, more: { section?: Words; least?: number } = {}) => ({ key, words, type: 'number' as const, unit: 'length' as const, step: 0.25, least: 0, ...more })

const VALIGNS: readonly (readonly [string, Words])[] = [
  ['top', ['Top', 'Oben']],
  ['center', ['Middle', 'Mitte']],
  ['justify', ['Justified', 'Blocksatz']],
  ['bottom', ['Bottom', 'Unten']],
]

const pageSetup: Make = (model) => {
  const held = model.state.section
  return {
    words: ['Page setup', 'Seite einrichten'],
    start: {
      top: held?.marginTop ?? 72,
      bottom: held?.marginBottom ?? 72,
      left: held?.marginLeft ?? 72,
      right: held?.marginRight ?? 72,
      gutter: held?.gutter ?? 0,
      orientation: held?.landscape ? 'landscape' : 'portrait',
      width: held?.pageW ?? 595.3,
      height: held?.pageH ?? 841.9,
      header: held?.header ?? 36,
      footer: held?.footer ?? 36,
      valign: held?.valign ?? 'top',
    },
    fields: [
      length('top', ['Top', 'Oben'], { section: ['Margins', 'Seitenränder'] }),
      length('bottom', ['Bottom', 'Unten']),
      length('left', ['Left', 'Links']),
      length('right', ['Right', 'Rechts']),
      length('gutter', ['Gutter', 'Bundsteg']),
      { key: 'orientation', words: ['Orientation', 'Ausrichtung'], type: 'choice', options: [['portrait', ['Portrait', 'Hochformat']], ['landscape', ['Landscape', 'Querformat']]] },
      length('width', ['Width', 'Breite'], { section: ['Paper', 'Papier'], least: 7.2 }),
      length('height', ['Height', 'Höhe'], { least: 7.2 }),
      length('header', ['Header from the edge', 'Kopfzeile vom Rand'], { section: ['Layout', 'Layout'] }),
      length('footer', ['Footer from the edge', 'Fußzeile vom Rand']),
      { key: 'valign', words: ['Vertical alignment', 'Vertikale Ausrichtung'], type: 'choice', options: VALIGNS },
    ],
    done: (values, changed) => {
      const wanted: [string, Params][] = []
      const some = (...keys: string[]) => keys.some((key) => changed.has(key))
      if (some('orientation')) wanted.push(['layout.orientation', { value: values.orientation }])
      if (some('width', 'height')) wanted.push(['layout.size', { width: values.width, height: values.height }])
      if (some('top', 'bottom', 'left', 'right', 'gutter')) wanted.push(['layout.margins', { top: values.top, bottom: values.bottom, left: values.left, right: values.right, gutter: values.gutter }])
      if (some('header', 'footer')) wanted.push(['hf.position', { header: values.header, footer: values.footer }])
      if (some('valign')) wanted.push(['layout.verticalAlign', { value: values.valign }])
      return sendAll(model, wanted)
    },
  }
}

const columns: Make = (model) => ({
  words: ['Columns', 'Spalten'],
  start: { count: model.state.section?.columns.count ?? 1, space: model.state.section?.columns.space ?? 36, separator: model.state.section?.columns.separator ?? false },
  fields: [
    { key: 'count', words: ['Number of columns', 'Spaltenanzahl'], type: 'number', unit: 'plain', least: 1, most: 12 },
    length('space', ['Space between', 'Abstand']),
    { key: 'separator', words: ['Line between', 'Zwischenlinie'], type: 'check' },
  ],
  done: ({ count, space, separator }) => send(model, 'layout.columns', { count: Math.round(Number(count)), space, separator }),
})

const watermark: Make = (model) => ({
  words: ['Own watermark', 'Eigenes Wasserzeichen'],
  start: { text: '', color: 'C0C0C0', diagonal: true },
  fields: [
    { key: 'text', words: ['Text', 'Text'], type: 'text' },
    { key: 'color', words: ['Colour', 'Farbe'], type: 'colour' },
    { key: 'diagonal', words: ['Diagonal', 'Diagonal'], type: 'check' },
  ],
  done: ({ text, color, diagonal }) => send(model, 'design.watermark', { text, color, diagonal }),
})

const LINES: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['single', ['Single', 'Einfach']],
  ['double', ['Double', 'Doppelt']],
  ['dotted', ['Dotted', 'Gepunktet']],
  ['dashed', ['Dashed', 'Gestrichelt']],
  ['thick', ['Thick', 'Dick']],
  ['wave', ['Wave', 'Gewellt']],
]

const pageBorders: Make = (model) => ({
  words: ['Page borders', 'Seitenränder'],
  start: { style: 'single', color: '000000', width: 0.5 },
  fields: [
    { key: 'style', words: ['Line', 'Linie'], type: 'choice', options: LINES },
    { key: 'color', words: ['Colour', 'Farbe'], type: 'colour' },
    { key: 'width', words: ['Width', 'Breite'], type: 'number', unit: 'pt', step: 0.25, least: 0.25, most: 6 },
  ],
  done: ({ style, color, width }) => send(model, 'design.pageBorders', style === 'none' ? { kind: 'none' } : { kind: 'box', style, color, width }),
})

const FORMATS: readonly (readonly [string, Words])[] = [
  ['decimal', ['1, 2, 3', '1, 2, 3']],
  ['lowerLetter', ['a, b, c', 'a, b, c']],
  ['upperLetter', ['A, B, C', 'A, B, C']],
  ['lowerRoman', ['i, ii, iii', 'i, ii, iii']],
  ['upperRoman', ['I, II, III', 'I, II, III']],
]

const pageNumbers: Make = (model) => ({
  words: ['Format page numbers', 'Seitenzahlen formatieren'],
  start: { format: model.state.section?.pageNumFormat ?? 'decimal', start: model.state.section?.pageNumStart ?? null },
  fields: [
    { key: 'format', words: ['Number format', 'Zahlenformat'], type: 'choice', options: FORMATS },
    { key: 'start', words: ['Start at (empty: go on)', 'Beginnen bei (leer: fortsetzen)'], type: 'number', unit: 'plain', least: 0, most: 32767, empty: true },
  ],
  done: ({ format, start }) => send(model, 'layout.pageNumberFormat', { format, start }),
})

export const pageDialogs: Readonly<Record<string, Make>> = { pageSetup, columns, watermark, pageBorders, pageNumbers }
