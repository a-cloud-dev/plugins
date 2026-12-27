import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const HEADS = [44, 22]

async function preview(file) {
  const at = await opened(file, '.cells canvas')
  await at.tab('Ansicht')
  await at.press('Umbruchvorschau')
  return at
}

async function cursors(at, from, step, count) {
  const box = await at.frame.locator('.cells-scroll').boundingBox()
  const found = []
  for (let index = 0; index < count; index += 1) {
    const [x, y] = [box.x + from[0] + step[0] * index, box.y + from[1] + step[1] * index]
    await at.page.mouse.move(x, y)
    const cursor = await at.frame.locator('.cells-scroll').evaluate((node) => node.style.cursor)
    if (cursor.endsWith('s-resize') || cursor.endsWith('w-resize')) found.push({ x, y, cursor })
  }
  return found
}

async function pull(at, { x, y }, dx, dy) {
  await at.page.mouse.move(x, y)
  await at.page.mouse.down()
  await at.page.mouse.move(x + dx, y + dy, { steps: 4 })
  await at.page.mouse.up()
}

const areaIn = (book) => book.match(/_xlnm\.Print_Area"[^>]*>([^<]*)</)?.[1] ?? null

test('the edge of what is printed is pulled in the page break preview', async () => {
  const at = await preview('budget-de.xlsx')
  const lines = await cursors(at, [HEADS[0] + 60, HEADS[1] + 30], [0, 6], 110)
  assert.ok(lines.length, 'no line to pull')
  const lowest = lines.at(-1)
  assert.equal(lowest.cursor, 'ns-resize')
  await pull(at, lowest, 0, -90)
  const file = await savedFrom(at)
  assert.match(areaIn(part(file, 'xl/workbook.xml')) ?? '', /\$A\$1:\$[A-Z]+\$\d+$/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a set page break follows the pointer and is written into the file', async () => {
  const at = await preview('blank-de.xlsx')
  const cell = async (name) => {
    await at.frame.getByRole('combobox', { name: 'Namenfeld' }).fill(name)
    await at.page.keyboard.press('Enter')
  }
  await cell('A1:C40')
  await at.page.keyboard.type('Tee')
  await at.page.keyboard.press('ControlOrMeta+Enter')
  await cell('A12')
  await at.tab('Seitenlayout')
  await at.press('Umbrüche')
  await at.frame.getByRole('menuitem', { name: 'Seitenumbruch einfügen' }).click()
  await cell('E3')
  const lines = await cursors(at, [HEADS[0] + 60, HEADS[1] + 30], [0, 4], 120)
  await pull(at, lines[0], 0, 62)
  const sheet = part(await savedFrom(at), 'xl/worksheets/sheet1.xml')
  const breaks = [...(sheet.match(/<rowBreaks.*?<\/rowBreaks>/s)?.[0] ?? '').matchAll(/id="(\d+)"/g)].map(([, line]) => Number(line))
  assert.equal(breaks.length, 1)
  assert.ok(breaks[0] === 14, String(breaks))
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
