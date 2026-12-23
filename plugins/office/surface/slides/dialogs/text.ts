import type { Values } from '../../ui/FormDialog.tsx'
import type { Words } from '../../core/words.ts'
import { amount, check, choice, only, same, send, sendAll, text, type Choices, type Make } from './send.ts'

const UNDERLINES: Choices = [
  ['none', ['None', 'Ohne']],
  ['sng', ['Single', 'Einfach']],
  ['dbl', ['Double', 'Doppelt']],
  ['heavy', ['Heavy', 'Dick']],
  ['dotted', ['Dotted', 'Gepunktet']],
  ['dash', ['Dashed', 'Gestrichelt']],
  ['wavy', ['Wavy', 'Wellenlinie']],
]
const STRIKES: Choices = [
  ['none', ['None', 'Ohne']],
  ['sng', ['Strikethrough', 'Durchgestrichen']],
  ['dbl', ['Double strikethrough', 'Doppelt durchgestrichen']],
]
const RAISED: Choices = [
  ['none', ['Normal', 'Normal']],
  ['super', ['Superscript', 'Hochgestellt']],
  ['sub', ['Subscript', 'Tiefgestellt']],
]
const CAPS: Choices = [
  ['none', ['None', 'Keine']],
  ['small', ['Small caps', 'Kapitälchen']],
  ['all', ['All caps', 'Großbuchstaben']],
]

const hex = (colour: unknown): string | null => (typeof colour === 'string' && /^#[0-9a-f]{6}/i.test(colour) ? colour.slice(1, 7).toUpperCase() : null)

const font: Make = (model, held) => ({
  words: ['Font', 'Schriftart'],
  start: { family: String(held.family ?? ''), size: Number(held.size ?? 18), bold: held.bold === true, italic: held.italic === true, color: hex(held.color), underline: String(held.underline ?? 'none'), strike: String(held.strike ?? 'none'), baseline: String(held.baseline ?? 'none'), caps: String(held.caps ?? 'none'), spacing: Number(held.spacing ?? 0) },
  fields: [
    text('family', ['Font', 'Schriftart'], { suggestions: model.fonts }),
    amount('size', ['Size', 'Schriftgrad'], { unit: 'pt', least: 1, most: 4000 }),
    check('bold', ['Bold', 'Fett']),
    check('italic', ['Italic', 'Kursiv']),
    { key: 'color', words: ['Colour', 'Farbe'], type: 'colour' },
    choice('underline', ['Underline', 'Unterstreichung'], UNDERLINES, { section: ['Effects', 'Effekte'] }),
    choice('strike', ['Strikethrough', 'Durchstreichung'], STRIKES),
    choice('baseline', ['Position', 'Position'], RAISED),
    choice('caps', ['Capitals', 'Großbuchstaben'], CAPS),
    amount('spacing', ['Character spacing', 'Zeichenabstand'], { unit: 'pt', least: -100, most: 1000, step: 0.5 }),
  ],
  done: (values, changed) => (changed.size ? send(model, 'format.fontDialog', { ...only(values, changed), ...(changed.has('color') && values.color ? { color: `#${values.color}` } : {}) }) : null) ?? undefined,
})

const ALIGNS: Choices = [
  ['left', ['Left', 'Links']],
  ['center', ['Centred', 'Zentriert']],
  ['right', ['Right', 'Rechts']],
  ['justify', ['Justified', 'Blocksatz']],
  ['distributed', ['Distributed', 'Verteilt']],
]
const SPECIAL: Choices = [
  ['none', ['None', 'Ohne']],
  ['first', ['First line', 'Erste Zeile']],
  ['hanging', ['Hanging', 'Hängend']],
]

const paragraph: Make = (model, held) => {
  const exact = held.lineKind === 'exact' || held.lineKind === 'exactly'
  const start = { align: String(held.align ?? 'left'), indentLeft: Number(held.indentLeft ?? 0), special: String(held.special ?? 'none'), specialBy: Number(held.specialBy ?? 0), spaceBefore: Number(held.spaceBefore ?? 0), spaceAfter: Number(held.spaceAfter ?? 0), lineSpacing: exact ? null : Number(held.lineValue ?? 1), lineSpacingPt: exact ? Number(held.lineValue ?? 0) : null }
  const kind = (key: 'spaceBefore' | 'spaceAfter') => (held[`${key}Kind`] === 'pct' && start[key] !== 0 ? 'percent' : 'pt')
  const INDENT: Words = ['Indentation', 'Einzug']
  const SPACING: Words = ['Spacing', 'Abstand']
  return {
    words: ['Paragraph', 'Absatz'],
    start,
    fields: [
      choice('align', ['Alignment', 'Ausrichtung'], ALIGNS),
      amount('indentLeft', ['Before text', 'Vor Text'], { unit: 'length', least: 0, most: 4000, step: 0.25, section: INDENT }),
      choice('special', ['Special', 'Sondereinzug'], SPECIAL),
      amount('specialBy', ['By', 'Um'], { unit: 'length', least: 0, most: 4000, step: 0.25 }),
      amount('spaceBefore', ['Before', 'Vor'], { unit: kind('spaceBefore'), least: 0, most: 1584, step: 6, section: SPACING }),
      amount('spaceAfter', ['After', 'Nach'], { unit: kind('spaceAfter'), least: 0, most: 1584, step: 6 }),
      amount('lineSpacing', ['Line spacing', 'Zeilenabstand'], { unit: 'lines', least: 0.06, most: 9.99, step: 0.1, empty: true }),
      amount('lineSpacingPt', ['Or exactly', 'Oder genau'], { unit: 'pt', least: 1, most: 1584, empty: true }),
    ],
    done: (values, changed) => {
      if (!changed.size) return
      const sent: Values = { ...only(values, changed), ...(changed.has('special') || changed.has('specialBy') ? { special: values.special, specialBy: values.specialBy } : {}) }
      if (sent.lineSpacing === null) delete sent.lineSpacing
      if (sent.lineSpacingPt === null) delete sent.lineSpacingPt
      return send(model, 'format.paragraphDialog', { ...sent, ...(changed.has('spaceBefore') ? { spaceBeforeKind: kind('spaceBefore') === 'pt' ? 'pts' : 'pct' } : {}), ...(changed.has('spaceAfter') ? { spaceAfterKind: kind('spaceAfter') === 'pt' ? 'pts' : 'pct' } : {}) })
    },
  }
}

const columns: Make = (model, held) => ({
  words: ['Columns', 'Spalten'],
  start: { count: Number(held.count ?? 1), spacing: Number(held.spacing ?? 0) },
  fields: [amount('count', ['Number', 'Anzahl'], { least: 1, most: 16 }), amount('spacing', ['Spacing', 'Abstand'], { unit: 'length', least: 0, most: 1000, step: 0.25 })],
  done: ({ count, spacing }) => send(model, 'format.columns', { count, spacing }),
})

const replaceFont: Make = async (model) => {
  const used = (await model.session.ask<string[]>('font.used')) ?? []
  return {
    words: ['Replace fonts', 'Schriftarten ersetzen'],
    start: { from: used[0] ?? '', to: '' },
    fields: [choice('from', ['Replace', 'Ersetzen'], same(used)), text('to', ['With', 'Durch'], { suggestions: model.fonts })],
    done: ({ from, to }) => (to ? send(model, 'font.replace', { from, to }) : undefined),
  }
}

const tabs: Make = (model, held) => {
  const kept = (held.tabs as readonly { pos: number; align: string }[] | undefined) ?? []
  const shown = kept.map(({ pos }) => String(Math.round((pos / 72) * 254) / 100)).join('; ')
  return {
    words: ['Tabs', 'Tabstopps'],
    note: ['Positions in centimetres, separated by semicolons.', 'Positionen in Zentimetern, mit Semikolon getrennt.'],
    start: { places: shown, defaultTab: Number(held.defaultTab ?? 36) },
    fields: [text('places', ['Tab stops', 'Tabstopps']), amount('defaultTab', ['Default tab stops', 'Standardtabstopps'], { unit: 'length', least: 1, most: 1000, step: 0.25 })],
    done: ({ places, defaultTab }) => {
      const at = String(places).split(';').map((one) => Number(one.trim().replace(',', '.'))).filter((one) => one > 0)
      return sendAll(model, [['format.tabs', { set: at.map((cm) => ({ pos: (cm / 2.54) * 72, align: kept.find(({ pos }) => Math.abs(pos - (cm / 2.54) * 72) < 0.5)?.align ?? 'l' })) }], ['format.tabs', { defaultTab }]])
    },
  }
}

export const TEXT: Readonly<Record<string, Make>> = { 'dialog:font': font, 'dialog:paragraph': paragraph, 'dialog:spacing': paragraph, 'dialog:columns': columns, 'dialog:tabs': tabs, replaceFont }
