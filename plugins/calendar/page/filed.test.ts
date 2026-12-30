import type { Reply, Visit } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { makeEvent } from '@/engine/build'
import { nothing, open, today } from './opened.ts'

const linked = { '/f/7': { href: '/f/7', title: 'Old name.pdf', kind: 'other' as const }, 'urn:uuid:00000000-0000-4000-8000-000000000000': { href: 'urn:uuid:00000000-0000-4000-8000-000000000000', title: 'copy.txt', kind: 'other' as const } }
const event = { ...makeEvent('row', { title: 'Rowing', start: `${today()}T12:00:00`, duration: 'PT1H', timeZone: 'UTC', links: linked }), calendarId: 'work' }

const answered = (visit: Visit): Reply => {
  if (visit.path === '/files/rows') return { value: [{ id: '7', name: 'Plan.pdf', version: '3' }] }
  if (visit.path === '/settings') return { value: visit.data }
  return nothing(visit)
}

const opened = async () => {
  const page = await open(answered, true, { events: [event] })
  await page.fire(page.find('Calendar'), 'open', page.find('Calendar').props.entries[0]?.id ?? '')
  return page
}

test('a linked file is shown as a row of Files, under its name of now, and opens there', async () => {
  const page = await opened()
  expect(page.find('ListItem', 'Plan.pdf').props.trailing).toEqual([{ kind: 'place', file: '7' }])
  expect(page.find('FileLink', 'Open in Files').props).toMatchObject({ node: 7, name: 'Plan.pdf' })
})

test('an old copy is saved into a folder that is asked for once', async () => {
  const page = await opened()
  await page.fire(page.find('ListItem', 'copy.txt'), 'action', 'save')
  await page.fire(page.find('FilePicker', 'Choose a folder for uploads'), 'choose', { id: 12 })
  expect(page.visits.filter(({ path }) => path === '/settings').map(({ data }) => data)).toMatchObject([{ fileFolder: '12' }])
  expect(page.visits.filter(({ path }) => path === '/files/save').map(({ data }) => data)).toMatchObject([{ key: '00000000-0000-4000-8000-000000000000' }])
})

test('uploading needs a folder, choosing from Files does not', async () => {
  const page = await opened()
  await page.fire(page.find('Calendar'), 'edit', page.find('Calendar').props.entries[0]?.id ?? '')
  await page.press(page.find('Button', 'Add files'))
  expect(page.all('FileField')).toEqual([])
  expect(page.find('Button', 'Choose from Files')).toBeTruthy()
  await page.press(page.find('Button', 'Choose a folder for uploads'))
  await page.fire(page.find('FilePicker', 'Folder for uploads'), 'choose', { id: 12 })
  expect(page.all('FileField')).toHaveLength(1)
})
