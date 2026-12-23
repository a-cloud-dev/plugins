import { DataGrid } from '../../ui/DataGrid.tsx'
import { amount, choice, said, same, text, type Choices } from '../../ui/fields.ts'
import { base64, chooseFiles } from '../../ui/files.ts'
import type { FormSpec, Values } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { send, type Make } from './send.ts'

type List = { headers: string[]; rows: string[][]; rules: { field: string; op: string; value?: string; join?: string }[]; sort: { field: string; descending?: boolean }[] }

const SHOWN = 200
const ACCEPTED = '.xlsx,.xlsm,.xls,.ods,.csv,.tsv,.txt'
const FIRST = [
  ['Anrede', 'Vorname', 'Nachname', 'Straße', 'PLZ', 'Ort'],
  ...Array.from({ length: 4 }, () => Array.from({ length: 6 }, () => '')),
]

export const NO_LIST = said(['No recipients yet', 'Noch keine Empfänger'], ['Choose recipients first, from a spreadsheet, a CSV file or a new list.', 'Wähle zuerst Empfänger aus, aus einer Tabelle, einer CSV-Datei oder einer neuen Liste.'])

const chosen = (accept: string): Promise<File | null> => new Promise((done) => chooseFiles(accept, ([file]) => done(file ?? null)))

export async function loadRecipients(model: Model): Promise<FormSpec | null> {
  const file = await chosen(ACCEPTED)
  if (!file) return null
  const source = { path: file.name, data: await base64(file) }
  const { value, refused } = await model.session.attempt<{ chooseSheet?: boolean; sheets?: string[] }>('mailings.recipients', source)
  if (refused) return said(['This list cannot be read', 'Diese Liste ist nicht lesbar'], ['The first row has to name the fields, and every further row is one recipient.', 'Die erste Zeile muss die Felder benennen, jede weitere Zeile ist ein Empfänger.'])
  if (!value?.chooseSheet) return null
  const sheets = value.sheets ?? []
  return {
    words: ['Choose a sheet', 'Tabellenblatt auswählen'],
    start: { sheet: sheets[0] ?? '' },
    fields: [choice('sheet', ['Recipients are on', 'Empfänger stehen auf'], same(sheets))],
    done: ({ sheet }) => send(model, 'mailings.recipients', { ...source, sheet }),
  }
}

const listForm = (model: Model, rows: readonly (readonly string[])[], rest: readonly (readonly string[])[], id: string): FormSpec => ({
  words: ['Recipients', 'Empfänger'],
  note: rest.length > 0 ? [`The first ${SHOWN} of ${rest.length + SHOWN} are shown. The others stay as they are.`, `Zu sehen sind die ersten ${SHOWN} von ${rest.length + SHOWN}. Die übrigen bleiben, wie sie sind.`] : ['The first row names the fields. You can paste cells from a spreadsheet.', 'Die erste Zeile benennt die Felder. Zellen aus einer Tabelle lassen sich einfügen.'],
  start: { rows: JSON.stringify(rows) },
  fields: [{ key: 'rows', words: ['Recipients', 'Empfänger'], type: 'own', draw: (value, onChange) => <DataGrid list column={['Field', 'Feld']} rows={JSON.parse(String(value)) as string[][]} onChange={(next) => onChange(JSON.stringify(next))} /> }],
  done: (values) => {
    const [head = [], ...body] = JSON.parse(String(values.rows)) as string[][]
    const kept = body.filter((row) => row.some((cell) => cell.trim() !== ''))
    return send(model, id, { fields: head.map((name, at) => name.trim() || `Feld ${at + 1}`), rows: [...kept, ...rest] })
  },
})

const listed = (model: Model): Promise<List | null> => model.session.ask<List>('mailings.editRecipients')

const newRecipients: Make = (model) => listForm(model, FIRST, [], 'mailings.recipients')

const editRecipients: Make = async (model) => {
  const list = await listed(model)
  if (!list) return NO_LIST
  return listForm(model, [list.headers, ...list.rows.slice(0, SHOWN)], list.rows.slice(SHOWN), 'mailings.editRecipients')
}

const TESTS: Choices = [
  ['equal', ['is', 'ist']],
  ['notEqual', ['is not', 'ist nicht']],
  ['contains', ['contains', 'enthält']],
  ['notContains', ['does not contain', 'enthält nicht']],
  ['blank', ['is empty', 'ist leer']],
  ['notBlank', ['is not empty', 'ist nicht leer']],
  ['greater', ['is greater than', 'ist größer als']],
  ['less', ['is less than', 'ist kleiner als']],
]

function ruleOf(values: Values, at: number): object[] {
  const field = values[`field${at}`]
  if (!field) return []
  return [{ field, op: values[`op${at}`], value: values[`value${at}`], ...(at > 1 ? { join: values.join } : {}) }]
}

const filterRecipients: Make = async (model) => {
  const list = await listed(model)
  if (!list) return NO_LIST
  const [one, two] = list.rules
  const fields: Choices = [['', ['No condition', 'Keine Bedingung']], ...same(list.headers)]
  return {
    words: ['Filter and sort recipients', 'Empfänger filtern und sortieren'],
    start: { field1: one?.field ?? '', op1: one?.op ?? 'equal', value1: one?.value ?? '', join: two?.join ?? 'and', field2: two?.field ?? '', op2: two?.op ?? 'equal', value2: two?.value ?? '', sort: list.sort[0]?.field ?? '', order: list.sort[0]?.descending ? 'down' : 'up' },
    fields: [
      choice('field1', ['Field', 'Feld'], fields, { section: ['Only recipients whose', 'Nur Empfänger, bei denen'] }),
      choice('op1', ['Condition', 'Bedingung'], TESTS),
      text('value1', ['Value', 'Wert']),
      choice('join', ['Link', 'Verknüpfung'], [['and', ['and also', 'und zugleich']], ['or', ['or', 'oder']]], { section: ['Second condition', 'Zweite Bedingung'] }),
      choice('field2', ['Field', 'Feld'], fields),
      choice('op2', ['Condition', 'Bedingung'], TESTS),
      text('value2', ['Value', 'Wert']),
      choice('sort', ['Sort by', 'Sortieren nach'], [['', ['Order of the list', 'Reihenfolge der Liste']], ...same(list.headers)], { section: ['Order', 'Reihenfolge'] }),
      choice('order', ['Order', 'Reihenfolge'], [['up', ['Ascending', 'Aufsteigend']], ['down', ['Descending', 'Absteigend']]]),
    ],
    done: (values) => send(model, 'mailings.filterRecipients', { rules: [...ruleOf(values, 1), ...ruleOf(values, 2)], sort: values.sort ? [{ field: values.sort, descending: values.order === 'down' }] : [] }),
  }
}

const findRecipient: Make = (model) => ({
  words: ['Find recipient', 'Empfänger suchen'],
  submit: ['Find', 'Suchen'],
  start: { text: '' },
  fields: [text('text', ['Name, town or any other field', 'Name, Ort oder ein anderes Feld'])],
  done: async ({ text }) => ((await send(model, 'mailings.findRecipient', { text })) ? (document.documentElement.lang.startsWith('de') ? 'Niemand in der Liste passt dazu.' : 'Nobody in the list matches.') : null),
})

const goToRecipient: Make = (model) => ({
  words: ['Go to recipient', 'Gehe zu Empfänger'],
  start: { record: model.state.status.mail?.record ?? 1 },
  fields: [amount('record', ['Number', 'Nummer'], { least: 1, most: model.state.status.mail?.records ?? 1 })],
  done: ({ record }) => send(model, 'mailings.goToRecord', { record: Math.round(Number(record)) }),
})

export const recipientDialogs: Readonly<Record<string, Make>> = { newRecipients, editRecipients, filterRecipients, findRecipient, goToRecipient }
