import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const CSS = 96 / 72

async function placeOf(at) {
  for (;;) {
    const box = await at.frame.locator('.caret').boundingBox()
    if (box?.height) return box
  }
}

async function withTable() {
  const at = await opened('blank-de.docx', '.sheet')
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.getByRole('button', { name: 'Tabelle einfügen …' }).click()
  await at.frame.locator('.dialog .filled').click()
  await at.gone()
  await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
  await at.page.keyboard.type('Hafen')
  await at.page.keyboard.press('Home')
  const caret = await placeOf(at)
  return { ...at, left: caret.x, top: caret.y }
}

const grid = (bytes) => [...part(bytes, 'word/document.xml').matchAll(/<w:gridCol w:w="(\d+)"/g)].map(([, wide]) => Number(wide) / 20)
const cursor = ({ frame }) => frame.locator('.pages').evaluate((pages) => pages.style.cursor)

async function lineNear(at, from, to, wanted) {
  for (let step = 0; step < 200; step += 1) {
    const way = (step % 100) / 100
    await at.page.mouse.move(from[0] + (to[0] - from[0]) * way, from[1] + (to[1] - from[1]) * way)
    await at.page.waitForTimeout(10)
    if ((await cursor(at)) === wanted) return { x: from[0] + (to[0] - from[0]) * way, y: from[1] + (to[1] - from[1]) * way }
  }
  return assert.fail(`no line that shows ${wanted}`)
}

const near = (one, other) => Math.abs(one - other) < 2
const sum = (all) => all.reduce((whole, one) => whole + one, 0)

test('a line between two columns is dragged to its place, as one step, and the table keeps its width', async () => {
  const at = await withTable()
  const before = grid(await savedFrom(at))
  const { x, y } = await lineNear(at, [at.left + 40, at.top + 6], [at.left + 200, at.top + 6], 'col-resize')
  await at.page.mouse.down()
  await at.page.mouse.move(x + 40, y, { steps: 5 })
  await at.frame.locator('.table-line.down').waitFor()
  await at.page.mouse.up()
  await at.frame.locator('.table-line').waitFor({ state: 'detached' })
  const after = grid(await savedFrom(at))
  assert.ok(near(after[0], before[0] + 40 / CSS) && near(sum(after), sum(before)), `${before} to ${after}`)
  await at.page.keyboard.press('ControlOrMeta+z')
  assert.deepEqual(grid(await savedFrom(at)), before)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a line under a row makes it higher, and a double press on a column line fits the words', async () => {
  const at = await withTable()
  const under = await lineNear(at, [at.left + 60, at.top + 8], [at.left + 60, at.top + 40], 'row-resize')
  await at.page.mouse.down()
  await at.page.mouse.move(under.x, under.y + 40, { steps: 5 })
  await at.page.mouse.up()
  await at.frame.locator('.table-line').waitFor({ state: 'detached' })
  const saved = await savedFrom(at)
  const higher = part(saved, 'word/document.xml')
  assert.ok(Number(higher.match(/<w:trHeight[^>]*w:val="(\d+)"/)?.[1]) > 800, higher.match(/<w:trHeight[^>]*>/)?.[0])
  const before = grid(saved)
  const { x, y } = await lineNear(at, [at.left + 40, at.top + 6], [at.left + 200, at.top + 6], 'col-resize')
  await at.page.mouse.dblclick(x, y)
  await at.frame.locator('.table-line').waitFor({ state: 'detached' })
  const after = grid(await savedFrom(at))
  assert.ok(after[0] < before[0] - 20 && near(after[1], before[1]), `${before} to ${after}`)
  await at.page.close()
})

const rowsIn = (bytes) => part(bytes, 'word/document.xml').match(/<w:tr[ >]/g).length

test('the plus between two rows and two columns adds one there, each as one step', async () => {
  const at = await withTable()
  const before = await savedFrom(at)
  await lineNear(at, [at.left - 14, at.top + 6], [at.left - 14, at.top + 40], 'pointer')
  await at.frame.locator('.table-plus').waitFor()
  await at.page.mouse.down()
  await at.page.mouse.up()
  await at.frame.locator('.table-plus').waitFor({ state: 'detached' })
  assert.equal(rowsIn(await savedFrom(at)), rowsIn(before) + 1)
  await lineNear(at, [at.left + 40, at.top - 8], [at.left + 200, at.top - 8], 'pointer')
  await at.page.mouse.down()
  await at.page.mouse.up()
  await at.frame.locator('.table-plus').waitFor({ state: 'detached' })
  const more = await savedFrom(at)
  assert.equal(grid(more).length, grid(before).length + 1)
  await at.page.keyboard.press('ControlOrMeta+z')
  await at.page.keyboard.press('ControlOrMeta+z')
  const back = await savedFrom(at)
  assert.deepEqual([rowsIn(back), grid(back)], [rowsIn(before), grid(before)])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
