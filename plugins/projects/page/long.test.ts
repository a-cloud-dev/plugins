import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { short } from './fitting.tsx'
import { board, config, frame, issue, project, setup } from './samples.ts'

const long = (letters: number) => 'Harbour'.repeat(200).slice(0, letters)
const text = (value: string) => ({ name: 'Remark', kind: 'text', value })
const more = { components: Array.from({ length: 5 }, () => long(60)), versions: [], sprint: null, reporter: null, own: [text(long(2000)), { name: 'Berth', kind: 'choices', value: [long(200)] }] }
const wide = { ...issue(1, 10, 'maya'), summary: long(255), more }

test('the longest title, tag and text of an issue are shortened in the list and do not stop the page', async () => {
  const found = { q: '', offset: 0, error: null, exported: '', page: { issues: [wide], total: 1 } }
  const columns = ['key', 'components', 'own:Remark', 'own:Berth']
  const page = await openPage({ view: 'ProjectIssues', data: { frame, project, config, people: [], found, panel: null }, remembered: { 'list.columns': columns.join(',') } })

  const [first] = page.all('Table')[0]!.props.rows
  expect(JSON.stringify(first)).toContain('WEB-1  HarbourHarbour')
  expect(JSON.stringify(first)).toContain('…')
  page.close()
})

test('a card with many long components stays on the board', async () => {
  const shown = { ...setup, settings: { ...setup.settings, cardFields: ['components'] } }
  const page = await openPage({ view: 'ProjectBoard', data: { ...board, board: { ...board.board, setup: shown, issues: [wide] } } })

  expect(page.all('Board')[0]!.props.cards).toHaveLength(1)
  page.close()
})

test('a release with a long title of a link and people who declined stays in the list', async () => {
  const people = [1, 2].map((id) => ({ id: String(id), name: long(80), state: 'declined' }))
  const links = [{ id: 1, title: long(200), url: 'https://example.org/' }]
  const release = { id: 1, name: long(60), description: long(2000), releaseDate: null, startDate: null, released: false, archived: false, total: 0, done: 0, open: 0, driver: long(80), driverId: 'maya', approvers: people, links }
  const page = await openPage({ view: 'ProjectReleases', data: { frame, project, config, releases: [release], people: [] } })

  expect(page.all('ListItem').some((row) => row.props.title === long(60))).toBe(true)
  page.close()
})

test('shortening never cuts a sign in two', () => {
  expect(short('ab', 2)).toBe('ab')
  expect(short('ab\u{1F6A2}cd', 4)).toBe('ab…')
})
