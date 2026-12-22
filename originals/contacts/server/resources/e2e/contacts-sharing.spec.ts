import { expect, test, type Page } from '@playwright/test'

test.skip(process.env.E2E_REAL !== '1', 'needs the real server')
test.use({ locale: 'en-US' })

type Book = { id: string; name: string; isDefault: boolean }

const unique = (label: string) => `${label}${Date.now().toString(36)}${Math.floor(Math.random() * 1000)}`
const card = (uid: string, name: string, extra = '') => `BEGIN:VCARD\r\nVERSION:3.0\r\nUID:${uid}\r\nFN:${name}\r\nN:${name.split(' ').slice(1).join(' ')};${name.split(' ')[0]};;;\r\n${extra}END:VCARD\r\n`

async function xsrf(page: Page): Promise<string> {
  const cookie = (await page.context().cookies()).find((entry) => entry.name === 'XSRF-TOKEN')
  if (!cookie) throw new Error('no XSRF cookie')
  return decodeURIComponent(cookie.value)
}

async function importInto(page: Page, book: string, text: string): Promise<void> {
  const response = await page.request.post(`/contacts/books/${book}/import`, { data: text, headers: { 'X-XSRF-TOKEN': await xsrf(page), 'Content-Type': 'text/vcard', Accept: 'application/json' } })
  expect(response.status(), await response.text()).toBeLessThan(300)
}

test('sharing an address book with a second account: read only, then write, then gone', async ({ page, browser }) => {
  const tag = unique('Shr').toLowerCase()
  const password = 'another-long-password'
  await page.goto('/admin/users')
  await page.getByRole('button', { name: 'Add user' }).click()
  const create = page.getByRole('dialog', { name: 'Add user' })
  await create.getByLabel('Full name').fill(`Bea ${tag}`)
  await create.getByLabel('Username').fill(tag)
  await create.getByLabel('Password').fill(password)
  await create.getByRole('button', { name: 'Create user' }).click()
  await expect(page.getByText(`Bea ${tag}`).first()).toBeVisible()
  const headers = { Accept: 'application/json', 'X-XSRF-TOKEN': await xsrf(page) }
  const made = await page.request.post('/contacts/books', { data: { name: `Team ${tag}` }, headers })
  const shared: Book = await made.json()
  const name = `Teammate${tag} Person`
  await importInto(page, shared.id, card(`s-${tag}`, name, 'TEL;TYPE=HOME:111\r\n'))
  const targets: { people: { id: number }[] } = await (await page.request.get(`/share-targets?q=${tag}`, { headers })).json()
  const grant = await page.request.post(`/contacts/books/${shared.id}/shares`, { data: { grantee: { kind: 'user', id: targets.people[0]?.id }, role: 'view' }, headers })
  expect(grant.status(), await grant.text()).toBeLessThan(300)
  const share: { id: number } = await grant.json()

  const context = await browser.newContext({ baseURL: new URL(page.url()).origin, locale: 'en-US', storageState: { cookies: [], origins: [] } })
  const guest = await context.newPage()
  await guest.goto('/login')
  await guest.getByLabel('Username or email').fill(tag)
  await guest.getByLabel('Password', { exact: true }).fill(password)
  await guest.getByRole('button', { name: 'Sign in', exact: true }).click()
  await guest.waitForURL((url) => !url.pathname.includes('/login'))
  const bookLink = guest.getByRole('navigation', { name: 'Contacts navigation' }).getByRole('link', { name: new RegExp(`Team ${tag} \\(`) })
  const open = async () => {
    await guest.goto('/contacts')
    await bookLink.click()
    await guest.getByRole('listitem').filter({ hasText: name }).getByRole('link', { name }).click()
  }
  await guest.goto('/contacts')
  await expect(bookLink).toBeVisible()
  await open()
  await expect(guest.getByLabel('Name', { exact: true })).toHaveValue(name)
  await expect(guest.getByText('You can view this contact but not change it.')).toBeVisible()
  await expect(guest.getByRole('button', { name: 'Edit' })).toHaveCount(0)

  expect((await page.request.put(`/contacts/shares/${share.id}`, { data: { role: 'edit' }, headers })).status()).toBeLessThan(300)
  await open()
  await guest.getByRole('button', { name: 'Edit in form' }).click()
  await expect(guest.getByRole('heading', { name: 'Edit contact' })).toBeVisible()
  await guest.getByLabel('Phone', { exact: true }).fill('777')
  await guest.getByRole('button', { name: 'Save', exact: true }).click()
  await expect(guest.getByRole('button', { name: 'Edit in form' })).toBeVisible()
  await expect(guest.getByLabel('Phone', { exact: true })).toHaveValue('777')
  const seen: { phones: { value: string }[] } = await (await page.request.get(`/contacts/books/${shared.id}/cards/s-${tag}`, { headers })).json()
  expect(seen.phones[0]?.value).toBe('777')

  expect((await page.request.delete(`/contacts/shares/${share.id}`, { headers })).status()).toBeLessThan(300)
  await guest.goto('/contacts')
  await expect(guest.getByRole('navigation', { name: 'Contacts navigation' }).getByRole('link', { name: new RegExp(`Team ${tag}`) })).toHaveCount(0)
  await context.close()
})
