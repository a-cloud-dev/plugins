import { expect, test } from 'vitest'
import { hindrancesOf, reasonsOf } from '../pdf/archive.ts'

test('what hinders an archive file is told once, with the fonts by name', () => {
  const left = hindrancesOf(new Error('archive: [{"clause":"6.2.11.4","page":null,"name":"Helvetica"},{"clause":"6.2.11.4","page":null,"name":"Times-Roman"},{"clause":"6.8","page":null,"name":null},{"clause":"6.1.13","page":2,"name":null}]'))

  expect(reasonsOf(left ?? []).map(({ words, names }) => [words[0], names])).toEqual([
    ['A font is missing in the file', ['Helvetica', 'Times-Roman']],
    ['Attached files. Remove them first', []],
    ['Something in the file does not follow the standard', ['ISO 19005-2, 6.1.13']],
  ])
})

test('another failure is not taken for a hindrance', () => {
  expect([hindrancesOf(new Error('signed: no')), hindrancesOf('archive: {'), hindrancesOf('archive: 3')]).toEqual([null, null, null])
})
