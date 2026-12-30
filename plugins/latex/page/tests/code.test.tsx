import type { Json } from '@a-cloud/ui'
import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import { countsIn, repositoryIn } from '../screens/coding.ts'
import '../index.tsx'

const desk = { id: 7, title: 'Harbour', main: 'main.tex', role: 'owner', me: 'user:1', entries: [], remarks: [], saved: 0, left_out: 0, past: [], has_code: true }
const linked = { page: 'https://github.com/harbour/thesis', server: 'github.com', branch: 'main', at: '2026-12-01T10:00:00Z', has_key: true, is_fetched: true, changed: [{ path: 'main.tex', what: 'changed', mark: 'm1' }] }

const answers = (code: Json, turn: Json) => ({ path }: { path: string }) => (path === '/projects/7/code' ? { value: code } : /(send|fetch)$/.test(path) ? { value: turn } : {})

test('an answer of the server is taken only in the known form', () => {
  expect(repositoryIn(null)).toBeNull()
  expect(repositoryIn({ page: 4, changed: 'x' })).toEqual({ page: '', server: '', branch: '', at: null, hasKey: false, isFetched: false, changed: [] })
  expect(countsIn({ taken: 'many', conflicts: [4, 'a.tex'] })).toMatchObject({ taken: 0, conflicts: ['', 'a.tex'] })
})

test('nothing of repositories stands where they are not allowed', async () => {
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [], has_code: false } })
  expect(JSON.stringify(page.find('NavAction').props)).not.toContain('GitHub')
  page.close()
})

test('a repository is entered on the first page', async () => {
  const wrong = 'This server is not known here'
  const page = await openPage({ view: 'Projects', data: { query: '', projects: [], has_code: true }, visit: ({ path }) => (path === '/projects/code' ? { errors: { '': wrong } } : {}) })
  await page.fire(page.find('NavAction'), 'choose', 'code')
  await page.fire(page.find('TextField', 'Address of the repository'), 'change', 'https://git.example/a/b')
  await page.fire(page.find('TextField', 'Your key'), 'change', 'abc')
  await page.press(page.find('Button', 'Bring in'))
  expect(page.visits.find(({ path }) => path === '/projects/code')).toMatchObject({ method: 'post', data: { page: 'https://git.example/a/b', branch: '', key: 'abc' } })
  expect(JSON.stringify(page.all('Text'))).toContain(wrong)
  page.close()
})

test('whoever does not own the project cannot connect it', async () => {
  const page = await openPage({ view: 'Desk', data: { ...desk, role: 'edit' }, visit: () => ({ value: null }) })
  await page.fileBar().press('code')
  expect(page.all('TextField')).toEqual([])
  expect(JSON.stringify(page.all('Text'))).toContain('Its owner can connect it')
  page.close()
})

test('a connected project shows what changed here', async () => {
  const page = await openPage({ view: 'Desk', data: desk, visit: ({ path }) => (path === '/projects/7/code' ? { value: linked } : {}) })
  await page.fileBar().press('code')
  expect(page.find('ListItem', 'main.tex')).toBeTruthy()
  expect(page.find('Button', 'Send to main').props.disabled).toBe(true)
  await page.fire(page.find('TextField', 'What has changed?'), 'change', 'Second draft')
  expect(page.find('Button', 'Send to main').props.disabled).toBe(false)
  page.close()
})

test('what goes out is shown first, and only that is sent', async () => {
  const changed = Array.from({ length: 60 }, (_, at) => ({ path: `t${at}.tex`, what: 'new', mark: `m${at}` }))
  const page = await openPage({ view: 'Desk', data: desk, visit: answers({ ...linked, changed }, { sent: 59, kept: ['t3.tex'] }) })
  await page.fileBar().press('code')
  expect(page.find('Section', 'Goes to the branch main')).toBeTruthy()
  expect(page.all('ListItem')).toHaveLength(50)
  await page.press(page.find('Button', 'Show all 60'))
  expect(page.all('ListItem')).toHaveLength(60)
  await page.fire(page.find('TextField', 'What has changed?'), 'change', 'Second draft')
  await page.press(page.find('Button', 'Send to main'))
  await page.fire(page.find('Surface'), 'message', { type: 'still', data: null })
  await expect.poll(() => page.visits.find(({ path }) => path.endsWith('/send'))?.data).toMatchObject({ message: 'Second draft', page: linked.page, branch: 'main', files: changed })
  page.close()
})

test('a press on a file shows what changes inside it', async () => {
  const inside = { is_text: true, before: 'one\n', after: 'two\n', is_cut: true }
  const page = await openPage({ view: 'Desk', data: desk, visit: ({ path }) => (path === '/projects/7/code' ? { value: linked } : path === '/projects/7/code/change' ? { value: inside } : {}) })
  await page.fileBar().press('code')
  await page.press(page.find('ListItem', 'main.tex'))
  expect(page.find('Diff').props).toMatchObject({ label: 'main.tex', before: 'one\n', after: 'two\n' })
  expect(JSON.stringify(page.all('Text'))).toContain('Only the beginning')
  await page.press(page.find('Button', 'Back to all files'))
  expect(page.find('ListItem', 'main.tex')).toBeTruthy()
  page.close()
})

test('a list that is not true any more sends nothing and is loaded again', async () => {
  const page = await openPage({ view: 'Desk', data: desk, visit: answers(linked, { is_other: true, sent: 0 }) })
  await page.fileBar().press('code')
  await page.fire(page.find('TextField', 'What has changed?'), 'change', 'Second draft')
  const loads = () => page.visits.filter(({ path }) => path === '/projects/7/code').length
  const before = loads()
  await page.press(page.find('Button', 'Send to main'))
  await page.fire(page.find('Surface'), 'message', { type: 'still', data: null })
  await expect.poll(() => JSON.stringify(page.all('Text'))).toContain('Nothing was sent')
  expect(loads()).toBe(before + 1)
  page.close()
})

test('a large repository comes in steps that ask for the rest by themselves', async () => {
  const turns: Json[] = [{ head: 'a'.repeat(40), taken: 20, more: true, alone: true, too_large: ['film.mp4'] }, { head: 'a'.repeat(40), taken: 5, too_large: ['film.mp4'] }]
  const page = await openPage({ view: 'Desk', data: { ...desk, fetches: true }, visit: ({ path }) => (path === '/projects/7/code' ? { value: linked } : path.endsWith('/fetch') ? { value: turns.shift() ?? null } : {}) })
  const still = () => page.fire(page.find('Surface'), 'message', { type: 'still', data: null })
  const asked = () => page.visits.filter(({ path }) => path.endsWith('/fetch')).map(({ data }) => data)
  await page.fire(page.find('Surface'), 'message', { type: 'bar', data: {} })
  await still()
  await expect.poll(() => asked().length).toBe(1)
  await still()
  await expect.poll(() => asked()[1]).toMatchObject({ head: 'a'.repeat(40), alone: true, skip: ['film.mp4'] })
  await expect.poll(() => JSON.stringify(page.all('Text'))).toMatch(/Files fetched: 25.*Too large to fetch: film\.mp4/)
  page.close()
})

test('a file deleted there and changed here is asked about', async () => {
  const page = await openPage({ view: 'Desk', data: desk, visit: answers(linked, { head: 'a', conflicts: ['b.tex'], gone_there: ['a.tex'] }) })
  await page.fileBar().press('code')
  await page.press(page.find('Button', 'Fetch changes'))
  await page.fire(page.find('Surface'), 'message', { type: 'still', data: null })
  await expect.poll(() => page.all('Select')).toHaveLength(2)
  expect(page.find('Select', 'b.tex').props.value).toBe('both')
  expect(page.find('Select', 'a.tex · Deleted there, changed here').props.value).toBe('ours')
  expect(page.find('Select', 'a.tex · Deleted there, changed here').props.options).toHaveLength(2)
  page.close()
})
