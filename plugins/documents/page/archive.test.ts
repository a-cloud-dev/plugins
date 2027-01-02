import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { row, shelf } from './sample.ts'
import { checked, sheetsOf, startOf, written } from './screens/numbers.ts'
import { NOTHING } from './screens/wanted.ts'

const ARCHIVE = { prefix: 'ASN', last: 12, printed: 189 }
const one = (archived: { number: number | null; label: number | null }) => shelf({ rows: [row(1, { archived })], archive: ARCHIVE, wanted: { ...NOTHING, one: 1 } })

test('labels go on after the last printed one and may start in the middle of a sheet', () => {
  const start = startOf(ARCHIVE)
  const [first, second] = sheetsOf('ASN', { format: 'large', first: '30', sheets: '2', place: '23' })

  expect(start).toEqual({ format: 'small', first: '190', sheets: '1', place: '1' })
  expect(sheetsOf('ASN', start)[0]).toHaveLength(189)
  expect(first).toEqual(['ASN00030', 'ASN00031'])
  expect([second?.length, second?.[0], second?.at(-1)]).toEqual([24, 'ASN00032', 'ASN00055'])
  expect(checked({ ...start, first: '30', format: 'large', sheets: '2', place: '23' }).last).toBe(55)
  expect(written('ORDNER', 1234567)).toBe('ORDNER1234567')
  for (const wrong of [{ first: '0' }, { first: '1.5' }, { first: '999999999' }, { sheets: '11' }, { sheets: '' }, { place: '190' }]) expect(sheetsOf('ASN', { ...start, ...wrong })).toEqual([])
})

test('nothing of it is seen before it is switched on', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [row(1)], wanted: { ...NOTHING, one: 1 } }), locale: 'en' })
  expect(() => page.find('TextField', 'Archive number')).toThrow()
  await page.fire(page.find('NavAction', 'Add'), 'choose', 'archive')
  const dialog = () => page.find('Dialog', 'Archive numbers')
  await page.fire(page.find('TextField', 'Letters before the number'), 'change', 'a1')
  expect(dialog().props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('TextField', 'Letters before the number'), 'change', 'asn')
  await page.fire(dialog(), 'confirm', null)

  expect(page.visits.find(({ path }) => path === '/archive')).toMatchObject({ method: 'put', data: { on: true, prefix: 'ASN', printed: null } })
  page.close()
})

test('a number is typed, given and taken over from the paper', async () => {
  const visit = ({ path }: { path: string }) => (path.endsWith('/archived') ? { value: 'taken' } : {})
  const sent = (page: { visits: readonly { path: string; data?: unknown }[] }) => page.visits.filter(({ path }) => path === '/documents/1/archived').map(({ data }) => data)
  const empty = await openPage({ view: 'Shelf', data: one({ number: null, label: null }), locale: 'en', visit })
  await empty.fire(empty.find('Button', 'Give the next number'), 'press', null)
  await empty.fire(empty.find('TextField', 'Archive number'), 'commit', '7')
  expect(sent(empty)).toEqual([{ text: null }, { text: '7' }])
  expect(empty.find('TextField', 'Archive number').props.error).toBe('Another document already has this number.')
  empty.close()

  const labelled = await openPage({ view: 'Shelf', data: one({ number: 3, label: 12 }), locale: 'en', visit })
  expect(labelled.find('TextField', 'Archive number').props.value).toBe('ASN00003')
  await labelled.fire(labelled.find('Button', 'Use it'), 'press', null)
  expect(sent(labelled)).toEqual([{ text: '12' }])
  labelled.close()
})

test('printing remembers the last label', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ archive: ARCHIVE }), locale: 'en' })
  await page.fire(page.find('NavAction', 'Add'), 'choose', 'archive')
  await page.fire(page.find('Button', 'Print labels'), 'press', null)
  await page.fire(page.find('TextField', 'Sheets'), 'change', '2')
  await page.fire(page.find('Button', 'Print'), 'press', null)

  expect(page.visits.find(({ path }) => path === '/archive')).toMatchObject({ data: { on: true, prefix: 'ASN', printed: 567 } })
  page.close()
})
