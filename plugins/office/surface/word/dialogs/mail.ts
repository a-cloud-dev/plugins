import type { Params } from '../../core/session.ts'
import { speakerOf, type Words } from '../../core/words.ts'
import { amount, check, choice, said, same, text, type Choices } from '../../ui/fields.ts'
import type { Model } from '../model.ts'
import { addressSteps, greetingSteps, guessed, labelFields, type Part, type Step } from './fields.ts'
import { NO_LIST } from './recipients.tsx'
import { send, sendAll, type Make } from './send.ts'

const fieldsOf = (model: Model): readonly string[] => model.state.status.mail?.fields ?? []

const PARTS: readonly (readonly [Part, Words])[] = [
  ['company', ['Company', 'Firma']],
  ['title', ['Form of address', 'Anrede']],
  ['first', ['First name', 'Vorname']],
  ['last', ['Last name', 'Nachname']],
  ['street', ['Street', 'Straße']],
  ['code', ['Postcode', 'Postleitzahl']],
  ['town', ['Town', 'Ort']],
  ['country', ['Country', 'Land']],
]

const PREVIEW: Step = ['mailings.preview', { value: true }]

const NONE: Choices = [['', ['Leave out', 'Weglassen']]]

const addressBlock: Make = (model) => {
  const fields = fieldsOf(model)
  if (fields.length === 0) return NO_LIST
  return {
    words: ['Address block', 'Adressblock'],
    submit: ['Insert', 'Einfügen'],
    note: ['Lines without a field are left out.', 'Zeilen ohne Feld entfallen.'],
    start: Object.fromEntries(PARTS.map(([part]) => [part, guessed(fields, part)])),
    fields: PARTS.map(([part, words]) => choice(part, words, [...NONE, ...same(fields)])),
    done: (values) => sendAll(model, [...addressSteps(values as Partial<Record<Part, string>>), PREVIEW]),
  }
}

const greeting: Make = (model) => {
  const fields = fieldsOf(model)
  if (fields.length === 0) return NO_LIST
  const title = guessed(fields, 'title')
  return {
    words: ['Greeting line', 'Grußzeile'],
    submit: ['Insert', 'Einfügen'],
    start: { form: title ? 'formal' : 'day', title, first: guessed(fields, 'first'), last: guessed(fields, 'last') },
    fields: [
      choice('form', ['Greeting', 'Anrede'], [['formal', ['Sehr geehrte Frau … / Sehr geehrter Herr …', 'Sehr geehrte Frau … / Sehr geehrter Herr …']], ['day', ['Guten Tag …', 'Guten Tag …']], ['hello', ['Hallo …', 'Hallo …']], ['dear', ['Dear …', 'Dear …']]]),
      choice('title', ['Field with Frau or Herr', 'Feld mit Frau oder Herr'], [...NONE, ...same(fields)]),
      choice('first', ['First name', 'Vorname'], [...NONE, ...same(fields)]),
      choice('last', ['Last name', 'Nachname'], [...NONE, ...same(fields)]),
    ],
    done: ({ form, title, first, last }) => sendAll(model, [...greetingSteps({ form: form === 'formal' && !title ? 'day' : String(form), title: String(title), first: String(first), last: String(last) }), PREVIEW]),
  }
}

const RULES: Choices = [
  ['IF', ['If … then … else', 'Wenn … dann … sonst']],
  ['SKIPIF', ['Skip the recipient if', 'Empfänger überspringen, wenn']],
  ['NEXT', ['Next recipient on the same page', 'Nächster Empfänger auf derselben Seite']],
  ['MERGEREC', ['Number of the recipient', 'Nummer des Empfängers']],
]

const mailRule: Make = (model) => {
  const fields = fieldsOf(model)
  if (fields.length === 0) return NO_LIST
  return {
    words: ['Rule', 'Regel'],
    submit: ['Insert', 'Einfügen'],
    start: { rule: 'IF', field: fields[0] ?? '', value: '', then: '', else: '' },
    fields: [choice('rule', ['Rule', 'Regel'], RULES), choice('field', ['Field', 'Feld'], same(fields), { section: ['Condition', 'Bedingung'] }), text('value', ['is', 'ist gleich']), text('then', ['then insert', 'dann einfügen'], { long: true }), text('else', ['else insert', 'sonst einfügen'], { long: true })],
    done: (values) => sendAll(model, [['mailings.rules', values], PREVIEW]),
  }
}

async function makes(model: Model, id: string, params: Params, part: Words, extension = 'docx'): Promise<string | null> {
  const say = speakerOf(document.documentElement.lang)
  try {
    await model.keep(say(part), extension, await model.session.made(id, params, `made.${extension}`))
    return null
  } catch {
    return say(['That did not work. Please try again.', 'Das hat nicht geklappt. Bitte versuche es noch einmal.'])
  }
}

const FORMATS: Choices = [
  ['docx', ['Document you can go on editing', 'Dokument, das sich weiter bearbeiten lässt']],
  ['pdf', ['PDF to print or send', 'PDF zum Drucken oder Verschicken']],
]

const PASSED_ON: Words = ['The new file has the same password as this document. Whoever opens it needs it.', 'Die neue Datei hat dasselbe Kennwort wie dieses Dokument. Wer sie öffnet, braucht es.']
const NOT_IN_PDF: Words = ['A PDF has none.', 'Eine PDF hat keines.']

const BESIDE: Words = ['The letters become a file of their own beside this document.', 'Die Briefe werden eine eigene Datei neben diesem Dokument.']

const isLocked = ({ session }: Model): boolean => session.lock.get().word !== null
const joined = (...all: readonly Words[]): Words => [all.map(([english]) => english).join(' '), all.map(([, german]) => german).join(' ')]

const mergeFinish: Make = (model) => {
  const { mail } = model.state.status
  if (!mail || mail.records === 0) return NO_LIST
  return {
    words: ['Finish and merge', 'Fertig stellen und zusammenführen'],
    submit: ['Merge', 'Zusammenführen'],
    note: isLocked(model) ? joined(BESIDE, PASSED_ON, NOT_IN_PDF) : BESIDE,
    start: { records: 'all', from: 1, to: mail.records, extension: 'docx' },
    fields: [
      choice('records', ['Recipients', 'Empfänger'], [['all', [`All ${mail.records}`, `Alle ${mail.records}`]], ['current', ['Only the one shown', 'Nur der angezeigte']], ['range', ['From … to …', 'Von … bis …']]]),
      amount('from', ['From', 'Von'], { least: 1, most: mail.records }),
      amount('to', ['To', 'Bis'], { least: 1, most: mail.records }),
      choice('extension', ['As', 'Als'], FORMATS),
    ],
    done: ({ records, from, to, extension }) => makes(model, 'mailings.finish', records === 'range' ? { from: Math.round(Number(from)), to: Math.round(Number(to)) } : { records }, ['letters', 'Briefe'], String(extension)),
  }
}

const mailErrors: Make = async (model) => {
  const found = await model.session.ask<{ ok: boolean; unknownFields: string[]; records: number }>('mailings.checkErrors')
  const missing = found?.unknownFields ?? []
  if (missing.length > 0) return said(['Fields without data', 'Felder ohne Daten'], [`These fields are not in the list: ${missing.join(', ')}`, `Diese Felder gibt es in der Liste nicht: ${missing.join(', ')}`])
  return said(['No mistakes', 'Keine Fehler'], [`Every field is in the list. ${found?.records ?? 0} recipients.`, `Jedes Feld steht in der Liste. ${found?.records ?? 0} Empfänger.`])
}

const SIZES: Choices = [
  ['DL', ['DL, 220 × 110 mm', 'DIN lang, 220 × 110 mm']],
  ['C6', ['C6, 162 × 114 mm', 'C6, 162 × 114 mm']],
  ['C5', ['C5, 229 × 162 mm', 'C5, 229 × 162 mm']],
  ['C4', ['C4, 324 × 229 mm', 'C4, 324 × 229 mm']],
  ['B5', ['B5, 250 × 176 mm', 'B5, 250 × 176 mm']],
  ['#10', ['US no. 10, 9.5 × 4.1 in', 'US Nr. 10, 241 × 105 mm']],
]

const envelopes: Make = (model) => ({
  words: ['Envelope', 'Umschlag'],
  submit: ['Create', 'Erstellen'],
  ...(isLocked(model) ? { note: PASSED_ON } : {}),
  start: { delivery: '', return: '', size: 'DL', add: false },
  fields: [text('delivery', ['Recipient', 'Empfängeradresse'], { long: true }), text('return', ['Sender', 'Absenderadresse'], { long: true }), choice('size', ['Size', 'Format'], SIZES), check('add', ['Put it in front of this document', 'Vor dieses Dokument setzen'])],
  done: (values) => (values.add ? send(model, 'mailings.envelopes', values) : makes(model, 'mailings.envelopes', values, ['envelope', 'Umschlag'])),
})

const SHEETS: Choices = [
  ['a4-3x7', ['A4, 3 × 7', 'A4, 3 × 7']],
  ['a4-2x7', ['A4, 2 × 7', 'A4, 2 × 7']],
  ['a4-3x8', ['A4, 3 × 8', 'A4, 3 × 8']],
  ['a4-2x4', ['A4, 2 × 4', 'A4, 2 × 4']],
  ['letter-3x10', ['Letter, 3 × 10', 'US Letter, 3 × 10']],
  ['letter-2x5', ['Letter, 2 × 5', 'US Letter, 2 × 5']],
]

const labels: Make = (model) => {
  const people = (model.state.status.mail?.records ?? 0) > 0
  return {
    words: ['Labels', 'Etiketten'],
    submit: ['Create', 'Erstellen'],
    ...(isLocked(model) ? { note: PASSED_ON } : {}),
    start: { text: '', product: 'a4-3x7', fromRecipients: people },
    fields: [text('text', ['Text on every label', 'Text auf jedem Etikett'], { long: true }), choice('product', ['Sheet', 'Bogen'], SHEETS), ...(people ? [check('fromRecipients', ['One label for every recipient instead', 'Stattdessen ein Etikett je Empfänger'])] : [])],
    done: ({ text, product, fromRecipients }) => makes(model, 'mailings.labels', { product, ...(fromRecipients ? { fromRecipients, address: labelFields(fieldsOf(model)) } : { text }) }, ['labels', 'Etiketten']),
  }
}

export const mailDialogs: Readonly<Record<string, Make>> = { addressBlock, greeting, mailRule, mergeFinish, mailErrors, envelopes, labels }
