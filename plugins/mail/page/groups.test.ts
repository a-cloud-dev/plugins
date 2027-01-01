import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test, vi } from 'vitest'
import { lena, mail, tom } from './testkit.ts'

const drafts: Reply = { value: { draft: '3', line: 'l', files: [], split: false, lost: [] } }
type Page = Awaited<ReturnType<typeof mail>>
const chosen = (page: Page, label: string) => page.find('PeopleField', label).props.value.map((one) => one.id)

test('a group is chosen like a person and becomes its people', async () => {
  const answer = ({ path }: Visit): Reply => {
    if (path === '/drafts') return drafts
    if (path.startsWith('/suggest/group')) return { value: [tom, lena] }
    return path.startsWith('/suggest') ? { value: [{ name: 'Rowing', address: '', group: { id: '7', count: 2 } }] } : {}
  }
  const page = await mail({ compose: 'new' }, answer)
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: lena.address, title: lena.name, description: lena.address }])
  await page.fire(page.find('PeopleField', 'To'), 'search', 'row')
  const [group] = page.find('PeopleField', 'To').props.found?.people ?? []
  expect(group).toMatchObject({ title: 'Rowing', description: 'Group, 2 people' })
  if (group) await page.fire(page.find('PeopleField', 'To'), 'change', [...page.find('PeopleField', 'To').props.value, group])
  expect(chosen(page, 'To')).toEqual([lena.address, tom.address])
})

test('a group that cannot be read leaves the people as they are and says so', async () => {
  const answer = ({ path }: Visit): Reply => {
    if (path === '/drafts') return drafts
    if (path.startsWith('/suggest/group')) return { errors: { visit: 'gone' } }
    return path.startsWith('/suggest') ? { value: [{ name: 'Rowing', address: '', group: { id: '7', count: 2 } }] } : {}
  }
  const page = await mail({ compose: 'new' }, answer)
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ id: lena.address, title: lena.name, description: lena.address }])
  await page.fire(page.find('PeopleField', 'To'), 'search', 'row')
  await page.fire(page.find('PeopleField', 'To'), 'change', [...page.find('PeopleField', 'To').props.value, { id: 'group:7', title: 'Rowing' }])
  expect(chosen(page, 'To')).toEqual([lena.address])
  expect(page.find('PeopleField', 'To').props.error).toBe('That did not work. Please try again.')
})

test('an address that only looks like a group stays an address', async () => {
  const odd = { id: 'group:7@example.net', title: 'group:7@example.net' }
  const page = await mail({ compose: 'new' }, ({ path }) => (path === '/drafts' ? drafts : {}))
  await page.fire(page.find('PeopleField', 'To'), 'change', [{ ...odd, typed: true }])
  await page.fire(page.find('PeopleField', 'To'), 'change', [...page.find('PeopleField', 'To').props.value, { id: lena.address, title: lena.name }])
  expect(chosen(page, 'To')).toEqual([odd.id, lena.address])
  expect(page.visits.some(({ path }) => path.startsWith('/suggest/group'))).toBe(false)
})

test('a person whose address looks like a group is chosen as a person', async () => {
  const odd = { name: 'Odd', address: 'group:7@example.net' }
  const page = await mail({ compose: 'new' }, ({ path }) => (path === '/drafts' ? drafts : path.startsWith('/suggest?') ? { value: [odd] } : {}))
  await page.fire(page.find('PeopleField', 'To'), 'search', 'odd')
  const [person] = page.find('PeopleField', 'To').props.found?.people ?? []
  if (person) await page.fire(page.find('PeopleField', 'To'), 'change', [person])
  expect(chosen(page, 'To')).toEqual([odd.address])
  expect(page.visits.some(({ path }) => path.startsWith('/suggest/group'))).toBe(false)
})

test('Send waits while the people of a group are read', async () => {
  const presses: Promise<void>[] = []
  let shown: object | undefined
  const answer = ({ path }: Visit): Reply => {
    if (path === '/send') return { value: { submission: '1', undo_seconds: 10, send_at: '2026-12-23T08:00:00Z', scheduled: false } }
    if (path === '/drafts') return drafts
    if (!path.startsWith('/suggest')) return {}
    if (!path.startsWith('/suggest/group')) return { value: [{ name: 'Rowing', address: '', group: { id: '7', count: 2 } }] }
    shown = page.find('PeopleField', 'To').props.value.at(-1)
    presses.push(page.press(page.find('Button', 'Send')))
    return { value: [tom] }
  }
  const page = await mail({ compose: lena.address }, answer)
  await page.fire(page.find('TextField', 'Subject'), 'change', 'Rowing')
  await page.fire(page.find('PeopleField', 'To'), 'search', 'row')
  const [group] = page.find('PeopleField', 'To').props.found?.people ?? []
  if (group) void page.fire(page.find('PeopleField', 'To'), 'change', [...page.find('PeopleField', 'To').props.value, group])
  await vi.waitFor(() => expect(presses).toHaveLength(1))
  await presses[0]
  expect(shown).toMatchObject({ title: 'Rowing', description: 'Its people are being added' })
  expect(page.visits.filter(({ path }) => path === '/send')).toHaveLength(0)
  expect(chosen(page, 'To')).toEqual([lena.address, tom.address])
  await page.press(page.find('Button', 'Send'))
  expect(page.visits.filter(({ path }) => path === '/send').map(({ data }) => data?.to)).toEqual([[{ name: '', address: lena.address }, tom]])
})
