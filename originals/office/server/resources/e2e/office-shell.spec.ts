import { expect, test, type Page } from '@playwright/test'
import { ADMIN, unique } from './helpers'

test.skip(process.env.E2E_REAL !== '1', 'needs the real server')
test.use({ locale: 'de-DE' })

async function signInGerman(page: Page): Promise<void> {
  await page.goto('/files')
  if (page.url().includes('/login')) {
    await page.getByLabel('Benutzername oder E-Mail').fill(ADMIN.login)
    await page.getByLabel('Passwort', { exact: true }).fill(ADMIN.password)
    await page.getByRole('button', { name: 'Anmelden', exact: true }).click()
  }
  await expect(page).toHaveURL(/\/files/, { timeout: 90_000 })
}

async function createDocument(page: Page): Promise<{ id: number; location: string; headers: Record<string, string> }> {
  await signInGerman(page)
  await page.goto('/files')
  const data: { props: { folder?: { id: number }; view?: { folder: { id: number } } } } = await page.evaluate(() => JSON.parse(document.querySelector('script[data-page="app"]')?.textContent ?? '{}'))
  const parentId = data.props.folder?.id ?? data.props.view?.folder.id
  if (parentId === undefined) throw new Error('root folder id missing')
  const cookie = (await page.context().cookies()).find((item) => item.name === 'XSRF-TOKEN')
  if (!cookie) throw new Error('no XSRF cookie')
  const headers = { 'X-XSRF-TOKEN': decodeURIComponent(cookie.value), Accept: 'text/html' }
  const created = await page.request.post('/office', { data: { parentId, kind: 'document', name: unique('Shell') }, headers, maxRedirects: 0 })
  expect(created.status()).toBe(302)
  const location = created.headers().location
  if (!location) throw new Error('no editor location')
  return { id: Number(location.split('/').at(-1)), location, headers }
}

test('the share dialog, the version history and the command palette open without a content security policy violation', async ({ page }) => {
  const violations: string[] = []
  page.on('console', (message) => {
    if (message.type() === 'error' && /Content Security Policy/.test(message.text())) violations.push(message.text())
  })
  const { id, location, headers } = await createDocument(page)
  try {
    await page.goto(location)
    await expect(page.getByTestId('engine-root')).toBeVisible()
    await page.getByRole('button', { name: 'Teilen' }).first().click()
    await expect(page.getByRole('dialog')).toBeVisible()
    await page.keyboard.press('Escape')
    await expect(page.getByRole('dialog')).toBeHidden()
    await page.getByRole('button', { name: 'Versionsverlauf' }).first().click()
    await expect(page.getByRole('dialog')).toBeVisible()
    await page.keyboard.press('Escape')
    await page.getByRole('button', { name: 'Befehle' }).first().click()
    await expect(page.getByRole('dialog')).toBeVisible()
    await page.keyboard.press('Escape')
    expect(violations).toEqual([])
  } finally {
    await page.request.delete(`/files/${id}`, { headers: { ...headers, Accept: 'application/json' } })
  }
})

test('the version history shows its load error with a retry, and an empty history', async ({ page }) => {
  const { id, location, headers } = await createDocument(page)
  try {
    await page.goto(location)
    await page.getByRole('button', { name: 'Versionsverlauf' }).first().click()
    await expect(page.getByText('Es gibt keine früheren Versionen.')).toBeVisible()
    await page.keyboard.press('Escape')
    await page.route(`**/files/${id}/versions`, (route) => route.fulfill({ status: 500, body: 'x' }))
    await page.getByRole('button', { name: 'Versionsverlauf' }).first().click()
    await expect(page.getByRole('alert')).toContainText('Versionsverlauf konnte nicht geladen werden')
    await page.unroute(`**/files/${id}/versions`)
    await page.getByRole('button', { name: 'Erneut versuchen' }).click()
    await expect(page.getByText('Es gibt keine früheren Versionen.')).toBeVisible()
  } finally {
    await page.request.delete(`/files/${id}`, { headers: { ...headers, Accept: 'application/json' } })
  }
})

test.describe('phone', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true })

  test('the editor fits 390 px', async ({ page }) => {
    const { id, location, headers } = await createDocument(page)
    try {
      await page.goto(location)
      await expect(page.getByTestId('engine-root')).toBeVisible()
      await expect(page.getByRole('toolbar').first()).toBeVisible()
      const widths = await page.evaluate(() => [document.documentElement.scrollWidth, innerWidth])
      expect(widths[0]).toBeLessThanOrEqual(widths[1] ?? 0)
    } finally {
      await page.request.delete(`/files/${id}`, { headers: { ...headers, Accept: 'application/json' } })
    }
  })
})
