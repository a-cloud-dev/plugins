import { createRequire } from 'node:module'
import { after, before, test as limited } from 'node:test'
import { serve } from './serve.mjs'

const { chromium } = createRequire(import.meta.url)('playwright')

export const test = (name, run) => limited(name, { timeout: 30_000 }, run)

export let server
export let browser

before(async () => {
  server = await serve()
  browser = await chromium.launch()
})
after(async () => {
  await browser.close()
  server.stop()
})

export async function opened(file, drawn, name = '') {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(8000)
  const refused = []
  page.on('console', (message) => message.type() === 'error' && refused.push(message.text()))
  await page.goto(`${server.address}/?file=${file}${name && `&name=${name}`}`)
  const frame = page.frameLocator('iframe')
  await frame.locator(drawn).first().waitFor()
  const tab = (name) => frame.getByRole('tab', { name, exact: true }).click()
  const press = (name) => frame.locator('.panel').getByRole('button', { name, exact: true }).first().click()
  const gone = () => frame.locator('.dialog').waitFor({ state: 'detached' })
  return { page, frame, tab, press, gone, refused }
}
