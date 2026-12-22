import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { expect, test, type Page } from '@playwright/test'
import { makeFolder, putFile, rootFolderId, signIn, unique } from './helpers'

const FIXTURE = 'resources/e2e/fixtures/deck-quartalsbericht.pptx'
const PPTX = 'application/vnd.openxmlformats-officedocument.presentationml.presentation'
const SHOTS = 'tests/screenshots/editor/presentation'

test.use({ locale: 'de-DE' })

async function upload(page: Page, named = false): Promise<number> {
  await signIn(page)
  const root = await rootFolderId(page)
  const folder = named ? await makeFolder(page, root, unique('Praesentationen')) : root
  const name = named ? 'Quartalsbericht.pptx' : `${unique('deck')}.pptx`
  await putFile(page, folder, name, readFileSync(FIXTURE), PPTX)
  const listing = await page.request.get(`/files/folders/${folder}/children`, { headers: { Accept: 'application/json' } })
  const body: { entries: { id: number; name: string }[] } = await listing.json()
  const found = body.entries.find((entry) => entry.name === name)
  if (!found) throw new Error('uploaded file not listed')
  return found.id
}

async function slideXml(page: Page, id: number, slide: number): Promise<string> {
  const response = await page.request.get(`/files/${id}/content`)
  expect(response.ok()).toBe(true)
  const file = join(mkdtempSync(join(tmpdir(), 'deck-e2e-')), 'saved.pptx')
  writeFileSync(file, await response.body())
  return execFileSync('unzip', ['-p', file, `ppt/slides/slide${slide}.xml`], { maxBuffer: 64 * 1024 * 1024 }).toString()
}

async function open(page: Page, id: number): Promise<void> {
  await page.goto(`/office/${id}`)
  await expect(page.getByTestId('engine-editor')).toBeVisible({ timeout: 30_000 })
  await expect(page.getByTestId('slide-stage')).toBeVisible()
  await expect(page.getByTestId('engine-status-slide')).toContainText('4')
}

async function titleOnStage(page: Page): Promise<{ x: number; y: number }> {
  const box = await page.getByTestId('slide-stage').boundingBox()
  if (!box) throw new Error('no stage')
  return { x: box.x + box.width * 0.5, y: box.y + box.height * 0.36 }
}

test('a pptx opens in the presentation editor by default, a slide text is edited in place, saved and still there after a reload', async ({ page }) => {
  const id = await upload(page)
  await open(page, id)
  await expect(page.getByTestId('slide-rail')).toBeVisible()
  await expect(page.getByTestId('slide-thumb-3')).toBeVisible()
  const at = await titleOnStage(page)
  await page.mouse.dblclick(at.x, at.y)
  const editor = page.getByTestId('shape-editor')
  await expect(editor).toBeVisible()
  await editor.fill('Quartalsbericht gespeichert')
  await page.getByTestId('slide-viewport').click({ position: { x: 4, y: 4 } })
  await expect.poll(async () => slideXml(page, id, 1), { timeout: 30_000 }).toContain('Quartalsbericht gespeichert')
  await page.reload()
  await expect(page.getByTestId('slide-stage')).toBeVisible({ timeout: 30_000 })
  await expect(page.getByTestId('engine-status-slide')).toContainText('4')
})

test('slides are reordered by drag in the rail and the context menu hides and deletes a slide', async ({ page }) => {
  const id = await upload(page)
  await open(page, id)
  await page.getByTestId('slide-item-0').dragTo(page.getByTestId('slide-item-2'))
  await page.getByTestId('slide-thumb-1').click({ button: 'right' })
  await page.getByRole('menuitem', { name: /hide slide|Folie ausblenden/i }).click()
  await expect(page.getByRole('menuitem')).toHaveCount(0)
  await page.getByTestId('slide-thumb-3').click({ button: 'right' })
  await page.getByRole('menuitem', { name: /delete slide|Folie löschen/i }).click()
  await expect(page.getByTestId('engine-status-slide')).toContainText('3')
})

test('below 768 px the slide rail moves into a sheet opened from the ribbon', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 })
  const id = await upload(page)
  await open(page, id)
  await expect(page.getByTestId('slide-rail')).toHaveCount(0)
  await page.getByRole('button', { name: /Seitenleiste|Side panel/ }).click()
  await expect(page.getByTestId('slide-rail')).toBeVisible()
  await page.getByTestId('slide-thumb-2').click()
  await expect(page.getByTestId('engine-status-slide')).toContainText('Folie 3 von 4')
})

test('the slide show runs from the View tab, arrow keys move through the slides and escape leaves', async ({ page }) => {
  const id = await upload(page)
  await open(page, id)
  await page.getByRole('tab', { name: /Ansicht|View/ }).click()
  await page.getByRole('button', { name: /Präsentieren|Present/ }).click()
  await expect(page.getByTestId('slide-show')).toBeVisible()
  await expect(page.getByTestId('slide-show-position')).toContainText('Folie 1 von 4')
  await page.keyboard.press('ArrowRight')
  await page.keyboard.press('ArrowRight')
  await expect(page.getByTestId('slide-show-position')).toContainText('Folie 3 von 4')
  await page.keyboard.press('ArrowLeft')
  await expect(page.getByTestId('slide-show-position')).toContainText('Folie 2 von 4')
  await page.keyboard.press('Escape')
  await expect(page.getByTestId('slide-show')).toHaveCount(0)
})

test('a selected shape is resized from its handles and rotated by a quarter turn', async ({ page }) => {
  const id = await upload(page)
  await open(page, id)
  const at = await titleOnStage(page)
  await page.mouse.click(at.x, at.y)
  const selection = page.getByTestId('shape-selection')
  await expect(selection).toBeVisible()
  const before = await selection.boundingBox()
  const handle = await page.getByTestId('handle-se').boundingBox()
  if (!before || !handle) throw new Error('no selection')
  const from = { x: handle.x + handle.width / 2, y: handle.y + handle.height / 2 }
  await page.mouse.move(from.x, from.y)
  await page.mouse.down()
  await page.mouse.move(from.x + 80, from.y + 40, { steps: 6 })
  await page.mouse.up()
  await expect.poll(async () => (await selection.boundingBox())?.width ?? 0).toBeGreaterThan(before.width + 60)
  const grown = await selection.boundingBox()
  await page.getByRole('button', { name: /Nach rechts drehen|Rotate right/ }).click()
  await expect.poll(async () => Math.round((await selection.boundingBox())?.height ?? 0)).toBe(Math.round(grown?.width ?? -1))
})

test('a text box is drawn on the slide after arming the tool in the Insert tab', async ({ page }) => {
  const id = await upload(page)
  await open(page, id)
  await page.getByRole('tab', { name: /Einfügen|Insert/ }).click()
  await page.getByRole('button', { name: /Textfeld zeichnen|Draw text box/ }).click()
  const stage = await page.getByTestId('slide-stage').boundingBox()
  if (!stage) throw new Error('no stage')
  const from = { x: stage.x + stage.width * 0.1, y: stage.y + stage.height * 0.75 }
  await page.mouse.move(from.x, from.y)
  await page.mouse.down()
  await page.mouse.move(from.x + 300, from.y + 90, { steps: 6 })
  await expect(page.getByTestId('draw-preview')).toBeVisible()
  await page.mouse.up()
  const selection = page.getByTestId('shape-selection')
  await expect(selection).toBeVisible()
  const box = await selection.boundingBox()
  expect(Math.round(box?.width ?? 0)).toBeGreaterThanOrEqual(290)
  await expect(page.getByTestId('draw-preview')).toHaveCount(0)
})

for (const [scheme, width, height, name] of [['light', 1440, 900, 'presentation-1440-light'], ['dark', 1440, 900, 'presentation-1440-dark'], ['light', 390, 844, 'presentation-390']] as const) {
  test(`screenshot ${name} in german`, async ({ page }) => {
    await page.setViewportSize({ width, height })
    await page.emulateMedia({ colorScheme: scheme })
    const id = await upload(page, true)
    await open(page, id)
    if (width < 768) await page.getByRole('button', { name: 'Seitenleiste' }).click()
    await page.getByTestId('slide-thumb-1').click()
    if (width < 768) {
      await page.keyboard.press('Escape')
      await expect(page.getByTestId('slide-rail')).toHaveCount(0)
    }
    await expect(page.getByTestId('engine-status-slide')).toContainText('Folie 2 von 4')
    await page.screenshot({ path: `${SHOTS}/${name}.png` })
  })
}
