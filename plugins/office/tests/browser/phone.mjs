import assert from 'node:assert/strict'
import { browser, opened, savedFrom, server, test } from './opened.mjs'
import { part } from './zip.mjs'

const SCREEN = { width: 375, height: 812 }

const extent = (bytes) => Number(part(bytes, 'word/document.xml').match(/<wp:extent cx="(\d+)"/)?.[1] ?? 0) / 12700

async function pulled(at, by) {
  const corner = await at.frame.locator('.object i').nth(4).boundingBox()
  const [x, y] = [corner.x + corner.width / 2, corner.y + corner.height / 2]
  await at.page.mouse.move(x, y)
  await at.page.mouse.down()
  await at.page.mouse.move(x + by, y + by, { steps: 4 })
  await at.page.mouse.up()
}

async function savedWith(at, wanted) {
  for (;;) {
    const bytes = await savedFrom(at)
    if (wanted(extent(bytes))) return Buffer.from(bytes)
    await at.page.waitForTimeout(50)
  }
}

async function withWidePicture() {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('Der Hafen am Morgen')
  await at.page.keyboard.press('Enter')
  await at.tab('Einfügen')
  const chosen = at.page.waitForEvent('filechooser')
  await at.press('Bilder')
  await (await chosen).setFiles(new URL('files/four.png', import.meta.url).pathname)
  await at.frame.locator('.object').waitFor()
  await pulled(at, 150)
  const bytes = await savedWith(at, (width) => width > 400)
  await at.page.close()
  return bytes
}

async function onPhone(bytes) {
  const page = await browser.newPage({ viewport: SCREEN, hasTouch: true })
  page.setDefaultTimeout(8000)
  await page.route('**/templates/blank-de.docx', (route) => route.fulfill({ body: bytes, headers: { 'access-control-allow-origin': '*' } }))
  await page.goto(`${server.address}/?file=blank-de.docx`)
  const frame = page.frameLocator('iframe')
  await frame.locator('.sheet').first().waitFor()
  return { page, frame }
}

test('a wide picture fits a phone, and the file keeps its size', async () => {
  const bytes = await withWidePicture()
  const wide = extent(bytes)
  const at = await onPhone(bytes)
  const object = at.frame.locator('.object')
  while (!(await object.count())) {
    await at.page.touchscreen.tap(120, 130)
    await at.page.waitForTimeout(200)
  }
  const box = await object.boundingBox()
  assert.ok(box.width > 250 && box.x >= 0 && box.x + box.width <= SCREEN.width, JSON.stringify(box))
  const across = await at.frame.locator('.paper').evaluate((paper) => [paper.scrollWidth, paper.parentElement.scrollWidth, innerWidth])
  assert.ok(across.every((side) => side <= SCREEN.width), JSON.stringify(across))
  await pulled(at, -box.width / 2)
  const half = extent(await savedWith(at, (width) => width > 0))
  assert.ok(Math.abs(half / wide - 0.5) < 0.03, `${half} of ${wide}`)
  await at.page.close()
})
