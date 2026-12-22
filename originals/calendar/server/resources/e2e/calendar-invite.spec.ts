import { expect, test, type Page } from '@playwright/test'
import { signIn, unique } from './helpers'

test.skip(process.env.E2E_REAL !== '1', 'needs the real server')
test.use({ locale: 'en-US', timezoneId: 'Europe/Berlin' })

const PASSWORD = 'another-long-password'

async function headers(page: Page): Promise<Record<string, string>> {
  const cookie = (await page.context().cookies()).find((entry) => entry.name === 'XSRF-TOKEN')
  if (!cookie) throw new Error('no XSRF cookie')
  return { Accept: 'application/json', 'X-XSRF-TOKEN': decodeURIComponent(cookie.value) }
}

async function createUser(admin: Page, username: string, name: string, email: string | null): Promise<void> {
  await admin.goto('/admin/users')
  await admin.getByRole('button', { name: 'Add user' }).click()
  const create = admin.getByRole('dialog', { name: 'Add user' })
  await create.getByLabel('Full name').fill(name)
  await create.getByLabel('Username').fill(username)
  if (email) await create.getByLabel('Email address').fill(email)
  await create.getByLabel('Password').fill(PASSWORD)
  await create.getByRole('button', { name: 'Create user' }).click()
  await expect(admin.getByRole('row', { name: new RegExp(username) })).toBeVisible()
}

type Wire = { id: string; title: string; participants: Record<string, { email: string; participationStatus: string }> }

async function stored(page: Page, title: string): Promise<Wire[]> {
  const from = Date.now() - 86_400_000
  const to = Date.now() + 30 * 86_400_000
  const range: { events: Wire[] } = await (await page.request.get(`/calendar/events?from=${from}&to=${to}`, { headers: await headers(page) })).json()
  return range.events.filter((event) => event.title === title)
}

for (const withEmail of [true, false]) {
test(`an invitation reaches a real account ${withEmail ? 'with' : 'without'} an email, who answers it on the start page`, async ({ page, browser }) => {
  await signIn(page)
  const username = unique('guest').replace(' ', '-')
  const tag = username.slice(-6)
  const name = withEmail ? `Gina${tag} Guest` : `Gabi${tag} Guest`
  await createUser(page, username, name, withEmail ? `${username}@example.org` : null)
  const title = unique('Planung')

  await page.goto('/calendar')
  await page.getByRole('button', { name: 'New', exact: true }).click()
  await page.getByRole('menuitem', { name: 'Event' }).click()
  await page.getByPlaceholder('Add title and time').fill(title)
  await page.getByRole('button', { name: 'More options' }).click()
  await page.getByPlaceholder('Add guests').fill(name.split(' ')[0] ?? name)
  await page.getByRole('button', { name: new RegExp(name) }).click()
  await expect(page.getByText(name)).toBeVisible()
  await page.getByRole('button', { name: 'Save' }).click()
  await expect.poll(async () => (await stored(page, title)).length).toBe(1)

  const origin = new URL(page.url()).origin
  const context = await browser.newContext({ baseURL: origin, locale: 'en-US', storageState: { cookies: [], origins: [] } })
  const guest = await context.newPage()
  await guest.goto('/login')
  await guest.getByLabel('Username or email').fill(username)
  await guest.getByLabel('Password', { exact: true }).fill(PASSWORD)
  await guest.getByRole('button', { name: 'Sign in', exact: true }).click()
  await expect(guest).toHaveURL(/\/(files|home)/)
  await guest.goto('/home')
  await expect(guest.getByText(title).first()).toBeVisible()
  await guest.getByRole('button', { name: 'Accept' }).click()
  await expect(guest.getByRole('button', { name: 'Accept' })).toHaveCount(0)

  await expect
    .poll(async () => {
      const event = (await stored(page, title))[0]
      return Object.values(event?.participants ?? {})
        .filter((participant) => participant.email.toLowerCase() !== 'admin')
        .map((participant) => participant.participationStatus)
    })
    .toEqual(['accepted'])
  await context.close()
})
}
