import type { Params } from '../../core/session.ts'
import { amount, check, choice, same, text } from '../../ui/fields.ts'
import { styleWords } from '../styleNames.ts'
import type { Style } from '../model.ts'
import { ALIGNS, RULES } from './text.ts'
import { send, type Make } from './send.ts'

const newStyle: Make = (model) => ({
  words: ['Create a style from this text', 'Formatvorlage aus diesem Text erstellen'],
  submit: ['Create', 'Erstellen'],
  start: { name: '' },
  fields: [text('name', ['Name', 'Name'])],
  done: async ({ name }) => (String(name).trim() ? send(model, 'styles.create', { name, fromSelection: true }) : ''),
})

const startOf = ({ name, next, look, lines }: Style) => ({
  name,
  next: next ?? '',
  font: look.font,
  size: look.size,
  color: look.color?.replace('#', '') ?? null,
  bold: look.bold,
  italic: look.italic,
  underline: look.underline !== 'none',
  align: lines.align,
  before: lines.before,
  after: lines.after,
  rule: lines.lineSpacing.rule,
  value: lines.lineSpacing.value,
})

const CHARACTER = ['font', 'size', 'bold', 'italic'] as const

const changeStyle: Make = (model, params) => {
  const style = model.styles.find(({ id }) => id === params?.style) ?? model.styles.find(({ name }) => name === model.state.look.styleName)
  if (!style) return null
  const whole = style.kind === 'paragraph'
  const names = model.styles.filter(({ kind }) => kind === 'paragraph').map(({ id, name }) => [id, styleWords(name)] as const)
  const [english, german] = styleWords(style.name)
  return {
    words: [`Change ${english}`, `${german} ändern`],
    note: ['Every place that uses this style changes with it.', 'Jede Stelle mit dieser Formatvorlage ändert sich mit.'],
    start: startOf(style),
    fields: [
      ...(style.builtin ? [] : [text('name', ['Name', 'Name'])]),
      choice('font', ['Font', 'Schriftart'], same([...new Set([style.look.font, ...model.fonts])])),
      amount('size', ['Size', 'Schriftgrad'], { unit: 'pt', least: 1, most: 1638 }),
      { key: 'color', words: ['Colour', 'Farbe'], type: 'colour', none: ['Automatic', 'Automatisch'] },
      check('bold', ['Bold', 'Fett']),
      check('italic', ['Italic', 'Kursiv']),
      check('underline', ['Underline', 'Unterstrichen']),
      ...(whole
        ? [
            choice('align', ['Alignment', 'Ausrichtung'], ALIGNS, { section: ['Paragraph', 'Absatz'] }),
            choice('next', ['Style of the next paragraph', 'Formatvorlage für den nächsten Absatz'], names),
            amount('before', ['Before', 'Vor'], { unit: 'pt', step: 6, least: 0, most: 1584 }),
            amount('after', ['After', 'Nach'], { unit: 'pt', step: 6, least: 0, most: 1584 }),
            choice('rule', ['Line spacing', 'Zeilenabstand'], RULES),
            amount('value', ['By', 'Um'], { step: 0.25, least: 0.06, most: 1584 }),
          ]
        : []),
    ],
    done: async (values, changed) => {
      if (changed.has('name') && !String(values.name).trim()) return ''
      const chr: Params = Object.fromEntries(CHARACTER.filter((key) => changed.has(key)).map((key) => [key, values[key]]))
      if (changed.has('color')) chr.color = values.color ?? 'auto'
      if (changed.has('underline')) chr.underline = values.underline ? 'single' : 'none'
      const para: Params = {}
      if (changed.has('align')) para.align = values.align
      if (changed.has('before')) para.spaceBefore = values.before
      if (changed.has('after')) para.spaceAfter = values.after
      if (changed.has('rule') || changed.has('value')) para.lineSpacing = { rule: values.rule, value: values.value }
      const more = Object.fromEntries((['name', 'next'] as const).filter((key) => changed.has(key)).map((key) => [key, values[key]]))
      return changed.size ? send(model, 'styles.modify', { style: style.id, chr, para, ...more }) : null
    },
  }
}

export const styleDialogs: Readonly<Record<string, Make>> = { newStyle, changeStyle }
