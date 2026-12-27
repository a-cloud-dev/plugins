import { expect, test } from 'vitest'
import { addressSteps, greetingSteps, guessed, labelFields, type Step } from './fields.ts'

const read = (steps: readonly Step[]): string =>
  steps
    .map(([id, params]) => {
      if (id === 'mailings.insertField') return `«${String(params.field)}»`
      if (id === 'mailings.rules') return `{${String(params.field)}=${String(params.value)}:${String(params.then)}}`
      return id === 'text.lineBreak' ? '\n' : String(params.text)
    })
    .join('')

test('fields are found by their German and English names', () => {
  const fields = ['Anrede', 'Vor-Name', 'Nachname', 'Straße', 'PLZ', 'City']
  expect(guessed(fields, 'first')).toBe('Vor-Name')
  expect(guessed(fields, 'town')).toBe('City')
  expect(guessed(fields, 'company')).toBe('')
})

test('an address leaves out the lines without a field', () => {
  expect(read(addressSteps({ first: 'Vorname', last: 'Nachname', street: 'Straße', code: 'PLZ', town: 'Ort' }))).toBe('«Vorname» «Nachname»\n«Straße»\n«PLZ» «Ort»')
  expect(read(addressSteps({ code: 'ZIP', town: 'City' }))).toBe('«City» «ZIP»')
  expect(read(addressSteps({ title: 'Anrede', last: 'Name' }))).toBe('«Anrede»{Anrede=:}«Name»')
  expect(addressSteps({})).toEqual([])
})

test('a greeting follows the form of address in the list', () => {
  const names = { title: 'Anrede', first: 'Vorname', last: 'Nachname' }
  expect(read(greetingSteps({ form: 'day', ...names }))).toBe('Guten Tag «Vorname» «Nachname»,')
  expect(read(greetingSteps({ form: 'hello', ...names }))).toBe('Hallo «Vorname»,')
  expect(read(greetingSteps({ form: 'formal', ...names }))).toBe('{Anrede=Frau:Sehr geehrte Frau }{Anrede=Herr:Sehr geehrter Herr }{Anrede=:Guten Tag }«Nachname»,')
})

test('labels take the fields of the list', () => {
  expect(labelFields(['Name', 'PLZ', 'Stadt'])).toMatchObject({ LastName: ['Name'], City: ['PLZ', 'Stadt'], Company: [] })
})
