import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { choices, config, frame, project } from './samples.ts'

type Page = Awaited<ReturnType<typeof openPage>>

const none = { assigned: [], recent: [], due: [], approvals: [], waiting: [] }
const overview = { labels: [], components: [], cells: [], epics: [], changes: [] }
const summary = { view: 'ProjectSummary', data: { frame, project, config, overview } }
const pages: Parameters<typeof openPage>[0][] = [
  { view: 'YourWork', data: { frame, work: none, names: {} } },
  { view: 'Directory', data: { frame, found: [project], forms: [], q: '', archived: false } },
  { view: 'Dashboard', data: { frame, dashboards: [], gadgets: [], chosen: null, names: {}, canEdit: true } },
  summary,
]

function inBar(page: Page) {
  const head = page.all('AppHeader')[0]
  const buttons = [...page.all('Button'), ...page.all('IconButton'), ...page.all('Menu')]
  return buttons.filter((button) => head?.children.includes(button.id)).map((button) => button.type)
}

test('on a phone no page puts a button in the place of the bell, the apps and the account', async () => {
  for (const { view, data } of pages) {
    const page = await openPage({ view, data, narrow: true })
    expect([view, inBar(page)]).toEqual([view, []])
    page.close()
  }
})

test('your work has no bell of its own, the choice of notifications stands in the menu', async () => {
  const page = await openPage({ view: 'YourWork', data: { frame, work: none, names: {} } })
  expect(page.all('IconButton').filter((button) => button.props.icon === 'bell')).toEqual([])
  await page.fire(page.find('Menu', 'More'), 'choose', 'notices')
  expect(page.all('Dialog').some((dialog) => dialog.props.open && dialog.props.title === 'Notifications')).toBe(true)
  page.close()
})

test('on a phone the menu of the views names the open one and holds the star', async () => {
  const page = await openPage({ ...summary, narrow: true })
  expect(page.all('IconButton').filter((button) => button.props.icon === 'star')).toEqual([])
  const views = page.find('Menu', 'Summary')
  expect(choices(views.props.items).filter((item) => item.checked).map((item) => item.id)).toEqual(['summary'])
  expect(views.props.items.at(-1)).toMatchObject({ id: 'star', label: 'Star project', separator: true })
  await page.fire(views, 'choose', 'star')
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/projects/WEB/star', data: { starred: true } })
  await page.fire(views, 'choose', 'issues')
  expect(page.visits.at(-1)?.path).toBe('/WEB/issues')
  page.close()
})
