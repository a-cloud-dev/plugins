import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { shelf } from './sample.ts'

const opened = (more: Parameters<typeof shelf>[0]) => openPage({ view: 'Shelf', data: shelf(more), locale: 'en' })

test('a person agrees at the first start and all their PDFs are read', async () => {
  const page = await opened({ folders: [], rows: [], total: 0, reach: 'unasked' })
  await page.fire(page.find('Button', 'All my PDFs'), 'press', null)
  expect(page.visits).toHaveLength(0)
  await page.fire(page.find('ReadingRequest'), 'answer', { given: false })
  expect(page.visits).toHaveLength(0)
  await page.fire(page.find('Button', 'All my PDFs'), 'press', null)
  await page.fire(page.find('ReadingRequest'), 'answer', { given: true })
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/reach' })
  page.close()
})

test('who agreed before is not asked again, and where it is switched off it is not offered', async () => {
  const given = await opened({ folders: [], rows: [], total: 0, reach: 'given' })
  await given.fire(given.find('Button', 'All my PDFs'), 'press', null)
  expect(given.visits.at(-1)).toMatchObject({ method: 'post', path: '/reach' })
  given.close()

  const off = await opened({ folders: [], rows: [], total: 0, reach: 'off' })
  expect(off.all('Button').some(({ children }) => children.join('') === 'All my PDFs')).toBe(false)
  off.close()
})

test('beside a chosen folder they are called the other PDFs', async () => {
  const mine = { id: 6, source: 10, name: 'PDF', root: true, reach: true }
  const page = await opened({ folders: [{ id: 5, source: 9, name: 'Post', root: true, reach: false }, mine], reach: 'on' })
  expect(page.all('NavItem').some(({ props }) => props.label === 'My other PDFs')).toBe(true)
  page.close()
})
