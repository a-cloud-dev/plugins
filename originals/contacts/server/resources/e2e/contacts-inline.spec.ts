import { expect, test, type Page } from '@playwright/test'

test.skip(process.env.E2E_REAL !== '1', 'needs the real server')
test.use({ locale: 'en-US' })

async function importCard(page: Page, name: string, birthday = '1990-05-17'): Promise<void> {
  if (!(await page.context().cookies()).some((entry) => entry.name === 'XSRF-TOKEN')) await page.goto('/contacts')
  const cookie = (await page.context().cookies()).find((entry) => entry.name === 'XSRF-TOKEN')
  const headers = { Accept: 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(cookie?.value ?? ''), 'Content-Type': 'text/vcard' }
  const books: { id: string; isDefault: boolean }[] = await (await page.request.get('/contacts/books', { headers })).json()
  const book = books.find((entry) => entry.isDefault) ?? books[0]
  const uid = `inline-${Date.now().toString(36)}`
  const data = `BEGIN:VCARD\r\nVERSION:3.0\r\nUID:${uid}\r\nFN:${name}\r\nN:Inline;${name.split(' ')[0]};;;\r\nEMAIL;TYPE=work:old@example.org\r\nBDAY:${birthday}\r\nEND:VCARD\r\n`
  const response = await page.request.post(`/contacts/books/${book?.id}/import`, { data, headers })
  expect(response.status()).toBeLessThan(300)
}

test('a value is edited in place, saved on leaving the field and undone from the snackbar', async ({ page }) => {
  const first = `Ina${Date.now().toString(36)}`
  await importCard(page, `${first} Inline`)
  await page.goto(`/contacts?q=${first}`)
  await page.getByRole('link', { name: `${first} Inline` }).click()
  const email = page.getByLabel('Email', { exact: true })
  await expect(email).toHaveValue('old@example.org')
  await email.fill('new@example.org')
  await page.getByLabel('Company', { exact: true }).click()
  await expect(page.getByRole('region', { name: /Notifications/ }).getByText('Contact saved')).toBeVisible()
  await page.reload()
  await expect(page.getByLabel('Email', { exact: true })).toHaveValue('new@example.org')
  await page.getByLabel('Company', { exact: true }).fill('Sky Inc')
  await page.getByLabel('Notes', { exact: true }).click()
  await expect(page.getByLabel('Company', { exact: true })).toHaveValue('Sky Inc')
  await page.getByRole('region', { name: /Notifications/ }).getByRole('button', { name: 'Undo' }).click()
  await expect(page.getByLabel('Company', { exact: true })).toHaveValue('')
})

test('escape cancels an edit, an emptied value is removed and e focuses the name', async ({ page }) => {
  const first = `Eva${Date.now().toString(36)}`
  await importCard(page, `${first} Inline`)
  await page.goto(`/contacts?q=${first}`)
  await page.getByRole('link', { name: `${first} Inline` }).click()
  const email = page.getByLabel('Email', { exact: true })
  await email.fill('typed@example.org')
  await email.press('Escape')
  await expect(email).toHaveValue('old@example.org')
  await page.getByRole('heading', { name: 'Contacts' }).click()
  await page.keyboard.press('e')
  await expect(page.getByLabel('Name', { exact: true })).toBeFocused()
  await page.getByLabel('Email', { exact: true }).fill('')
  await page.getByLabel('Company', { exact: true }).click()
  await expect(page.getByLabel('Email', { exact: true })).toHaveValue('')
  await expect(page.getByRole('button', { name: 'Add field' })).toBeVisible()
})

test('a birthday without a year is edited in place as month and day', async ({ page }) => {
  const first = `Yea${Date.now().toString(36)}`
  await importCard(page, `${first} Inline`, '--0412')
  await page.goto(`/contacts?q=${first}`)
  await page.getByRole('link', { name: `${first} Inline` }).click()
  const birthday = page.getByLabel('Birthday', { exact: true })
  await expect(birthday).toHaveValue('04-12')
  await birthday.fill('05-20')
  await page.getByLabel('Company', { exact: true }).click()
  await expect(page.getByRole('region', { name: /Notifications/ }).getByText('Contact saved')).toBeVisible()
  await page.reload()
  await expect(page.getByLabel('Birthday', { exact: true })).toHaveValue('05-20')
})
