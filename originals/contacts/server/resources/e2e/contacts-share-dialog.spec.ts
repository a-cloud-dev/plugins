import { expect, test } from '@playwright/test'

test.skip(process.env.E2E_REAL !== '1', 'needs the real server')
test.use({ locale: 'en-US' })

async function openShare(page: import('@playwright/test').Page): Promise<void> {
  await page.goto('/contacts')
  await page.getByRole('button', { name: 'More actions for Contacts' }).click()
  await page.getByRole('menuitem', { name: 'Share address book' }).click()
}

test('the share dialog names the owner and says when nobody else has access', async ({ page }) => {
  await openShare(page)
  const dialog = page.getByRole('dialog')
  await expect(dialog.getByText('People and groups with access')).toBeVisible()
  await expect(dialog.getByText('Owner', { exact: true })).toBeVisible()
  await expect(dialog.getByText('Not shared with anyone yet.')).toBeVisible()
})

test('the share dialog says plainly when changing access is not allowed and offers a retry on errors', async ({ page }) => {
  await page.route('**/contacts/books/*/shares', (route) => route.fulfill({ status: 403, contentType: 'application/json', body: '{"code":"forbidden"}' }))
  await openShare(page)
  await expect(page.getByRole('alert')).toContainText('You are not allowed to change who has access')
  await page.getByRole('button', { name: 'Done' }).click()
  await page.unroute('**/contacts/books/*/shares')
  await page.route('**/contacts/books/*/shares', (route) => route.fulfill({ status: 500, contentType: 'application/json', body: '{"code":"error"}' }))
  await page.getByRole('button', { name: 'More actions for Contacts' }).click()
  await page.getByRole('menuitem', { name: 'Share address book' }).click()
  await expect(page.getByRole('button', { name: 'Try again' })).toBeVisible()
})
