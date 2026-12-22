import { execFileSync, spawn, type ChildProcess } from 'node:child_process'
import { mkdirSync, readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { expect, test, type Page } from '@playwright/test'

const ROOT = resolve(import.meta.dirname, '../..')
const CORPUS = resolve(ROOT, '../crates/office/tests/corpus/xlsx/format01.xlsx')
const SHOTS = resolve(ROOT, 'tests/screenshots/editor/spreadsheet')
const BASE = 'http://127.0.0.1:4042'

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
  await expect(page.getByTestId('grid')).toBeVisible()
}

async function cell(page: Page, row: number, col: number): Promise<string> {
  return (await page.locator(`[data-cell="${row}:${col}"]`).textContent()) ?? ''
}

async function clickCell(page: Page, row: number, col: number): Promise<void> {
  const header = await page.locator(`[data-column="${col}"]`).boundingBox()
  const line = await page.locator(`[data-row="${row}"]`).boundingBox()
  if (!header || !line) throw new Error('cell is not on screen')
  await page.mouse.click(header.x + header.width / 2, line.y + line.height / 2)
}

test('a real workbook opens, edits through the grid and the formula bar, and saves bytes that open again', async ({ page }) => {
  await open(page, CORPUS)
  await expect(page.getByTestId('sheet-tab-0')).toBeVisible()
  await expect(page.getByTestId('name-box')).toHaveValue('A1')

  await clickCell(page, 4, 2)
  await expect(page.getByTestId('name-box')).toHaveValue('C5')
  await page.keyboard.type('hello')
  await expect(page.getByTestId('grid-editor')).toHaveValue('hello')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('name-box')).toHaveValue('C6')
  await expect.poll(() => cell(page, 4, 2)).toBe('hello')

  await page.keyboard.press('ArrowUp')
  await page.getByTestId('formula-input').fill('=2+3*4')
  await page.getByTestId('formula-input').press('Enter')
  await expect.poll(() => cell(page, 4, 2)).toBe('14')
  await expect(page.getByTestId('formula-input')).toHaveValue('=2+3*4')

  await page.getByRole('tab', { name: 'Home' }).click()
  await page.getByRole('button', { name: 'Bold' }).click()
  await expect(page.getByRole('button', { name: 'Bold' })).toHaveAttribute('aria-pressed', 'true')
  await page.getByRole('button', { name: 'Undo' }).click()
  await expect(page.getByRole('button', { name: 'Bold' })).toHaveAttribute('aria-pressed', 'false')

  await page.getByRole('button', { name: 'Freeze panes', exact: true }).click()
  await expect(page.getByTestId('grid-freeze-rows')).toBeVisible()
  await expect(page.getByTestId('grid-freeze-cols')).toBeVisible()

  await page.getByTestId('grid-viewport').focus()
  await page.keyboard.press('Control+Home')
  await page.getByRole('button', { name: 'Add sheet' }).click()
  await expect(page.getByTestId('sheet-tab-1')).toBeVisible()
  await page.getByTestId('sheet-tab-0').click()

  await page.getByTestId('save-workbook').click()
  await expect.poll(() => page.evaluate(() => window.savedWorkbook?.length ?? 0)).toBeGreaterThan(1000)
  const saved = await page.evaluate(() => window.savedWorkbook ?? [])
  await open(page, { name: 'saved.xlsx', mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet', buffer: Buffer.from(saved) })
  await expect.poll(() => cell(page, 4, 2)).toBe('14')
  await expect(page.getByTestId('sheet-tab-1')).toBeVisible()
  expect(readFileSync(CORPUS).length).toBeGreaterThan(1000)
})

test('the status bar shows the sheet and statistics of the selection, and the zoom control scales the grid', async ({ page }) => {
  await open(page, CORPUS)
  await expect(page.getByTestId('engine-status-sheet')).toHaveText('Sheet1')
  await expect(page.getByTestId('engine-status-page')).toHaveCount(0)
  await clickCell(page, 0, 0)
  await page.keyboard.type('4')
  await page.keyboard.press('Enter')
  await page.keyboard.type('6')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('name-box')).toHaveValue('A3')
  await page.getByTestId('name-box').fill('A1:A2')
  await page.getByTestId('name-box').press('Enter')
  await expect(page.getByTestId('engine-status-stats')).toContainText('Sum: 10')
  await expect(page.getByTestId('engine-status-stats')).toContainText('Average: 5')
  const before = (await page.locator('[data-column="1"]').boundingBox())?.width ?? 0
  await page.getByRole('button', { name: 'Zoom in' }).click()
  await expect.poll(async () => (await page.locator('[data-column="1"]').boundingBox())?.width ?? 0).toBeGreaterThan(before)
  await expect(page.getByRole('tab', { name: 'Edit' })).toBeVisible()
})

test('the fill handle extends a series and the grid scrolls with the wheel', async ({ page }) => {
  await open(page, CORPUS)
  await clickCell(page, 9, 0)
  await page.keyboard.type('1')
  await page.keyboard.press('Enter')
  await page.keyboard.type('2')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('name-box')).toHaveValue('A12')
  await page.getByTestId('name-box').fill('A10:A11')
  await page.getByTestId('name-box').press('Enter')
  await expect(page.getByTestId('name-box')).toHaveValue('A10')
  const handle = await page.getByTestId('grid-fill-handle').boundingBox()
  const target = await page.locator('[data-row="14"]').boundingBox()
  if (!handle || !target) throw new Error('no handle')
  await page.mouse.move(handle.x + 4, handle.y + 4)
  await page.mouse.down()
  await page.mouse.move(handle.x + 4, target.y + target.height / 2, { steps: 5 })
  await page.mouse.up()
  await expect.poll(() => cell(page, 14, 0)).toBe('6')
  await page.getByTestId('grid-viewport').hover()
  await page.mouse.wheel(0, 400)
  await expect(page.locator('[data-row="0"]')).toHaveCount(0)
})

for (const [name, size, query] of [
  ['1440-light', { width: 1440, height: 900 }, ''],
  ['1440-dark', { width: 1440, height: 900 }, '?theme=dark'],
  ['390', { width: 390, height: 844 }, ''],
] as const) {
  test(`screenshot ${name}`, async ({ page }) => {
    await page.setViewportSize(size)
    await open(page, CORPUS, query)
    await clickCell(page, 1, 1)
    await page.screenshot({ path: resolve(SHOTS, `spreadsheet-${name}.png`) })
  })
}
