import assert from 'node:assert/strict'
import { browser, savedFrom, server, test } from './opened.mjs'
import { centred, grid, rowsIn, text, withTable } from './table.mjs'

const CSS = 96 / 72
const [ROWS, COLUMNS] = [2, 5]
const CELLS = ROWS * COLUMNS

const middle = (box) => [box.x + box.width / 2, box.y + box.height / 2]

async function marked(at, count) {
  while ((await at.frame.locator('.marked').count()) !== count) await at.page.waitForTimeout(20)
}

test('the mark at the corner chooses the whole table, and Delete empties it', async () => {
  const at = await withTable()
  await at.page.mouse.move(at.left + 60, at.top + 6)
  const corner = at.frame.locator('.table-corner')
  await corner.waitFor()
  const [x, y] = middle(await corner.boundingBox())
  await at.page.mouse.move(x, y, { steps: 4 })
  await corner.waitFor()
  await at.page.mouse.click(x, y)
  await marked(at, CELLS)
  await at.page.keyboard.press('Delete')
  const empty = await savedFrom(at)
  assert.ok(!text(empty).includes('Hafen') && grid(empty).length === COLUMNS)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('the table is dragged elsewhere by the mark at its corner', async () => {
  const at = await withTable()
  await savedFrom(at)
  await at.page.mouse.move(at.left + 60, at.top + 6)
  const corner = at.frame.locator('.table-corner')
  await corner.waitFor()
  const [x, y] = middle(await corner.boundingBox())
  await at.page.mouse.move(x, y, { steps: 4 })
  await at.page.mouse.down()
  await at.page.mouse.move(x + 60, y + 120, { steps: 6 })
  await at.frame.locator('.table-line.box').waitFor()
  await at.page.mouse.up()
  await at.frame.locator('.table-line').waitFor({ state: 'detached' })
  const saved = text(await savedFrom(at))
  assert.ok(saved.includes('<w:tblpPr'), saved.slice(saved.indexOf('<w:tbl>'), saved.indexOf('<w:tblGrid')))
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a press above a column chooses it, dragging on takes the next one, and beside a row the row', async () => {
  const at = await withTable()
  const [wide] = grid(await savedFrom(at))
  await at.page.mouse.move(at.left + 40, at.top - 4)
  await at.page.waitForTimeout(150)
  await at.page.mouse.down()
  await marked(at, ROWS)
  await at.page.mouse.move(at.left + 40 + wide * CSS, at.top - 4, { steps: 5 })
  await marked(at, 2 * ROWS)
  await at.page.mouse.up()
  await at.page.keyboard.press('ControlOrMeta+e')
  const chosen = centred(await savedFrom(at))
  assert.deepEqual(chosen, chosen.map((_, cell) => cell % COLUMNS < 2))
  await at.page.mouse.move(at.left - 24, at.top + 8)
  await at.page.waitForTimeout(150)
  await at.page.mouse.down()
  await at.page.mouse.up()
  await marked(at, COLUMNS)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

async function onPhone(bytes) {
  const page = await browser.newPage({ viewport: { width: 375, height: 812 }, hasTouch: true })
  page.setDefaultTimeout(8000)
  await page.route('**/templates/blank-de.docx', (route) => route.fulfill({ body: bytes, headers: { 'access-control-allow-origin': '*' } }))
  await page.goto(`${server.address}/?file=blank-de.docx`)
  const frame = page.frameLocator('iframe')
  await frame.locator('.sheet').first().waitFor()
  const touch = await page.context().newCDPSession(page)
  const send = (type, x, y) => touch.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] })
  return { page, frame, send }
}

async function pulled(at, kind, byX, byY) {
  const [x, y] = middle(await at.frame.locator(`.table-knob.${kind}`).boundingBox())
  await at.send('touchStart', x, y)
  for (let step = 1; step <= 5; step += 1) await at.send('touchMove', x + (byX * step) / 5, y + (byY * step) / 5)
  await at.send('touchEnd')
}

async function tappedUntil(at, x, from, isDone) {
  for (let y = from; !(await isDone()); y += 8) {
    assert.ok(y < 600, 'the marks did not follow the caret')
    await at.page.touchscreen.tap(x, y)
    await at.page.waitForTimeout(150)
  }
}

test('on a phone the caret in a table brings marks a finger can hit: drag, add, choose', async () => {
  const made = await withTable()
  const bytes = Buffer.from(await savedFrom(made))
  await made.page.close()
  const at = await onPhone(bytes)
  const paper = await at.frame.locator('.sheet').first().boundingBox()
  const knobs = at.frame.locator('.table-knob')
  await tappedUntil(at, paper.x + 60, paper.y + 20, () => knobs.count())
  const { x, y } = await at.frame.locator('.table-knob.column').boundingBox()
  await tappedUntil(at, paper.x + 60, y + 130, async () => !(await knobs.count()))
  await at.page.touchscreen.tap(paper.x + 170, y + 45)
  await knobs.first().waitFor()
  assert.ok((await at.frame.locator('.table-knob.column').boundingBox()).x > x + 40, 'the marks stayed at the first column')
  await at.page.touchscreen.tap(paper.x + 60, y + 45)
  while ((await at.frame.locator('.table-knob.column').boundingBox())?.x !== x) await at.page.waitForTimeout(20)
  const sizes = await knobs.evaluateAll((all) => all.map((one) => [one.offsetWidth, one.offsetHeight]))
  assert.deepEqual(sizes, Array(5).fill([44, 44]))
  await pulled(at, 'column', 20, 0)
  const wider = await savedFrom(at)
  const whole = (all) => grid(all).reduce((sum, one) => sum + one, 0)
  assert.ok(grid(wider)[0] > grid(bytes)[0] + 10 && Math.abs(whole(wider) - whole(bytes)) < 2, `${grid(bytes)} to ${grid(wider)}`)
  await at.frame.locator('.table-line').waitFor({ state: 'detached' })
  await pulled(at, 'row', 0, 40)
  const higher = text(await savedFrom(at)).match(/<w:trHeight[^>]*w:val="(\d+)"/)?.[1]
  assert.ok(Number(higher) > 700 && Number(higher) < 1300, higher)
  await at.page.touchscreen.tap(...middle(await at.frame.locator('.table-knob.addRow').boundingBox()))
  while (rowsIn(await savedFrom(at)) !== rowsIn(bytes) + 1) await at.page.waitForTimeout(20)
  await at.page.touchscreen.tap(...middle(await at.frame.locator('.table-knob.whole').boundingBox()))
  await marked(at, CELLS + COLUMNS)
  await at.page.close()
})
