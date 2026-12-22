import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test, type BrowserContext, type Page } from '@playwright/test'
import { putFile, rootFolderId, signIn, unique } from './helpers'

const CORPUS = '../crates/office/tests/corpus/docx/lo-report.docx'
const DOCX = 'application/vnd.openxmlformats-officedocument.wordprocessingml.document'
const PASSWORD = 'another-long-password'

async function xsrf(context: BrowserContext): Promise<string> {
  const cookie = (await context.cookies()).find((entry) => entry.name === 'XSRF-TOKEN')
  if (!cookie) throw new Error('no XSRF cookie')
  return decodeURIComponent(cookie.value)
}

async function api<T>(page: Page, method: 'post' | 'get', url: string, data?: unknown): Promise<T> {
  const headers = { Accept: 'application/json', 'X-XSRF-TOKEN': await xsrf(page.context()) }
  const response = method === 'post' ? await page.request.post(url, { data, headers }) : await page.request.get(url, { headers })
  expect(response.ok(), `${method} ${url}: ${await response.text()}`).toBe(true)
  return response.json()
}

async function savedText(page: Page, id: number): Promise<string> {
  const response = await page.request.get(`/files/${id}/content`)
  const file = join(mkdtempSync(join(tmpdir(), 'collab-e2e-')), 'saved.docx')
  writeFileSync(file, await response.body())
  return execFileSync('unzip', ['-p', file, 'word/document.xml'], { maxBuffer: 64 * 1024 * 1024 }).toString().replace(/<[^>]+>/g, '')
}

async function words(page: Page): Promise<number> {
  return Number(((await page.getByTestId('engine-status-words').textContent()) ?? '').replace(/\D/g, ''))
}

async function open(page: Page, id: number): Promise<void> {
  await page.goto(`/office/${id}`)
  await expect(page.getByTestId('engine-editor')).toBeVisible({ timeout: 90_000 })
  await expect(page.getByTestId('engine-root')).toHaveAttribute('data-collab', 'live', { timeout: 30_000 })
  await expect(page.locator('[data-strip]').first()).toBeVisible()
}

async function settle(pages: readonly Page[]): Promise<void> {
  await expect
    .poll(async () => {
      const state = await Promise.all(pages.map(async (page) => ({ pending: await page.getByTestId('engine-root').getAttribute('data-pending'), head: await page.getByTestId('engine-root').getAttribute('data-head'), words: await words(page) })))
      return state.every((one) => one.pending === '0' && one.head === state[0]?.head && one.words === state[0]?.words)
    }, { timeout: 60_000 })
    .toBe(true)
}

async function shared(page: Page): Promise<{ id: number; login: string }> {
  await signIn(page)
  const root = await rootFolderId(page)
  const name = `${unique('collab')}.docx`
  await putFile(page, root, name, readFileSync(CORPUS), DOCX)
  const listing = await api<{ entries: { id: number; name: string }[] }>(page, 'get', `/files/folders/${root}/children`)
  const id = listing.entries.find((entry) => entry.name === name)?.id ?? 0
  const login = unique('bob').replace(' ', '-')
  await page.request.post('/admin/users', { data: { username: login, displayName: 'Bob Builder', email: null, password: PASSWORD, isAdmin: false, quotaBytes: null }, headers: { Accept: 'application/json', 'X-XSRF-TOKEN': await xsrf(page.context()) }, maxRedirects: 0 })
  const targets = await api<{ people: { id: number; username: string }[] }>(page, 'get', `/share-targets?q=${encodeURIComponent(login)}`)
  const bob = targets.people.find((person) => person.username === login)
  if (!bob) throw new Error('second user not found')
  await api(page, 'post', `/files/${id}/shares`, { grantee: { kind: 'user', id: bob.id }, role: 'editor', expiresAt: null, password: null })

  return { id, login }
}

test('two users and two tabs of one user type at the same place at once, every replica and the saved file agree, also after a reload', async ({ browser, page }) => {
  test.setTimeout(240_000)
  const { id, login } = await shared(page)
  const second = await page.context().newPage()
  const guest = await browser.newContext({ viewport: { width: 1440, height: 900 } })
  const third = await guest.newPage()
  await signIn(third, login, PASSWORD)
  const pages = [page, second, third]
  for (const one of pages) await open(one, id)

  const tokens = ['alpha', 'bravo', 'charlie']
  for (const one of pages) {
    const frame = await one.getByTestId('engine-page').first().boundingBox()
    if (!frame) throw new Error('no page frame')
    await one.mouse.click(frame.x + 100, frame.y + 110)
  }
  await Promise.all(pages.map((one, index) => one.keyboard.type(`${tokens[index]} one ${tokens[index]} two ${tokens[index]} three `, { delay: 40 })))
  await settle(pages)
  const together = await words(page)
  expect(together).toBeGreaterThanOrEqual(63 + 18)

  await expect.poll(async () => {
    const found = await savedText(page, id)
    const count = (word: string) => (found.match(new RegExp(word, 'g')) ?? []).length
    return [...tokens, 'one', 'two', 'three'].every((word) => count(word) >= 3)
  }, { timeout: 90_000 }).toBe(true)

  for (const one of pages) await open(one, id)
  expect(await words(page)).toBe(together)
  expect(await words(second)).toBe(together)
  expect(await words(third)).toBe(together)
  await guest.close()
})

async function type(page: Page, text: string): Promise<void> {
  const frame = await page.getByTestId('engine-page').first().boundingBox()
  if (!frame) throw new Error('no page frame')
  await page.mouse.click(frame.x + 100, frame.y + 110)
  await page.keyboard.type(text, { delay: 40 })
}

const mode = (page: Page) => page.getByTestId('engine-root')

test('alone a user edits directly and undoes, a second person switches both to shared editing, and when they leave the first undoes again', async ({ browser, page }) => {
  test.setTimeout(300_000)
  const { id, login } = await shared(page)
  await open(page, id)
  await expect(mode(page)).toHaveAttribute('data-mode', 'direct')
  const base = await words(page)
  await type(page, 'solo ')
  await expect.poll(() => words(page)).toBe(base + 1)
  await page.keyboard.press('ControlOrMeta+z')
  await expect.poll(() => words(page)).toBe(base)
  await page.keyboard.type('kept ', { delay: 40 })
  await expect.poll(() => savedText(page, id), { timeout: 60_000 }).toContain('kept')
  await expect(mode(page)).toHaveAttribute('data-mode', 'direct')
  await expect(mode(page)).toHaveAttribute('data-collab', 'live')
  await page.keyboard.type('late ', { delay: 40 })

  const guest = await browser.newContext({ viewport: { width: 1440, height: 900 } })
  const other = await guest.newPage()
  await signIn(other, login, PASSWORD)
  await open(other, id)
  await expect(mode(other)).not.toHaveAttribute('data-generation', '0', { timeout: 60_000 })
  await page.waitForTimeout(5_000)
  await expect(mode(other)).toHaveAttribute('data-mode', 'shared', { timeout: 30_000 })
  await expect(mode(other)).toHaveAttribute('data-collab', 'live', { timeout: 30_000 })
  await expect(mode(page)).toHaveAttribute('data-mode', 'shared', { timeout: 30_000 })
  await expect(mode(page)).toHaveAttribute('data-collab', 'live', { timeout: 30_000 })
  await expect(mode(other)).toHaveAttribute('data-mode', 'shared', { timeout: 30_000 })
  await Promise.all([type(page, 'alice one alice two '), type(other, 'bob one bob two ')])
  await settle([page, other])
  const together = await words(page)
  await expect.poll(() => words(other)).toBe(together)
  await expect.poll(async () => { const found = await savedText(page, id); return ['alice', 'bob'].map((w) => w + ':' + found.includes(w)).join(' ') }, { timeout: 60_000 }).toBe('alice:true bob:true')

  await guest.close()
  await expect(mode(page)).toHaveAttribute('data-mode', 'direct', { timeout: 60_000 })
  await page.keyboard.type('omega ', { delay: 40 })
  await expect.poll(() => words(page)).toBe(together + 1)
  await page.keyboard.press('ControlOrMeta+z')
  await expect.poll(() => words(page)).toBe(together)
  await expect.poll(async () => {
    const found = await savedText(page, id)
    return ['kept', 'alice', 'bob'].every((word) => found.includes(word)) && !found.includes('omega')
  }, { timeout: 60_000 }).toBe(true)
  await open(page, id)
  expect(await words(page)).toBe(together)
})
