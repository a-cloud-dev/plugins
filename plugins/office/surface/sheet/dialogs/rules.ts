import type { Params } from '../../core/session.ts'
import type { Words } from '../../core/words.ts'
import type { Field, Values } from '../../ui/FormDialog.tsx'
import { amount, check, choice, send, text, type Choices, type Make } from './send.ts'

const PRESETS: Choices = [
  ['lightRedFillDarkRedText', ['Light red fill with dark red text', 'Hellrote Füllung, dunkelroter Text']],
  ['yellowFillDarkYellowText', ['Yellow fill with dark yellow text', 'Gelbe Füllung, dunkelgelber Text']],
  ['greenFillDarkGreenText', ['Green fill with dark green text', 'Grüne Füllung, dunkelgrüner Text']],
  ['lightRedFill', ['Light red fill', 'Hellrote Füllung']],
  ['redText', ['Red text', 'Roter Text']],
  ['redBorder', ['Red border', 'Roter Rahmen']],
]
const PERIODS: Choices = [
  ['yesterday', ['Yesterday', 'Gestern']],
  ['today', ['Today', 'Heute']],
  ['tomorrow', ['Tomorrow', 'Morgen']],
  ['last7Days', ['In the last 7 days', 'In den letzten 7 Tagen']],
  ['lastWeek', ['Last week', 'Letzte Woche']],
  ['thisWeek', ['This week', 'Diese Woche']],
  ['nextWeek', ['Next week', 'Nächste Woche']],
  ['lastMonth', ['Last month', 'Letzter Monat']],
  ['thisMonth', ['This month', 'Dieser Monat']],
  ['nextMonth', ['Next month', 'Nächster Monat']],
]

type Kind = { words: Words; fields: readonly Field[]; start: Values; rule: (values: Values) => Params }
const VALUE: Words = ['Value or cell', 'Wert oder Zelle']

const compared = (operator: string, words: Words): Kind => ({ words, fields: [text('value', VALUE)], start: { value: '' }, rule: ({ value }) => ({ type: 'cellIs', operator, value }) })

const KINDS: Readonly<Record<string, Kind>> = {
  greater: compared('greater', ['Greater than', 'Größer als']),
  less: compared('less', ['Less than', 'Kleiner als']),
  equal: compared('equal', ['Equal to', 'Gleich']),
  between: { words: ['Between', 'Zwischen'], fields: [text('value', VALUE), text('value2', ['and', 'und'])], start: { value: '', value2: '' }, rule: ({ value, value2 }) => ({ type: 'cellIs', operator: 'between', value, value2 }) },
  containsText: { words: ['Text that contains', 'Textinhalt'], fields: [text('text', ['Text', 'Text'])], start: { text: '' }, rule: ({ text: held }) => ({ type: 'containsText', text: held }) },
  timePeriod: { words: ['A date occurring', 'Datum'], fields: [choice('period', ['When', 'Wann'], PERIODS)], start: { period: 'today' }, rule: ({ period }) => ({ type: 'timePeriod', period }) },
  duplicate: { words: ['Duplicate values', 'Doppelte Werte'], fields: [choice('type', ['Highlight', 'Hervorheben'], [['duplicate', ['Duplicate values', 'Doppelte Werte']], ['unique', ['Unique values', 'Eindeutige Werte']]])], start: { type: 'duplicate' }, rule: ({ type }) => ({ type }) },
  top10: {
    words: ['Top or bottom values', 'Obere oder untere Werte'],
    fields: [choice('bottom', ['Highlight', 'Hervorheben'], [['false', ['Top', 'Obere']], ['true', ['Bottom', 'Untere']]]), amount('rank', ['How many', 'Wie viele'], { least: 1, most: 1000 }), check('percent', ['Percent of all values', 'Prozent aller Werte'])],
    start: { bottom: 'false', rank: 10, percent: false },
    rule: ({ bottom, rank, percent }) => ({ type: 'top10', bottom: bottom === 'true', rank, percent }),
  },
  aboveAverage: { words: ['Above or below average', 'Über oder unter dem Durchschnitt'], fields: [choice('below', ['Highlight', 'Hervorheben'], [['false', ['Above average', 'Über dem Durchschnitt']], ['true', ['Below average', 'Unter dem Durchschnitt']]])], start: { below: 'false' }, rule: ({ below }) => ({ type: 'aboveAverage', below: below === 'true' }) },
  expression: { words: ['Rule with a formula', 'Regel mit Formel'], fields: [text('formula', ['Highlight cells where this is true', 'Zellen hervorheben, für die dies wahr ist'], { hint: ['=$B2>100', '=$B2>100'] })], start: { formula: '=' }, rule: ({ formula }) => ({ type: 'expression', formula }) },
}

const styled = ({ preset, fill, color }: Values, changed: ReadonlySet<string>): Params => {
  if (!changed.has('fill') && !changed.has('color')) return { preset }
  return { style: { ...(fill ? { fill: `#${fill}` } : {}), ...(color ? { font: { color: `#${color}` } } : {}) } }
}

const rule: Make = (model, params) => {
  const kind = KINDS[String(params?.rule)] ?? KINDS.expression
  if (!kind) return null
  return {
    words: kind.words,
    start: { ...kind.start, preset: 'lightRedFillDarkRedText', fill: null, color: null },
    fields: [...kind.fields, choice('preset', ['with', 'mit'], PRESETS), { key: 'fill', words: ['or own fill', 'oder eigene Füllung'], type: 'colour', none: ['None', 'Keine'] }, { key: 'color', words: ['and own text colour', 'und eigene Schriftfarbe'], type: 'colour', none: ['None', 'Keine'] }],
    done: (values, changed) => {
      if (Object.keys(kind.start).some((key) => String(values[key]).trim() === '' || values[key] === '=')) return Promise.resolve('')
      return send(model, 'home.conditionalFormat', { rule: { ...kind.rule(values), ...styled(values, changed) } })
    },
  }
}

export const ruleDialogs: Readonly<Record<string, Make>> = { rule, ruleCell: (model) => rule(model, { rule: 'expression' }) }
