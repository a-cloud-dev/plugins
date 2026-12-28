import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const refOf = (bytes) => part(bytes, 'xl/tables/table1.xml').match(/<table [^>]*?ref="([^"]*)"/)[1]
const namesOf = (bytes) => [...part(bytes, 'xl/tables/table1.xml').matchAll(/<tableColumn [^>]*?name="([^"]*)"/g)].map(([, name]) => name)

async function choose(at, range) {
  await at.frame.getByRole('combobox', { name: 'Namenfeld' }).fill(range)
  await at.page.keyboard.press('Enter')
}

async function withTable(range, texts) {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  for (const [cell, text] of texts) {
    await choose(at, cell)
    await at.page.keyboard.type(text)
    await at.page.keyboard.press('Enter')
  }
  await choose(at, range)
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
  await at.frame.locator('.table-grip').waitFor()
  return at
}

const COLUMN = 64

async function markLeft(at, before) {
  while ((await at.frame.locator('.table-grip').boundingBox())?.x > before.x - COLUMN / 2) await at.page.waitForTimeout(20)
}

async function pulled(at, right, down) {
  const mark = await at.frame.locator('.table-grip').boundingBox()
  const [x, y] = [mark.x + mark.width - 2, mark.y + mark.height - 2]
  await at.page.mouse.move(x, y)
  await at.page.mouse.down()
  await at.page.mouse.move(x + right, y + down, { steps: 5 })
  await at.page.mouse.up()
}

test('a table grows and shrinks by the mark in its corner, and one step back undoes it', async () => {
  const at = await withTable('A1:B2', [['A1', 'Stadt'], ['B1', 'Hafen'], ['A2', 'Kiel'], ['B2', 'ja'], ['C1', 'Boote']])
  await choose(at, 'A2')
  await pulled(at, 40, 30)
  const grown = await savedFrom(at)
  assert.deepEqual([refOf(grown), namesOf(grown)], ['A1:C4', ['Stadt', 'Hafen', 'Boote']])
  await pulled(at, -100, -200)
  assert.equal(refOf(await savedFrom(at)), 'A1:B2')
  await at.page.keyboard.press('ControlOrMeta+z')
  assert.equal(refOf(await savedFrom(at)), 'A1:C4')
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('the mark of a table and the one that fills stay apart when the whole table is chosen', async () => {
  const at = await withTable('A1:A3', [['A1', 'Zahl'], ['A2', '1'], ['A3', '2']])
  await choose(at, 'A2:A3')
  await pulled(at, 0, 45)
  assert.equal(refOf(await savedFrom(at)), 'A1:A5')
  assert.doesNotMatch(part(await savedFrom(at), 'xl/worksheets/sheet1.xml'), /r="A5"[^>]*><v>/)
  await at.page.close()
})

test('a table does not grow over another one, and says why', async () => {
  const at = await withTable('A1:A2', [['A1', 'Stadt'], ['A2', 'Kiel'], ['B1', 'Boote'], ['B2', '3']])
  await choose(at, 'B1:B2')
  await at.frame.locator('.table-grip').waitFor({ state: 'detached' })
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.frame.locator('.dialog').waitFor({ state: 'detached' })
  await at.frame.locator('.table-grip').waitFor()
  const other = await at.frame.locator('.table-grip').boundingBox()
  await choose(at, 'A2')
  await markLeft(at, other)
  await pulled(at, 60, 0)
  await at.frame.getByText('Hier ist schon eine Tabelle.').waitFor()
  assert.equal(refOf(await savedFrom(at)), 'A1:A2')
  await at.page.close()
})
