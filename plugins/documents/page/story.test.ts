import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { row, shelf } from './sample.ts'
import { daysLeft } from './screens/dues.ts'
import { NOTHING } from './screens/wanted.ts'

const STATE = shelf().state

const KNOWN = {
  added: '2026-03-01T08:00:00Z',
  notes: [{ id: 8, made: '2026-03-02T08:00:00Z', text: 'Call them' }],
  moments: [
    {
      made: '2026-03-03T08:00:00Z',
      by: 'rule',
      steps: [
        { what: 'amount', name: null, sort: null, was: ['5.00 EUR'], now: ['12.50 EUR'] },
        { what: 'tags', name: null, sort: null, was: ['House'], now: ['Tax'] },
        { what: 'away', name: null, sort: null, was: ['yes'], now: [] },
      ],
    },
  ],
}

const BIG = { count: 70, bytes: 2_000_000, most: 200_000_000, fits: true, wordy: false, parts: [Array.from({ length: 60 }, (_, at) => at + 1), [61, 62]] }

const visit = ({ path }: { path: string }) => {
  if (path.endsWith('/story')) return { value: KNOWN }
  if (path === '/exports/size') return { value: { count: 2, bytes: 2_000_000, most: 200_000_000, fits: true, wordy: false, parts: [[1, 2]] } }
  return path === '/deadlines' || path === '/notes' ? { value: 77 } : {}
}

const opened = (more = {}, wanted = {}) => openPage({ view: 'Shelf', data: shelf({ rows: [row(1, more)], total: 1, wanted: { ...NOTHING, one: 1, ...wanted } }), locale: 'en', visit })

const several = async () => {
  const page = await openPage({ view: 'Shelf', data: shelf({ total: 9 }), locale: 'en', visit })
  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  return page
}

test('a document shows its notes and on request who changed what', async () => {
  const page = await opened({ notes: 1 })
  const texts = () => page.all('Text').map(({ children }) => children.join(''))
  expect(texts()).toContain('Call them')
  expect(texts()).not.toContain('History')
  await page.fire(page.all('Menu').find(({ props }) => JSON.stringify(props.items).includes('History')) ?? page.find('Menu', 'More'), 'choose', 'story')

  expect(texts()).toEqual(expect.arrayContaining(['Amount: €5.00 → €12.50', 'Tag added: Tax', 'Tag taken away: House', 'Brought back']))
  expect(texts().some((text) => text.endsWith('a rule'))).toBe(true)
  page.close()
})

test('a note is changed and one for several is undone', async () => {
  const one = await opened({ notes: 1 })
  await one.fire(one.all('Button').find(({ children }) => children.includes('Change')) ?? one.find('Button', 'Change'), 'press', null)
  await one.fire(one.find('TextField', 'Note'), 'change', 'Called')
  await one.fire(one.find('Dialog', 'Change the note'), 'confirm', null)
  expect(one.visits.find(({ path }) => path === '/notes/8')).toMatchObject({ method: 'put', data: { text: 'Called' } })
  one.close()

  const page = await several()
  await page.fire(page.find('Menu', 'More'), 'choose', 'note')
  expect(page.find('Dialog', 'Write a note').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('TextField', 'Note'), 'change', 'For both')
  await page.fire(page.find('Dialog', 'Write a note'), 'confirm', null)
  expect(page.visits.findLast(({ path }) => path === '/notes')).toMatchObject({ data: { ids: [1, 2], text: 'For both' } })
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.findLast(({ method }) => method === 'post')).toMatchObject({ path: '/undone/77' })
  page.close()
})

test('a deadline is set with its reminder, and done', async () => {
  const page = await several()
  await page.fire(page.find('Menu', 'More'), 'choose', 'due')
  expect(page.find('Dialog', 'Set a deadline').props.confirm).toMatchObject({ disabled: true })
  await page.fire(page.find('DateField', 'Deadline'), 'change', '2031-05-01')
  await page.fire(page.find('Select', 'Remind me'), 'change', '7')
  await page.fire(page.find('Dialog', 'Set a deadline'), 'confirm', null)
  expect(page.visits.findLast(({ path }) => path === '/deadlines')).toMatchObject({ data: { ids: [1, 2], day: '2031-05-01', ahead: 7, done: false } })
  page.close()

  const one = await opened({ due: { day: '2020-05-01', ahead: null, done: false } })
  expect(one.all('StatusChip').some(({ props }) => String(props.label).startsWith('Was due') && props.signal === 'red')).toBe(true)
  await one.fire(one.find('Button', 'Done'), 'press', null)
  expect(one.visits.findLast(({ path }) => path === '/deadlines')).toMatchObject({ data: { ids: [1], day: '2020-05-01', ahead: null, done: true } })
  one.close()
})

test('days are counted by the calendar', () => {
  const late = new Date(2026, 2, 28, 23, 30)
  expect([daysLeft('2026-03-28', late), daysLeft('2026-03-29', late), daysLeft('2026-04-04', late), daysLeft('2026-03-27', late)]).toEqual([0, 1, 7, -1])
})

test('what is taken out can be undone and brought back', async () => {
  const page = await several()
  await page.fire(page.find('Menu', 'More'), 'choose', 'away')
  expect(page.visits.findLast(({ path }) => path === '/away')).toMatchObject({ data: { ids: [1, 2], on: true } })
  expect(page.find('Toast').props.message).toBe('2 taken out')
  await page.fire(page.find('Toast'), 'action', null)
  expect(page.visits.findLast(({ path }) => path === '/away')).toMatchObject({ data: { ids: [1, 2], on: false } })
  page.close()

  const one = await opened({}, { show: 'away' })
  expect(one.all('Menu').some(({ props }) => props.label === 'More')).toBe(false)
  await one.fire(one.find('Button', 'Bring back'), 'press', null)
  expect(one.visits.findLast(({ path }) => path === '/away')).toMatchObject({ data: { ids: [1], on: false } })
  one.close()
})

test('deadlines and what was taken out are in the side bar only when there are some', async () => {
  const labels = async (state = STATE) => {
    const page = await openPage({ view: 'Shelf', data: shelf({ state }), locale: 'en' })
    const found = page.all('NavItem').map(({ props }) => props.label)
    page.close()
    return found
  }
  expect(await labels()).not.toEqual(expect.arrayContaining(['Deadlines']))
  expect(await labels()).not.toEqual(expect.arrayContaining(['Taken out']))
  expect(await labels({ ...STATE, due: 1, away: 2 })).toEqual(expect.arrayContaining(['Deadlines', 'Taken out']))
})

test('the chosen or all that were found are downloaded', async () => {
  const page = await several()
  await page.fire(page.find('Menu', 'More'), 'choose', 'export')
  expect(page.visits.findLast(({ path }) => path === '/exports/size')).toMatchObject({ data: { ids: '1,2', files: 'true' } })
  await page.fire(page.find('Select', 'What'), 'change', 'all')
  await page.fire(page.find('Checkbox', 'Include the files'), 'change', false)
  const asked = page.visits.findLast(({ path }) => path === '/exports/size')?.data
  expect(asked).toMatchObject({ files: 'false' })
  expect(asked).not.toHaveProperty('ids')
  await page.fire(page.find('Dialog', 'Download'), 'confirm', null)

  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/exports', data: { files: 'false' } })
  page.close()
})

test('many files are put together in parts and saved with one more press', async () => {
  let turn = 40
  const parts = ({ path }: { path: string }) => {
    if (path === '/exports/size') return { value: BIG }
    turn += 1
    return path === '/exports/parts' ? { value: turn } : {}
  }
  const page = await openPage({ view: 'Shelf', data: shelf({ total: 70 }), locale: 'en', visit: parts })
  await page.fire(page.find('List', 'All documents'), 'select', ['1', '2'])
  await page.fire(page.find('Menu', 'More'), 'choose', 'export')
  await page.fire(page.find('Select', 'What'), 'change', 'all')
  await page.fire(page.find('Dialog', 'Download'), 'confirm', null)
  const sent = page.visits.filter(({ path }) => path === '/exports/parts')
  expect(sent.map(({ data }) => data)).toMatchObject([{ files: true }, { files: true, ids: '61,62' }])
  expect(page.visits.some(({ path }) => path === '/exports')).toBe(false)
  expect(page.find('Dialog', 'Download').props.confirm).toMatchObject({ label: 'Save', disabled: false })
  await page.fire(page.find('Dialog', 'Download'), 'confirm', null)

  expect(page.visits.at(-1)).toMatchObject({ method: 'get', path: '/exports' })
  expect(String(Object(page.visits.at(-1)?.data).parts)).toMatch(/^\d+,\d+$/)
  page.close()
})
