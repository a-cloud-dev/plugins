import { openPage, type Reply } from '@a-cloud/ui/testing'
import { afterEach, expect, test, vi } from 'vitest'
import './index.tsx'
import { config, frame, OWN, project } from './samples.ts'

const SLOW = 'slow'
const LATE_FAULT = 'failed 503'
const ada = { id: 'ada', name: 'Ada' }
const slow = { id: 'slow', name: 'Too late' }

function holdSlowAnswers() {
  const send = MessagePort.prototype.postMessage
  const held: (() => void)[] = []
  vi.spyOn(MessagePort.prototype, 'postMessage').mockImplementation(function (this: MessagePort, message: unknown) {
    const pass = () => send.call(this, message)
    if (typeof message === 'object' && [slow.name, LATE_FAULT].some((word) => JSON.stringify(message).includes(word))) held.push(pass)
    else pass()
  })
  return () => {
    expect(held).toHaveLength(1)
    held.splice(0).forEach((pass) => pass())
  }
}

const answer = ({ path }: { path: string }): Reply => {
  if (!path.includes('/candidates')) return { value: [] }
  return { value: { people: [path.endsWith(`=${SLOW}`) ? slow : ada], groups: [] } }
}

afterEach(() => vi.restoreAllMocks())

const settings = { frame, project, config, boards: [], rules: [], runs: [], forms: [], shared: OWN, days_off: { weekdays: [], dates: [] }, drawing: {}, sources: [], servers: [], people: [] }
const filter = { id: 7, name: 'Mine', query: 'x', ownerName: 'Maya', mine: true, days: [] }

async function openFilter(visit: (asked: { method: string; path: string }) => Reply) {
  const found = { q: 'x', offset: 0, page: { issues: [], total: 0 }, error: null, exported: '' }
  const page = await openPage({ view: 'ProjectIssues', data: { frame: { ...frame, filters: [filter] }, project, config, people: [], found, panel: null }, visit })
  const menu = page.all('Menu').find((node) => node.props.items.some(({ id }) => id === 'share'))
  await page.fire(menu!, 'choose', 'share')
  return page
}

async function searched(page: Awaited<ReturnType<typeof openPage>>, release: () => void) {
  const look = () => page.find('Access').props.found?.people.map(({ title }) => title)
  const type = (words: string) => page.fire(page.find('Access'), 'search', words)
  await type(SLOW)
  await type('ada')
  expect(look()).toEqual(['Ada'])
  release()
  await page.resize(false)
  expect(look()).toEqual(['Ada'])
}

test('a late answer does not replace a newer one while a member is looked for', async () => {
  const release = holdSlowAnswers()
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: answer })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'members')
  await searched(page, release)
  page.close()
})

test('a late answer does not replace a newer one while a filter is shared', async () => {
  const release = holdSlowAnswers()
  const page = await openFilter(answer)
  await searched(page, release)
  page.close()
})

test('a new person is a member unless another role was chosen', async () => {
  const page = await openPage({ view: 'ProjectSettings', data: settings, visit: answer })
  await page.fire(page.find('Tabs', 'Settings'), 'change', 'members')
  expect(page.find('Access').props.roles?.[0]?.value).toBe('member')
  await page.fire(page.find('Access'), 'add', { id: 'group:crew', role: 'member' })
  expect(page.visits.at(-1)).toMatchObject({ method: 'put', path: '/WEB/members', data: { member: { groupId: 'crew', role: 'member' } } })
  page.close()
})

test('a share that could not be taken back stays in the list', async () => {
  const share = { id: 3, userId: 'ada', groupId: null, everyone: false, name: 'Ada' }
  const page = await openFilter(({ method }) => (method === 'delete' ? { errors: { visit: 'failed 500' } } : { value: [share] }))
  await page.fire(page.find('Access'), 'remove', 'user:ada')
  expect(page.find('Access').props.entries).toMatchObject([{ title: 'Ada' }])
  expect(page.all('Callout')).toHaveLength(1)
  page.close()
})

test('a late answer that failed says nothing over the newest one', async () => {
  const release = holdSlowAnswers()
  const page = await openFilter((asked) => (asked.path.endsWith(`=${SLOW}`) ? { errors: { visit: LATE_FAULT } } : answer(asked)))
  await searched(page, release)
  expect(page.all('Callout')).toHaveLength(0)
  page.close()
})
