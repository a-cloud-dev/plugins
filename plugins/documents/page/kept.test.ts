import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { row, shelf } from './sample.ts'
import { NOTHING } from './screens/wanted.ts'

const visit = ({ path }: { path: string }) => (path === '/fields' ? { value: 77 } : {})

test('several documents need a value, and their change can be undone', async () => {
  const page = await openPage({ view: 'Shelf', data: shelf(), locale: 'en', visit })

  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  await page.fire(page.find('IconButton', 'Set the sender'), 'press', null)
  expect(page.find('Dialog', 'Set the sender').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('TextField', 'Name'), 'change', 'Hafenwerk')
  await page.fire(page.find('Dialog', 'Set the sender'), 'confirm', null)
  expect(page.visits.findLast(({ path }) => path === '/fields')).toMatchObject({ method: 'post', data: { ids: [1, 2], fields: { sender: 'Hafenwerk' } } })
  const toast = page.find('Toast')
  expect(toast.props.message).toBe('2 changed')
  await page.fire(toast, 'action', null)

  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/undone/77' })
  page.close()
})

test('an unread document is read again and a full library says so', async () => {
  const lost = row(1, { state: 'failed', reason: 'stopped' })
  const locked = row(2, { state: 'failed', reason: 'locked' })
  const page = await openPage({ view: 'Shelf', data: shelf({ rows: [lost, locked], full: true }), locale: 'en', visit })

  expect(page.all('Callout').some(({ children }) => children.join(' ').includes('20,000 documents'))).toBe(true)
  await page.fire(page.all('ListItem').filter(({ props }) => props.id === '1')[0] ?? page.find('ListItem'), 'press', null)
  await page.fire(page.find('Button', 'Read again'), 'press', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/again', data: { ids: [1] } })
  await page.fire(page.all('ListItem').filter(({ props }) => props.id === '2')[0] ?? page.find('ListItem'), 'press', null)

  expect(() => page.find('Button', 'Read again')).toThrow()
  page.close()
})

test('in the queue an empty value is not kept for several', async () => {
  const wanted = { ...NOTHING, show: 'open' as const }
  const page = await openPage({ view: 'Shelf', data: shelf({ wanted }), locale: 'en', visit })
  for (const keys of ['x', 'j', 'x', 'n']) {
    const key = page.all('Hotkey').find(({ props }) => props.keys === keys)
    if (key) await page.fire(key, 'press', null)
  }

  expect(page.find('Dialog', 'Change: Number').props.confirm).toMatchObject({ disabled: true })
  page.close()
})
