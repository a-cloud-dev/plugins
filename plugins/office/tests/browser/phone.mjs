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

test('after a tap on a cell the keys of a keyboard go into it', async () => {
  const context = await browser.newContext({ viewport: SCREEN, hasTouch: true })
  const page = await context.newPage()
  await page.goto(`${server.address}/?file=blank-de.xlsx`)
  const frame = page.frameLocator('iframe')
  const name = frame.getByRole('combobox', { name: 'Namenfeld' })
  const cells = await frame.locator('.cells canvas').first().boundingBox()
  const tap = async () => {
    await page.touchscreen.tap(cells.x + 140, cells.y + 135)
    await page.waitForTimeout(200)
  }
  while ((await name.inputValue()) !== 'B6') await tap()
  await page.keyboard.type('und Mara')
  await page.keyboard.press('Enter')
  await page.waitForTimeout(300)
  assert.equal(await name.inputValue(), 'B7')
  await tap()
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('ArrowUp')
  await page.waitForTimeout(300)
  assert.deepEqual([await name.inputValue(), await frame.locator('.formula-bar textarea').first().inputValue()], ['B6', 'und Mara'])
  await context.close()
})

test('a tap beside a grip chooses the cell under it, a pull at the grip widens the choice', async () => {
  const context = await browser.newContext({ viewport: SCREEN, hasTouch: true })
  const page = await context.newPage()
  await page.goto(`${server.address}/?file=blank-de.xlsx`)
  const frame = page.frameLocator('iframe')
  const name = frame.getByRole('combobox', { name: 'Namenfeld' })
  const reached = async (cell) => {
    for (let n = 0; n < 40 && (await name.inputValue()) !== cell; n++) await page.waitForTimeout(50)
    assert.equal(await name.inputValue(), cell)
  }
  await frame.locator('.grip').last().waitFor()
  const go = async (cell) => {
    await name.fill(cell)
    await page.keyboard.press('Enter')
    await reached(cell)
    await page.waitForTimeout(200)
    return frame.locator('.grip').last().boundingBox()
  }
  for (const [right, down, cell] of [[10, 10, 'C4'], [-10, 10, 'B4'], [10, -10, 'C3']]) {
    const grip = await go('B3')
    await page.touchscreen.tap(grip.x + grip.width / 2 + right, grip.y + grip.height / 2 + down)
    await reached(cell)
  }
  const grip = await go('B3')
  const touch = await context.newCDPSession(page)
  const [x, y] = [grip.x + grip.width / 2, grip.y + grip.height / 2]
  await touch.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] })
  for (let n = 1; n <= 6; n++) await touch.send('Input.dispatchTouchEvent', { type: 'touchMove', touchPoints: [{ x: x + n * 8, y: y + n * 8 }] })
  await touch.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await page.waitForTimeout(300)
  await page.keyboard.press('Delete')
  await frame.locator('.grip').last().waitFor()
  const wide = await frame.locator('.grip').last().boundingBox()
  assert.ok(wide.x > grip.x + 30 && wide.y > grip.y + 15, JSON.stringify([grip, wide]))
  await context.close()
})

test('the commands make room as soon as one writes into a pane on a phone', async () => {
  const at = await opened('budget-de.xlsx', '.cells canvas')
  await at.page.setViewportSize(SCREEN)
  await at.tab('Überprüfen')
  await at.press('Neuer Kommentar')
  const card = at.frame.locator('.cell-card textarea')
  await card.waitFor()
  await at.frame.locator('.panel').waitFor({ state: 'detached' })
  await at.page.keyboard.type('Bitte prüfen')
  assert.equal(await card.inputValue(), 'Bitte prüfen')
  await at.page.close()
})
