import { expect, test } from '@playwright/test'
import { row, seedWorkspace, signIn } from './helpers'

for (const layout of ['list', 'grid']) {
  test(`the ${layout} menu trashes only its target and offers undo`, async ({ page }) => {
    await signIn(page)
    const { folderId } = await seedWorkspace(page, 'Actions')
    await page.goto(`/files/folders/${folderId}`)
    if (layout === 'grid') await page.getByRole('button', { name: 'Grid layout' }).click()
    const select = page.getByRole('checkbox', { name: 'Select notes.txt' })
    await select.check()
    await expect(select).toBeChecked()
    const target = layout === 'list' ? row(page, /budget\.csv/) : page.getByRole('gridcell', { name: /budget\.csv/ })
    await target.getByRole('button', { name: 'More actions' }).click()
    await page.getByRole('menuitem', { name: /Move to trash/ }).click()
    await expect(target).toHaveCount(0)
    await expect(select).toBeVisible()
    await page.getByRole('button', { name: 'Undo' }).click()
    await expect(target).toBeVisible()
  })
}

test('create a presentation, return to its folder and reopen by name', async ({ page }) => {
  test.skip(process.env.E2E_REAL !== '1', 'Requires the Office converter and browser engine')
  await signIn(page)
  const { folderId } = await seedWorkspace(page, 'Presentations')
  await page.goto(`/files/folders/${folderId}`)
  await page.getByRole('button', { name: 'New', exact: true }).first().click()
  await page.getByRole('menuitem', { name: 'Presentation', exact: true }).click()
  await expect(page.getByTestId('engine-editor')).toBeVisible({ timeout: 60_000 })
  const editor = page.url()
  await page.getByRole('button', { name: 'Back to Files' }).click()
  await expect(page).toHaveURL(`/files/folders/${folderId}?select=${editor.split('/').pop()}`)
  const file = row(page, /Untitled presentation\.pptx/)
  await expect(file).toHaveAttribute('aria-selected', 'true')
  await file.getByRole('button', { name: 'Untitled presentation.pptx', exact: true }).click()
  await expect(page).toHaveURL(editor)
  await expect(page.getByTestId('engine-editor')).toBeVisible()
})

for (const [kind, title, extension] of [['Document', 'Résumé', 'docx'], ['Spreadsheet', 'Budget', 'xlsx'], ['Presentation', 'Pitch deck', 'pptx']] as const) {
  test(`create a file from the template gallery in its folder: ${kind}`, async ({ page }) => {
    test.skip(process.env.E2E_REAL !== '1', 'Requires the Office converter and browser engine')
    await signIn(page)
    const { folderId } = await seedWorkspace(page, 'Gallery')
    await page.goto(`/files/folders/${folderId}`)
    await page.getByRole('button', { name: 'New', exact: true }).first().click()
    await page.getByRole('menuitem', { name: 'Template gallery' }).click()
    const gallery = page.getByRole('dialog', { name: 'Template gallery' })
    await gallery.getByRole('tab', { name: kind }).click()
    const card = gallery.getByRole('button', { name: title, exact: true })
    await expect.poll(() => card.locator('img').evaluate((image: HTMLImageElement) => image.naturalWidth)).toBeGreaterThan(0)
    await card.click()
    await expect(page.getByTestId('engine-editor')).toBeVisible({ timeout: 60_000 })
    await page.getByRole('button', { name: 'Back to Files' }).click()
    await expect(row(page, new RegExp(`${title}\\.${extension}`))).toHaveAttribute('aria-selected', 'true')
  })
}
