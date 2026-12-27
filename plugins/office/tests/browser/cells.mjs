import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

async function withTable() {
  const at = await opened('blank-de.docx', '.sheet')
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.locator('.table-grid [data-size="3 3"]').click()
  for (const letter of 'abcdefghi') {
    await at.page.keyboard.type(letter)
    if (letter !== 'i') await at.page.keyboard.press('Tab')
  }
  for (let step = 0; step < 7; step += 1) await at.page.keyboard.press('Shift+Tab')
  return at
}

async function rows(at) {
  const text = part(await savedFrom(at), 'word/document.xml')
  return [...text.matchAll(/<w:tr[ >].*?<\/w:tr>/gs)].map(([row]) => [...row.matchAll(/<w:tc>.*?<\/w:tc>/gs)].map(([cell]) => [...cell.matchAll(/<w:t[^>]*>([^<]*)</g)].map(([, word]) => word).join('')).join(','))
}

test('a cell of a table is deleted and those below move up', async () => {
  const at = await withTable()
  await at.tab('Tabellenlayout')
  await at.press('Löschen')
  await at.frame.getByRole('menuitem', { name: 'Zellen …' }).click()
  const dialog = at.frame.locator('.dialog')
  await dialog.locator('select').selectOption({ label: 'Zellen, Rest nach oben verschieben' })
  await dialog.locator('button.primary, button[type=submit]').first().click()
  await at.gone()
  assert.deepEqual(await rows(at), ['a,e,c', 'd,h,f', 'g,,i'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a column is as wide as the part of a character that was typed', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.press('Format')
  await at.frame.getByRole('menuitem', { name: 'Spaltenbreite …' }).click()
  await at.frame.locator('.dialog input').first().fill('8,43')
  await at.page.keyboard.press('Enter')
  await at.gone()
  const [, width] = part(await savedFrom(at), 'xl/worksheets/sheet1.xml').match(/<col [^>]*width="([\d.]+)"/)
  assert.ok(Math.abs(Number(width) - 8.43) < 1, `the file says ${width}`)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
