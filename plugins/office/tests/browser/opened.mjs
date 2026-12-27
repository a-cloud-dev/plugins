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

export async function opened(file, drawn, name = '', words = true, at = '', prepared = async () => {}) {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(8000)
  if (!words) await page.route('**/words/*', (route) => route.fulfill({ body: 'damaged' }))
  await prepared(page)
  const refused = []
  page.on('console', (message) => message.type() === 'error' && refused.push(message.text()))
  await page.goto(`${server.address}/?file=${file}${name && `&name=${name}`}${at && `&at=${encodeURIComponent(at)}`}`)
  const frame = page.frameLocator('iframe')
  await frame.locator(drawn).first().waitFor()
  const tab = (name) => frame.getByRole('tab', { name, exact: true }).click()
  const press = (name) => frame.locator('.panel').getByRole('button', { name, exact: true }).first().click()
  const gone = () => frame.locator('.dialog').waitFor({ state: 'detached' })
  return { page, frame, tab, press, gone, refused }
}

const CALM_MS = 300

export async function savedFrom(at) {
  await at.page.keyboard.press('ControlOrMeta+s')
  return at.frame.locator('body').evaluate(
    (_body, calm) =>
      new Promise((ready) => {
        let since = Date.now()
        const look = setInterval(() => {
          if (window.heard.bar?.state !== 'saved' || !window.uploads.length) since = Date.now()
          if (Date.now() - since < calm) return
          clearInterval(look)
          ready(window.uploads.at(-1))
        }, 20)
      }),
    CALM_MS,
  )
}
