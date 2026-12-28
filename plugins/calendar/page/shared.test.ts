import { expect, test } from 'vitest'
import type { CalendarShare } from '@/host/api'
import { open } from './opened.ts'

const oskar: CalendarShare = { id: '1', party: '3', kind: 'user', name: 'Oskar Penhale', role: 'view' }
const crew: CalendarShare = { id: '2', party: '9', kind: 'group', name: 'Boat crew', role: 'edit' }
const everyone: CalendarShare = { id: '3', party: '', kind: 'everyone', name: '', role: 'busy' }

async function sharing(shares: CalendarShare[] | (() => CalendarShare[]), refuses = false) {
  const page = await open(({ method, path }) => {
    if (path.startsWith('/people')) return { value: [{ kind: 'user', id: '3', name: 'Oskar Penhale', address: 'oskar' }, { kind: 'group', id: '9', name: 'Boat crew', address: '' }] }
    if (path.includes('/shares')) return refuses && method !== 'get' ? { status: 500, value: null } : { value: typeof shares === 'function' ? shares() : shares }
    return { value: { events: [], next: null } }
  })
  await page.fire(page.find('NavItem', 'Work'), 'choose', 'share')
  const sent = () => page.visits.filter(({ method, path }) => method !== 'get' && path.includes('/shares')).map(({ method, path, data }) => ({ method, path, data }))
  return { page, sent }
}

test('everybody who has access stands in the list of the kit, everyone here has a switch of its own', async () => {
  const { page } = await sharing([oskar, crew, everyone])
  const { entries, owner, roles } = page.find('Access').props
  expect(entries).toEqual([{ id: 'user:3', title: 'Oskar Penhale', role: 'view' }, { id: 'group:9', title: 'Boat crew', role: 'edit', group: true }])
  expect(owner?.title).toBe('Mara')
  expect(roles?.[0]?.value).toBe('view')
  expect(page.find('Switch').props.checked).toBe(true)
  expect(page.find('Select', 'Permission of Everyone here').props.options.map(({ value }) => value)).toEqual(['view', 'busy', 'edit'])
})

test('somebody is found, added with a role, changed and removed', async () => {
  const { page, sent } = await sharing([oskar])
  await page.fire(page.find('Access'), 'search', 'boat')
  expect(page.find('Access').props.found?.people.map(({ id }) => id)).toEqual(['user:3', 'group:9'])
  await page.fire(page.find('Access'), 'add', { id: 'group:9', role: 'edit' })
  await page.fire(page.find('Access'), 'role', { id: 'user:3', role: 'manage' })
  await page.fire(page.find('Access'), 'remove', 'user:3')
  expect(sent()).toEqual([
    { method: 'put', path: '/calendars/work/shares', data: { id: '9', kind: 'group', role: 'edit' } },
    { method: 'put', path: '/calendars/work/shares', data: { id: '3', kind: 'user', role: 'manage' } },
    { method: 'delete', path: '/calendars/work/shares/1', data: {} },
  ])
})

test('what the server refuses is said, and the list stays as it was', async () => {
  const { page } = await sharing([oskar], true)
  await page.fire(page.find('Access'), 'role', { id: 'user:3', role: 'edit' })
  expect(page.find('Access').props.entries[0]?.role).toBe('view')
  expect(page.find('Toast').props.message).toContain('That did not work.')
})

test('everyone here is let in to see free or busy only, and shut out again', async () => {
  let shares: CalendarShare[] = [oskar]
  const { page, sent } = await sharing(() => shares)
  expect(page.find('Switch').props.checked).toBe(false)

  shares = [oskar, everyone]
  await page.fire(page.find('Switch'), 'change', true)
  expect(page.find('Switch').props.checked).toBe(true)
  expect(page.find('Select', 'Permission of Everyone here').props.value).toBe('busy')
  expect(page.find('Access').props.entries.map(({ id }) => id)).toEqual(['user:3'])

  shares = [oskar]
  await page.fire(page.find('Switch'), 'change', false)
  expect(page.find('Switch').props.checked).toBe(false)
  expect(page.all('Select').filter(({ props }) => props.label === 'Permission of Everyone here')).toEqual([])
  expect(sent()).toEqual([
    { method: 'put', path: '/calendars/work/shares', data: { id: '', kind: 'everyone', role: 'busy' } },
    { method: 'delete', path: '/calendars/work/shares/3', data: {} },
  ])
})
