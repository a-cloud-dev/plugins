import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { FIELDS, row, shelf } from './sample.ts'
import { trialsOf, trialText } from './screens/trials.ts'
import { NOTHING, queryOf, usedIn } from './screens/wanted.ts'

const OFFER = { words: 'absender:"Hafenwerk" ', label: 'Hafenwerk', about: 'sender' }

test('several own fields are kept in one line and read again', () => {
  const trials = [{ field: 21, holds: '', least: '1.5', most: '', empty: false }, { field: 22, holds: 'a,b;ü%', least: '', most: '', empty: false }, { field: 23, holds: '', least: '', most: '', empty: true }]
  const own = trialText(trials)

  expect(own).toBe('21,,1.5,,;22,a%2Cb%3B%C3%BC%25,,,;23,,,,empty')
  expect(trialsOf(own)).toEqual(trials)
  expect([trialsOf(null), trialText([])]).toEqual([[], null])
  expect(usedIn({ ...NOTHING, own, sender: 0 })).toBe(4)
  expect(queryOf({ ...NOTHING, sender: 0, part: 0 })).toEqual({ sender: '0' })
})

test('what is typed is looked for and completed', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf(), locale: 'de', visit: ({ path }) => (path === '/suggested' ? { value: [OFFER] } : {}) })
  await page.fire(page.find('Page'), 'searchchange', 'haf')

  expect(page.visits.some(({ path, data }) => path === '/' && data?.words === 'haf')).toBe(true)
  expect(page.visits.find(({ path }) => path === '/suggested')).toMatchObject({ data: { words: 'haf', language: 'de' } })
  expect(page.find('Page').props.search).toMatchObject({ hits: [{ id: 'offer-0', label: 'Hafenwerk', note: 'Absender' }] })
  await page.fire(page.find('Page'), 'command', 'offer-0')
  expect(page.visits.some(({ path, data }) => path === '/' && data?.words === OFFER.words)).toBe(true)
  await page.fire(page.find('Page'), 'command', 'hints')
  expect(page.find('Dialog', 'So suchst du genauer').props.open).toBe(true)
  page.close()
})

test('a second own field narrows further and can be empty', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ fields: FIELDS, wanted: { ...NOTHING, own: '21,,1.5,,' } }), locale: 'en' })
  const second = page.all('Select').find(({ props }) => props.label === 'Field of your own' && props.value === '')
  if (!second) throw new Error('no second field')
  await page.fire(second, 'change', '22')
  expect(page.visits.at(-1)).toMatchObject({ data: { own: '21,,1.5,,;22,,,,' } })
  await page.fire(page.find('Checkbox', 'Is empty'), 'change', true)
  expect(page.visits.at(-1)).toMatchObject({ data: { own: '21,,,,empty' } })
  await page.fire(page.find('Select', 'Sender'), 'change', '0')

  expect(page.visits.at(-1)).toMatchObject({ data: { sender: '0' } })
  page.close()
})

test('similar documents are shown beside one and opened', async () => {
  const near = { field: 0, id: 2, name: 'Letter 2.pdf', date: '2026-03-01', sender: 3, named: null }
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [row(1), row(2)], wanted: { ...NOTHING, one: 1 } }), locale: 'en', visit: ({ path }) => (path === '/documents/1/alike' ? { value: [near] } : {}) })
  await page.fire(page.find('Button', 'Similar documents'), 'press', null)
  const list = page.find('List', 'Similar documents')
  expect(list).toBeTruthy()
  await page.fire(page.all('ListItem').find(({ props }) => String(props.description).startsWith('Letter 2.pdf ·')) ?? list, 'press', null)

  expect(page.visits.at(-1)).toMatchObject({ path: '/', data: { one: '2' } })
  page.close()
})

test('nothing found explains how to search', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [], total: 0, cut: true, wanted: { ...NOTHING, words: 'x' } }), locale: 'en' })
  await page.fire(page.find('Button', 'How to search more precisely'), 'press', null)

  expect(page.all('Dialog').some(({ props }) => props.open === true && props.title === 'How to search more precisely')).toBe(true)
  expect(page.all('Callout')).toHaveLength(1)
  page.close()
})
