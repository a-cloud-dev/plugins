import type { Params } from '../../core/session.ts'

export type Step = readonly [string, Params]

const KNOWN = {
  title: ['anrede', 'titel', 'title', 'salutation', 'courtesytitle'],
  first: ['vorname', 'firstname', 'first', 'givenname'],
  last: ['nachname', 'name', 'familienname', 'lastname', 'last', 'surname'],
  company: ['firma', 'unternehmen', 'organisation', 'company', 'organization'],
  street: ['strasse', 'straße', 'adresse', 'anschrift', 'street', 'address', 'address1', 'addressline1'],
  code: ['plz', 'postleitzahl', 'postalcode', 'zip', 'zipcode', 'postcode'],
  town: ['ort', 'stadt', 'wohnort', 'city', 'town'],
  country: ['land', 'country'],
} as const

export type Part = keyof typeof KNOWN

const plain = (name: string): string => name.toLowerCase().replace(/[\s_.-]/g, '')

export const guessed = (fields: readonly string[], part: Part): string => {
  const known: readonly string[] = KNOWN[part]
  return known.map((name) => fields.find((field) => plain(field) === name)).find(Boolean) ?? ''
}

const codeFirst = (code: string): boolean => /^(plz|postleitzahl)$/i.test(code.trim())

export const townOf = (code: string): readonly Part[] => (codeFirst(code) ? ['code', 'town'] : ['town', 'code'])

export function labelFields(fields: readonly string[]): Record<string, string[]> {
  const of = (...parts: readonly Part[]) => parts.map((part) => guessed(fields, part)).filter(Boolean)
  return { Title: of('title'), FirstName: of('first'), LastName: of('last'), Company: of('company'), Address: of('street'), City: of(...townOf(guessed(fields, 'code'))), Country: of('country') }
}

const field = (name: string): Step => ['mailings.insertField', { field: name }]
const text = (value: string): Step => ['text.insert', { text: value }]
const between = (lists: readonly (readonly Step[])[], step: Step): Step[] => lists.filter((list) => list.length > 0).flatMap((list, at) => (at ? [step, ...list] : list))

const spaced = (name: string): Step => ['mailings.rules', { rule: 'IF', field: name, value: '', then: '', else: ' ' }]

export function addressSteps(chosen: Readonly<Partial<Record<Part, string>>>): Step[] {
  const line = (parts: readonly Part[]): Step[] =>
    between(
      parts.map((part) => (chosen[part] ? [field(chosen[part])] : [])),
      text(' '),
    )
  const names = [...(chosen.title ? [field(chosen.title), spaced(chosen.title)] : []), ...line(['first', 'last'])]
  return between([line(['company']), names, line(['street']), line(townOf(chosen.code ?? '')), line(['country'])], ['text.lineBreak', {}])
}

type Greeting = { form: string; title: string; first: string; last: string }

const when = (name: string, value: string, then: string): Step => ['mailings.rules', { rule: 'IF', field: name, value, then, else: '' }]

export function greetingSteps({ form, title, first, last }: Greeting): Step[] {
  const names = between([first ? [field(first)] : [], last ? [field(last)] : []], text(' '))
  if (form === 'formal') return [when(title, 'Frau', 'Sehr geehrte Frau '), when(title, 'Herr', 'Sehr geehrter Herr '), when(title, '', 'Guten Tag '), ...(last ? [field(last)] : []), text(',')]
  const start = { day: 'Guten Tag ', hello: 'Hallo ', dear: 'Dear ' }[form] ?? 'Guten Tag '
  return [text(start), ...(form === 'hello' && first ? [field(first)] : names), text(',')]
}
