import type { Words } from '../../core/words.ts'
import type { FormSpec, Values } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import type { Params } from '../../core/session.ts'
import { send, type Make } from './send.ts'

const only = (values: Values, changed: ReadonlySet<string>): Values => Object.fromEntries(Object.entries(values).filter(([key]) => changed.has(key)))

const UNDERLINES: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['single', ['Single', 'Einfach']],
  ['double', ['Double', 'Doppelt']],
  ['thick', ['Thick', 'Dick']],
  ['dotted', ['Dotted', 'Gepunktet']],
  ['dash', ['Dashed', 'Gestrichelt']],
  ['wave', ['Wavy', 'Gewellt']],
]

const TOGGLES: Record<string, string> = { strike: 'format.strikethrough', smallCaps: 'format.smallCaps', caps: 'format.allCaps', hidden: 'format.hidden', superscript: 'format.superscript', subscript: 'format.subscript' }

async function applyFont(model: Model, values: Values, changed: ReadonlySet<string>): Promise<string | null> {
  const wanted: [string, Params][] = []
  if (changed.has('font')) wanted.push(['format.font', { name: values.font }])
  if (changed.has('size')) wanted.push(['format.size', { size: values.size }])
  if (changed.has('face')) wanted.push(['format.bold', { value: String(values.face).includes('bold') }], ['format.italic', { value: String(values.face).includes('italic') }])
  if (changed.has('underline')) wanted.push(['format.underline', values.underline === 'none' ? { value: false } : { value: true, style: values.underline }])
  if (changed.has('color')) wanted.push(['format.color', { color: values.color ?? 'auto' }])
  if (changed.has('spacing')) wanted.push(['format.spacing', { points: values.spacing }])
  for (const [key, id] of Object.entries(TOGGLES)) if (changed.has(key) && values[key] !== model.state.look[key]) wanted.push([id, {}])
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}

const FACES: readonly (readonly [string, Words])[] = [
  ['regular', ['Regular', 'Standard']],
  ['italic', ['Italic', 'Kursiv']],
  ['bold', ['Bold', 'Fett']],
  ['bold italic', ['Bold italic', 'Fett Kursiv']],
]

const font: Make = (model) => {
  const { look } = model.state
  const effect = (key: string, words: Words) => ({ key, words, type: 'check' as const })
  return {
    words: ['Font', 'Schriftart'],
    start: {
      font: look.font ?? '',
      size: look.size ?? null,
      face: [look.bold && 'bold', look.italic && 'italic'].filter(Boolean).join(' ') || 'regular',
      underline: look.underline ? 'single' : 'none',
      color: look.color && look.color !== 'auto' ? look.color : null,
      spacing: Number(look.spacing ?? 0),
      ...Object.fromEntries(Object.keys(TOGGLES).map((key) => [key, look[key] === true])),
    },
    fields: [
      { key: 'font', words: ['Font', 'Schriftart'], type: 'choice', options: model.fonts.map((name) => [name, [name, name]] as const) },
      { key: 'face', words: ['Style', 'Schriftschnitt'], type: 'choice', options: FACES },
      { key: 'size', words: ['Size', 'Schriftgrad'], type: 'number', unit: 'pt', least: 1, most: 1638 },
      { key: 'color', words: ['Colour', 'Farbe'], type: 'colour', none: ['Automatic', 'Automatisch'] },
      { key: 'underline', words: ['Underline', 'Unterstreichung'], type: 'choice', options: UNDERLINES },
      { key: 'spacing', words: ['Character spacing', 'Zeichenabstand'], type: 'number', unit: 'pt', step: 0.1, least: -20, most: 50 },
      { ...effect('strike', ['Strikethrough', 'Durchgestrichen']), section: ['Effects', 'Effekte'] },
      effect('superscript', ['Superscript', 'Hochgestellt']),
      effect('subscript', ['Subscript', 'Tiefgestellt']),
      effect('smallCaps', ['Small caps', 'Kapitälchen']),
      effect('caps', ['All caps', 'Großbuchstaben']),
      effect('hidden', ['Hidden', 'Ausgeblendet']),
    ],
    done: (values, changed) => applyFont(model, values, changed),
  }
}

const ALIGNS: readonly (readonly [string, Words])[] = [
  ['left', ['Left', 'Links']],
  ['center', ['Centred', 'Zentriert']],
  ['right', ['Right', 'Rechts']],
  ['justify', ['Justified', 'Blocksatz']],
]
const RULES: readonly (readonly [string, Words])[] = [
  ['multiple', ['Multiple', 'Mehrfach']],
  ['atLeast', ['At least', 'Mindestens']],
  ['exactly', ['Exactly', 'Genau']],
]

async function applyParagraph(model: Model, values: Values, changed: ReadonlySet<string>): Promise<string | null> {
  const wanted: [string, Params][] = []
  const some = (...keys: string[]) => keys.some((key) => changed.has(key))
  if (some('align')) wanted.push(['para.align', { value: values.align }])
  if (some('left', 'right', 'first')) wanted.push(['para.indents', { left: values.left, right: values.right, firstLine: values.first }])
  if (some('before', 'after')) wanted.push(['para.spacing', only({ before: values.before ?? 0, after: values.after ?? 0 }, changed)])
  if (some('rule', 'line')) wanted.push(['para.lineSpacing', values.rule === 'multiple' ? { value: values.line } : { [String(values.rule)]: values.line }])
  for (const key of ['keepNext', 'keepLines', 'pageBreakBefore', 'widowControl']) if (changed.has(key)) wanted.push([`para.${key}`, { value: values[key] }])
  for (const [id, params] of wanted) {
    const refused = await send(model, id, params)
    if (refused) return refused
  }
  return null
}

const paragraph: Make = (model) => {
  const held = model.state.status.paragraph
  return {
    words: ['Paragraph', 'Absatz'],
    start: {
      align: held?.align ?? 'left',
      left: held?.left ?? 0,
      right: held?.right ?? 0,
      first: held?.first ?? 0,
      before: held?.before ?? 0,
      after: held?.after ?? 0,
      rule: held?.lineSpacing.rule ?? 'multiple',
      line: held?.lineSpacing.value ?? 1,
      keepNext: held?.keepNext ?? false,
      keepLines: held?.keepLines ?? false,
      pageBreakBefore: held?.pageBreakBefore ?? false,
      widowControl: held?.widowControl ?? true,
    },
    fields: [
      { key: 'align', words: ['Alignment', 'Ausrichtung'], type: 'choice', options: ALIGNS },
      { key: 'left', section: ['Indentation', 'Einzug'], words: ['Left', 'Links'], type: 'number', unit: 'length', step: 0.25 },
      { key: 'right', words: ['Right', 'Rechts'], type: 'number', unit: 'length', step: 0.25 },
      { key: 'first', words: ['First line (negative: hanging)', 'Erste Zeile (negativ: hängend)'], type: 'number', unit: 'length', step: 0.25 },
      { key: 'before', section: ['Spacing', 'Abstand'], words: ['Before', 'Vor'], type: 'number', unit: 'pt', step: 6, least: 0, most: 1584 },
      { key: 'after', words: ['After', 'Nach'], type: 'number', unit: 'pt', step: 6, least: 0, most: 1584 },
      { key: 'rule', words: ['Line spacing', 'Zeilenabstand'], type: 'choice', options: RULES },
      { key: 'line', words: ['By', 'Um'], type: 'number', unit: 'plain', step: 0.25, least: 0.06, most: 1584 },
      { key: 'widowControl', section: ['Line and page breaks', 'Zeilen- und Seitenumbruch'], words: ['Avoid single lines at page ends', 'Absatzkontrolle'], type: 'check' },
      { key: 'keepNext', words: ['Keep with next', 'Nicht vom nächsten Absatz trennen'], type: 'check' },
      { key: 'keepLines', words: ['Keep lines together', 'Diesen Absatz zusammenhalten'], type: 'check' },
      { key: 'pageBreakBefore', words: ['Page break before', 'Seitenumbruch oberhalb'], type: 'check' },
    ],
    done: (values, changed) => applyParagraph(model, values, changed),
  }
}

const sort: Make = (model) => ({
  words: ['Sort paragraphs', 'Absätze sortieren'],
  start: { order: 'up' },
  fields: [
    {
      key: 'order',
      words: ['Order', 'Reihenfolge'],
      type: 'choice',
      options: [
        ['up', ['Ascending', 'Aufsteigend']],
        ['down', ['Descending', 'Absteigend']],
      ],
    },
  ],
  done: ({ order }) => send(model, 'para.sort', { descending: order === 'down' }),
})

const style: Make = (model) => ({
  words: ['Create a style from this text', 'Formatvorlage aus diesem Text erstellen'],
  submit: ['Create', 'Erstellen'],
  start: { name: '' },
  fields: [{ key: 'name', words: ['Name', 'Name'], type: 'text' }],
  done: ({ name }) => send(model, 'styles.create', { name, fromSelection: true }),
})

export const textDialogs: Readonly<Record<string, Make>> = { font, paragraph, sort, style }
