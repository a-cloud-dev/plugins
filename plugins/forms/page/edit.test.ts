import { openPage, type Reply, type Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { BLANK, type Item } from './shared/types.ts'

const items: Item[] = [
  { ...BLANK, id: 'name', title: 'Your name' },
  { ...BLANK, id: 'day', kind: 'one', title: 'Which day?', options: [{ id: 'fr', text: 'Friday', places: null, goto: '' }] },
]
const head = { title: 'Harbour festival', intro: '', colour: '', picture: null, position: 50, logo: null }
const rules = { names: true, once: false, change: false, from: null, until: null, most: null, closed: '', thanks: '', progress: true, quiz: false, marks_now: false, approval: false }
const frame = { id: 7, title: 'Harbour festival', state: 'draft', edit: true, share: true, answers: true, owner: true }

const open = (part: object = {}, visit = (_: Visit): Reply => ({ value: { rev: 2 } })) =>
  openPage({ view: 'Edit', data: { frame: { ...frame, ...part }, sheets: { rev: 1, head, items }, rules, brand: null, brands: [] }, visit })

const pause = () => new Promise((done) => setTimeout(done, 900))

test('a question that was taken away comes back with one press', async () => {
  const shown = await open()
  await shown.fire(shown.find('ListItem', 'Your name'), 'action', 'delete')
  expect(shown.all('ListItem').map(({ props }) => props.title)).toEqual(['Which day?'])
  await pause()
  await shown.fire(shown.find('Toast'), 'action', null)
  await pause()
  expect(shown.all('ListItem')).toHaveLength(2)
  const saved = shown.visits.filter(({ method }) => method === 'put')
  expect(saved.map(({ data }) => [data?.gone, data?.order])).toEqual([[['name'], null], [[], ['name', 'day']]])
  shown.close()
})

test('only what changed is saved, by itself', async () => {
  const shown = await open()
  await shown.fire(shown.find('List', 'Questions'), 'move', { items: ['day'], list: 'questions', before: 'name' })
  await pause()
  const saved = shown.visits.filter(({ method }) => method === 'put')
  expect(saved).toHaveLength(1)
  expect(saved[0]).toMatchObject({ path: '/forms/7/paper', data: { head: null, put: [], gone: [], order: ['day', 'name'] } })
  shown.close()
})

test('who may only look finds nothing to change', async () => {
  const shown = await open({ edit: false, answers: false })
  expect(shown.all('ListItem').flatMap(({ props }) => props.actions)).toEqual([])
  expect(shown.all('TextField')).toHaveLength(0)
  shown.close()
})
