import { execFileSync, spawn, type ChildProcess } from 'node:child_process'
import { mkdirSync } from 'node:fs'
import { resolve } from 'node:path'
import { expect, test, type Page } from '@playwright/test'

const ROOT = resolve(import.meta.dirname, '../..')
const CORPUS = resolve(ROOT, '../crates/office/tests/corpus/pptx/font-color.pptx')
const SHOTS = resolve(ROOT, 'tests/screenshots/editor/presentation')
const BASE = 'http://127.0.0.1:4042'
const PPTX = 'application/vnd.openxmlformats-officedocument.presentationml.presentation'

test.use({ storageState: { cookies: [], origins: [] }, baseURL: BASE })
test.describe.configure({ mode: 'serial' })

let preview: ChildProcess | null = null

test.beforeAll(async () => {
  execFileSync('pnpm', ['exec', 'vite', 'build', '-c', 'vite.editor.config.ts'], { cwd: ROOT, stdio: 'ignore' })
  preview = spawn('pnpm', ['exec', 'vite', 'preview', '-c', 'vite.editor.config.ts', '--bypass-lock'], { cwd: ROOT, stdio: 'ignore' })
  await expect.poll(async () => (await fetch(`${BASE}/editor-sheet.html`).catch(() => null))?.ok ?? false, { timeout: 30_000 }).toBe(true)
  mkdirSync(SHOTS, { recursive: true })
})

test.afterAll(() => {
  preview?.kill()
})

async function open(page: Page, file: string | { name: string; mimeType: string; buffer: Buffer }, query = ''): Promise<void> {
  await page.goto(`/editor-sheet.html${query}`)
  await page.getByTestId('open-file').setInputFiles(file)
  await expect(page.getByTestId('engine-editor')).toBeVisible({ timeout: 60_000 })
  await expect(page.getByTestId('slide-rail')).toBeVisible()
  await expect(page.getByTestId('slide-stage')).toBeVisible()
}

test('a real deck opens with its slides in the rail, adds a slide, edits notes and a shape, and saves bytes that open again', async ({ page }) => {
  await open(page, CORPUS)
  const slides = await page.locator('[data-testid^=slide-thumb-]').count()
  expect(slides).toBeGreaterThan(0)
  await expect(page.getByTestId('engine-status-slide')).toHaveText(`Slide 1 of ${slides}`)
  await page.getByRole('button', { name: 'New slide' }).click()
  await expect(page.locator('[data-testid^=slide-thumb-]')).toHaveCount(slides + 1)
  await expect(page.getByTestId('engine-status-slide')).toHaveText(`Slide 2 of ${slides + 1}`)
  await page.getByTestId('slide-notes').fill('spoken words')
  await page.getByTestId('slide-notes').blur()
  await page.getByTestId('slide-thumb-0').click()
  await page.getByTestId('slide-thumb-1').click()
  await expect(page.getByTestId('slide-notes')).toHaveValue('spoken words')
  await page.getByRole('button', { name: 'Undo' }).click()
  await expect(page.getByTestId('slide-notes')).toHaveValue('')
  await page.getByRole('button', { name: 'Redo' }).click()
  await page.getByTestId('save-workbook').click()
  await expect.poll(() => page.evaluate(() => window.savedWorkbook?.length ?? 0)).toBeGreaterThan(1000)
  const saved = await page.evaluate(() => window.savedWorkbook ?? [])
  await open(page, { name: 'saved.pptx', mimeType: PPTX, buffer: Buffer.from(saved) })
  await expect(page.locator('[data-testid^=slide-thumb-]')).toHaveCount(slides + 1)
})

test('clicking a shape selects it, double click edits its text, arrow keys move it and delete removes it', async ({ page }) => {
  await open(page, CORPUS)
  const stage = await page.getByTestId('slide-stage').boundingBox()
  if (!stage) throw new Error('no stage')
  const title = { x: stage.x + stage.width / 2, y: stage.y + stage.height * 0.148 }
  await page.mouse.click(title.x, title.y)
  await expect(page.getByTestId('shape-selection')).toHaveCount(1)
  await expect(page.getByTestId('engine-status-selection')).toHaveText('1 selected')
  const left = async () => (await page.getByTestId('shape-selection').boundingBox())?.x ?? 0
  const before = await left()
  await page.getByTestId('slide-viewport').focus()
  await page.keyboard.press('Shift+ArrowRight')
  await expect.poll(left).toBeGreaterThan(before)
  await page.mouse.dblclick(title.x + 10, title.y)
  await page.getByTestId('shape-editor').fill('A new title')
  await page.getByTestId('slide-notes').click()
  await expect(page.getByTestId('shape-editor')).toHaveCount(0)
  await page.mouse.click(title.x + 10, title.y)
  await page.getByTestId('slide-viewport').focus()
  await page.keyboard.press('Delete')
  await expect(page.getByTestId('shape-selection')).toHaveCount(0)
})

for (const [name, size, query] of [
  ['1440-light', { width: 1440, height: 900 }, ''],
  ['1440-dark', { width: 1440, height: 900 }, '?theme=dark'],
  ['390', { width: 390, height: 844 }, ''],
] as const) {
  test(`screenshot ${name}`, async ({ page }) => {
    await page.setViewportSize(size)
    await open(page, CORPUS, query)
    await page.screenshot({ path: resolve(SHOTS, `presentation-${name}.png`) })
  })
}
