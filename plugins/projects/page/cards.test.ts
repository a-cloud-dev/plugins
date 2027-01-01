import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { cardOf } from './board-model.ts'
import './index.tsx'
import { DAY_SECONDS, localDay } from './model.ts'
import { board, choices, config, issue, project } from './samples.ts'

const inDays = (days: number) => localDay(Date.now() / 1000 + days * DAY_SECONDS)
const look = { types: config.types, t: (key: string) => (key === 'prj.locale' ? 'en' : key), fields: ['priority', 'due'] }
const row = { ...issue(1, 10, 'Maya'), reporterId: null }
const kindsOf = (changes: object) => cardOf(look, { ...row, ...changes }).marks.map(({ kind }) => kind)
const setup = { ...board.board.setup, kind: 'scrum' }
const open = (changes: object, role = 3) => openPage({ view: 'ProjectBoard', data: { ...board, project: { ...project, role }, board: { ...board.board, issues: [{ ...row, points: 5 }], setup: { ...setup, ...changes } } }, visit: () => ({}) })

test('the title of a card comes first, below it only the type, the key and the face', () => {
  const card = cardOf(look, { ...row, labels: ['harbour'], parentId: 4, parentKey: 'WEB-4', parentSummary: 'Launch' })
  expect(card).not.toHaveProperty('leading')
  expect(card).not.toHaveProperty('trailing')
  expect(card.marks).toMatchObject([{ kind: 'icon' }, { kind: 'text', text: 'WEB-1' }, { kind: 'avatar', name: 'Maya', end: true }])
  expect(kindsOf({ assigneeId: null, assigneeName: null })).toEqual(['icon', 'text'])
})

test('a card names only a high priority and a date that is near or over', () => {
  const plain = kindsOf({}).length
  expect([1, 2, 3, 4, 5].map((priority) => kindsOf({ priority }).length - plain)).toEqual([0, 0, 0, 1, 1])
  expect([-3, 0, 7, 8].map((days) => kindsOf({ dueDate: inDays(days) }).length - plain)).toEqual([1, 1, 1, 0])
  expect(kindsOf({ dueDate: inDays(-3), resolved: true })).toHaveLength(plain)
})

test('points stand only on a board with sprints', async () => {
  const labels = async (kind: string) => {
    const page = await open({ kind })
    const shown = page.find('Board').props
    page.close()
    return JSON.stringify([shown.cards[0]?.marks, shown.columns[0]?.title])
  }
  expect(await labels('scrum')).toMatch(/"label":"5".*5 points/)
  expect(await labels('kanban')).not.toMatch(/"label":"5"|points/)
})

test('the menu of the board switches what else a card shows, for whoever may change the board', async () => {
  const page = await open({ settings: { ...setup.settings, cardFields: ['priority', 'labels'] } })
  const menu = page.find('Menu', 'Board actions')
  expect(choices(menu.props.items).filter(({ id }) => id.startsWith('card:')).map(({ id, checked }) => [id, checked])).toEqual([['card:parent', false], ['card:labels', true], ['card:age', false]])
  await page.fire(menu, 'choose', 'card:age')
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/WEB/boards/5', data: { board: { name: 'Website', settings: { cardFields: ['priority', 'labels', 'age'] } }, back: '/WEB/board' } })
  page.close()

  const other = await open({}, 2)
  expect(other.all('Menu').flatMap((node) => node.props.items).filter(({ id }) => id.startsWith('card:'))).toEqual([])
  other.close()
})
