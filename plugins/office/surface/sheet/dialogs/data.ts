import type { Params } from '../../core/session.ts'
import type { Words } from '../../core/words.ts'
import type { Field, Values } from '../../ui/FormDialog.tsx'
import { chooseText } from '../../ui/files.ts'
import type { Model } from '../model.ts'
import { areaName } from '../names.ts'
import { amount, check, choice, columnChoices, firstArea, region, selected, send, text, type Choices, type Make } from './send.ts'

const HEADER: Words = ['The first row holds headings', 'Die erste Zeile enthält Überschriften']
const RANGE: Words = ['Range', 'Bereich']
const ORDERS: Choices = [
  ['asc', ['A to Z, smallest first', 'A bis Z, kleinste zuerst']],
  ['desc', ['Z to A, largest first', 'Z bis A, größte zuerst']],
]
export const FUNCTIONS: Choices = [
  ['sum', ['Sum', 'Summe']],
  ['count', ['Count', 'Anzahl']],
  ['average', ['Average', 'Mittelwert']],
  ['max', ['Maximum', 'Maximum']],
  ['min', ['Minimum', 'Minimum']],
  ['product', ['Product', 'Produkt']],
]

const sort: Make = async (model) => {
  const { range, columns, header } = await region(model)
  const options = columnChoices(columns)
  const levels = Math.min(3, columns.length)
  const none: Choices = [['', ['–', '–']]]
  const fields = Array.from({ length: levels }, (_, at): Field[] => [choice(`column${at}`, at ? ['Then by', 'Dann nach'] : ['Sort by', 'Sortieren nach'], at ? [...none, ...options] : options), choice(`order${at}`, ['Order', 'Reihenfolge'], ORDERS)]).flat()
  const active = columns[Math.max(0, model.state.view.active[1] - (model.state.view.ranges[0]?.[1] ?? 0))] ?? columns[0]
  const start: Values = { range, header, matchCase: false }
  for (let at = 0; at < levels; at += 1) Object.assign(start, { [`column${at}`]: at ? '' : (active?.letter ?? 'A'), [`order${at}`]: 'asc' })
  return {
    words: ['Sort', 'Sortieren'],
    submit: ['Sort', 'Sortieren'],
    start,
    fields: [...fields, text('range', RANGE), check('header', HEADER), check('matchCase', ['Match case', 'Groß-/Kleinschreibung beachten'])],
    done: (values) => {
      const keys = Array.from({ length: levels }, (_, at) => ({ column: values[`column${at}`], order: values[`order${at}`] })).filter(({ column }) => column)
      return send(model, 'data.sort', { range: values.range, header: values.header, matchCase: values.matchCase, keys })
    },
  }
}

const OPERATORS: Choices = [
  ['=', ['equals', 'ist gleich']],
  ['<>', ['does not equal', 'ist nicht gleich']],
  ['>', ['is greater than', 'ist größer als']],
  ['>=', ['is at least', 'ist größer oder gleich']],
  ['<', ['is less than', 'ist kleiner als']],
  ['<=', ['is at most', 'ist kleiner oder gleich']],
  ['contains', ['contains', 'enthält']],
  ['begins', ['begins with', 'beginnt mit']],
  ['ends', ['ends with', 'endet mit']],
  ['lacks', ['does not contain', 'enthält nicht']],
]
const PATTERNS: Readonly<Record<string, readonly [string, (value: string) => string]>> = {
  contains: ['=', (value) => `*${value}*`],
  begins: ['=', (value) => `${value}*`],
  ends: ['=', (value) => `*${value}`],
  lacks: ['<>', (value) => `*${value}*`],
}
const matched = (op: unknown, value: unknown) => {
  const [real, shape] = PATTERNS[String(op)] ?? [String(op), (held: string) => held]
  return { op: real, value: shape(String(value)) }
}

const filterRule: Make = (model, params) => ({
  words: ['Custom filter', 'Benutzerdefinierter Filter'],
  submit: ['Filter', 'Filtern'],
  start: { op: 'contains', value: '', join: 'and', op2: '=', value2: '' },
  fields: [choice('op', ['Show rows whose value', 'Zeilen anzeigen, deren Wert'], OPERATORS), text('value', ['Value', 'Wert']), choice('join', ['Link', 'Verknüpfung'], [['and', ['and', 'und']], ['or', ['or', 'oder']]]), choice('op2', ['Second condition', 'Zweite Bedingung'], OPERATORS), text('value2', ['Value (optional)', 'Wert (optional)'])],
  done: ({ op, value, join, op2, value2 }) => {
    const second = matched(op2, value2)
    return send(model, 'data.filterBy', { column: params?.column, custom: { ...matched(op, value), ...(value2 ? { op2: second.op, value2: second.value, and: join === 'and' } : {}) } })
  },
})

const advancedFilter: Make = async (model) => {
  const { range } = await region(model)
  return {
    words: ['Advanced filter', 'Spezialfilter'],
    note: ['The criteria range repeats the headings and has the conditions below them. Conditions in one row all apply, those in several rows one by one.', 'Der Kriterienbereich wiederholt die Überschriften, darunter stehen die Bedingungen. In einer Zeile gelten alle zusammen, in mehreren Zeilen jede für sich.'],
    submit: ['Filter', 'Filtern'],
    start: { range, criteria: '', copyTo: '', unique: false },
    fields: [text('range', ['List', 'Listenbereich']), text('criteria', ['Criteria', 'Kriterienbereich'], { hint: ['H1:I3', 'H1:I3'] }), text('copyTo', ['Copy to (empty: filter in place)', 'Kopieren nach (leer: an gleicher Stelle)']), check('unique', ['Unique records only', 'Keine Duplikate'])],
    done: ({ range: list, criteria, copyTo, unique }) => send(model, 'data.advancedFilter', { range: list, unique, ...(criteria ? { criteria } : {}), ...(copyTo ? { copyTo } : {}) }),
  }
}

const textToColumns: Make = (model) => ({
  words: ['Text to columns', 'Text in Spalten'],
  submit: ['Split', 'Aufteilen'],
  start: { comma: false, semicolon: true, tab: true, space: false, other: '', treatConsecutive: false, destination: '' },
  fields: [
    check('semicolon', ['Semicolon', 'Semikolon'], { section: ['Split at', 'Trennen bei'] }),
    check('comma', ['Comma', 'Komma']),
    check('tab', ['Tab', 'Tabstopp']),
    check('space', ['Space', 'Leerzeichen']),
    text('other', ['Other character', 'Anderes Zeichen']),
    check('treatConsecutive', ['Treat several in a row as one', 'Aufeinanderfolgende Trennzeichen als ein Zeichen']),
    text('destination', ['Destination (empty: here)', 'Zielbereich (leer: hier)']),
  ],
  done: ({ comma, semicolon, tab, space, other, treatConsecutive, destination }) => {
    const delimiters = [comma && ',', semicolon && ';', tab && '\t', space && ' '].filter(Boolean)
    if (!delimiters.length && !other) return Promise.resolve('')
    return send(model, 'data.textToColumns', { delimiters, treatConsecutive, ...(other ? { other } : {}), ...(destination ? { destination } : {}) })
  },
})

const removeDuplicates: Make = async (model) => {
  const { range, columns, header } = await region(model)
  return {
    words: ['Remove duplicates', 'Duplikate entfernen'],
    submit: ['Remove', 'Entfernen'],
    start: { range, header, ...Object.fromEntries(columns.map(({ letter }) => [`column.${letter}`, true])) },
    fields: [text('range', RANGE), check('header', HEADER), ...columns.map(({ letter, title }, at) => check(`column.${letter}`, title === letter ? [`Column ${letter}`, `Spalte ${letter}`] : [title, title], at ? {} : { section: ['Rows are the same if these match', 'Zeilen gelten als gleich, wenn diese übereinstimmen'] }))],
    done: async (values) => {
      const chosen = columns.filter(({ letter }) => values[`column.${letter}`]).map(({ letter }) => letter)
      if (!chosen.length) return ''
      return told(model, 'data.removeDuplicates', { range: values.range, header: values.header, columns: chosen }, ({ removed, remaining }) => [`${removed} rows removed, ${remaining} remain.`, `${removed} Zeilen entfernt, ${remaining} bleiben.`])
    },
  }
}

async function told(model: Model, id: string, params: Params, words: (answer: Record<string, number>) => Words): Promise<string | null> {
  const answer = (await model.session.run(id, params)) as Record<string, number> | null
  if (answer) model.tell(words(answer))
  return answer ? null : ''
}

const subtotal: Make = async (model) => {
  const { range, columns, header } = await region(model)
  const options = columnChoices(columns)
  return {
    words: ['Subtotal', 'Teilergebnis'],
    note: ['Sort by the grouping column first.', 'Sortiere vorher nach der Gruppenspalte.'],
    start: { range, header, groupBy: columns[0]?.letter ?? 'A', function: 'sum', column: columns.at(-1)?.letter ?? 'A' },
    fields: [choice('groupBy', ['At each change in', 'Gruppieren nach'], options), choice('function', ['Use', 'Unter Verwendung von'], FUNCTIONS), choice('column', ['Add subtotal to', 'Teilergebnis addieren zu'], options), text('range', RANGE), check('header', HEADER)],
    done: ({ column, ...values }) => send(model, 'data.subtotal', { ...values, columns: [column] }),
  }
}

const consolidate: Make = (model) => ({
  words: ['Consolidate', 'Konsolidieren'],
  start: { sources: '', function: 'sum', destination: model.state.view.cell.name, topRow: true, leftColumn: true },
  fields: [
    text('sources', ['Ranges, one per line', 'Bereiche, einer je Zeile'], { long: true, hint: ['January!A1:C10', 'Januar!A1:C10'] }),
    choice('function', ['Function', 'Funktion'], FUNCTIONS),
    text('destination', ['Destination', 'Ziel']),
    check('topRow', ['Labels in the top row', 'Beschriftung aus oberster Zeile']),
    check('leftColumn', ['Labels in the left column', 'Beschriftung aus linker Spalte']),
  ],
  done: ({ sources, ...values }) => {
    const list = String(sources).split('\n').map((line) => line.trim()).filter(Boolean)
    return list.length ? send(model, 'data.consolidate', { ...values, sources: list }) : Promise.resolve('')
  },
})

const outline: Make = async (model) => {
  const held = await model.session.ask<{ summaryBelow: boolean; summaryRight: boolean }>('data.outlineSettings')
  return {
    words: ['Outline settings', 'Einstellungen der Gliederung'],
    start: { summaryBelow: held?.summaryBelow ?? true, summaryRight: held?.summaryRight ?? true },
    fields: [check('summaryBelow', ['Summary rows below the detail', 'Hauptzeilen unter Detaildaten']), check('summaryRight', ['Summary columns to the right of the detail', 'Hauptspalten rechts von Detaildaten'])],
    done: (values) => send(model, 'data.outlineSettings', { ...values }),
  }
}

const importText: Make = async (model) => {
  const file = await chooseText()
  if (!file) return null
  return {
    words: ['From text or CSV', 'Aus Text/CSV'],
    note: [`${file.name} is imported into a new sheet.`, `${file.name} wird in ein neues Blatt eingelesen.`],
    submit: ['Import', 'Einlesen'],
    start: { delimiter: 'auto' },
    fields: [choice('delimiter', ['Separator', 'Trennzeichen'], [['auto', ['Recognise', 'Erkennen']], [';', ['Semicolon', 'Semikolon']], [',', ['Comma', 'Komma']], ['\t', ['Tab', 'Tabstopp']], ['|', ['Bar |', 'Strich |']]])],
    done: ({ delimiter }) => send(model, 'data.fromTextCsv', { text: file.text, sheet: file.name.replace(/\.[^.]+$/, '').replace(/[[\]:*?/\\]/g, ' ').slice(0, 31), ...(delimiter === 'auto' ? {} : { delimiter }) }),
  }
}

const TYPES: Choices = [
  ['any', ['Any value', 'Jeden Wert']],
  ['list', ['List', 'Liste']],
  ['whole', ['Whole number', 'Ganze Zahl']],
  ['decimal', ['Decimal', 'Dezimal']],
  ['date', ['Date', 'Datum']],
  ['time', ['Time', 'Zeit']],
  ['textLength', ['Text length', 'Textlänge']],
  ['custom', ['Formula', 'Formel']],
]
export const COMPARED: Choices = [
  ['between', ['between', 'zwischen']],
  ['notBetween', ['not between', 'nicht zwischen']],
  ['equal', ['equal to', 'gleich']],
  ['notEqual', ['not equal to', 'ungleich']],
  ['greater', ['greater than', 'größer als']],
  ['less', ['less than', 'kleiner als']],
  ['greaterOrEqual', ['at least', 'größer oder gleich']],
  ['lessOrEqual', ['at most', 'kleiner oder gleich']],
]

const validation: Make = (model) => ({
  words: ['Data validation', 'Datenüberprüfung'],
  start: { type: 'list', operator: 'between', formula1: '', formula2: '', ignoreBlank: true, dropdown: true, inputTitle: '', inputMessage: '', errorStyle: 'stop', errorTitle: '', errorMessage: '' },
  fields: [
    choice('type', ['Allow', 'Zulassen'], TYPES, { section: [`Rule for ${selected(model)}`, `Regel für ${selected(model)}`] }),
    choice('operator', ['Compare (not for lists and formulas)', 'Vergleich (nicht bei Liste und Formel)'], COMPARED),
    text('formula1', ['Entries with semicolons, range, value or formula', 'Einträge mit Semikolon, Bereich, Wert oder Formel'], { hint: ['Yes; No or =$A$1:$A$9', 'Ja; Nein oder =$A$1:$A$9'] }),
    text('formula2', ['and (upper limit)', 'und (Obergrenze)']),
    check('ignoreBlank', ['Ignore blank cells', 'Leere Zellen ignorieren']),
    check('dropdown', ['Show the list in the cell', 'Liste in der Zelle anzeigen']),
    text('inputTitle', ['Title', 'Titel'], { section: ['Hint when the cell is chosen', 'Hinweis beim Auswählen'] }),
    text('inputMessage', ['Text', 'Text']),
    choice('errorStyle', ['On wrong entries', 'Bei falscher Eingabe'], [['stop', ['Refuse', 'Ablehnen']], ['warning', ['Warn', 'Warnen']], ['information', ['Inform', 'Informieren']]], { section: ['Error message', 'Fehlermeldung'] }),
    text('errorTitle', ['Title', 'Titel']),
    text('errorMessage', ['Text', 'Text']),
  ],
  done: (values) => {
    if (values.type === 'any') return send(model, 'data.validation', { clear: true })
    const typed = String(values.formula1).trim()
    if (!typed) return Promise.resolve('')
    const listed = values.type === 'list' && !typed.startsWith('=')
    const formula1 = listed ? typed.split(';').map((item) => item.trim()).join(',') : typed
    return send(model, 'data.validation', { ...Object.fromEntries(Object.entries(values).filter(([, value]) => value !== '')), formula1 })
  },
})

const table: Make = async (model, params) => {
  if (model.state.status.table) return null
  const { range, header } = await region(model)
  const style = params?.style ? { style: params.style } : {}
  return {
    words: ['Create table', 'Tabelle erstellen'],
    submit: ['Create', 'Erstellen'],
    start: { range, header: header || range.includes(':') },
    fields: [text('range', ['Where is the data?', 'Wo sind die Daten?']), check('header', HEADER)],
    done: (values) => send(model, 'insert.table', { ...values, ...style }),
  }
}

const tableName: Make = (model) => ({
  words: ['Table name', 'Tabellenname'],
  start: { name: model.state.status.table?.name ?? '' },
  fields: [text('name', ['Name', 'Name'])],
  done: ({ name }) => send(model, 'table.rename', { name }),
})

const tableSize: Make = (model) => ({
  words: ['Resize table', 'Tabellengröße ändern'],
  start: { range: model.state.status.table ? areaName(model.state.status.table.range) : firstArea(model) },
  fields: [text('range', RANGE)],
  done: ({ range }) => send(model, 'table.resize', { range }),
})

export const dataDialogs: Readonly<Record<string, Make>> = { sort, filterRule, advancedFilter, textToColumns, removeDuplicates, subtotal, consolidate, outline, importText, validation, table, tableName, tableSize }
