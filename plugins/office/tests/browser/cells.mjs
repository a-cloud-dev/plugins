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

test('the name of a table is typed in the ribbon, and a name with a space is refused with its reason', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  for (const text of ['Stadt', 'Mainz']) {
    await keyboard.type(text)
    await keyboard.press('Enter')
  }
  await at.frame.getByRole('combobox', { name: 'Namenfeld' }).fill('A1:A2')
  await keyboard.press('Enter')
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.tab('Tabellenentwurf')
  const name = at.frame.getByRole('textbox', { name: 'Tabellenname' })
  const first = await name.inputValue()
  await name.fill('Um satz')
  await keyboard.press('Enter')
  await at.frame.getByText('Dieser Name geht nicht').waitFor()
  assert.equal(await name.inputValue(), first)
  await name.fill('Verworfen')
  await keyboard.press('Escape')
  assert.equal(await name.inputValue(), first)
  await name.fill('Umsatz')
  await keyboard.press('Enter')
  const saved = await savedFrom(at)
  assert.match(part(saved, 'xl/tables/table1.xml'), /displayName="Umsatz"/)
  assert.match(part(saved, 'xl/sharedStrings.xml'), />Stadt</)
  assert.equal(await at.frame.getByText('Eingeben', { exact: true }).count(), 0)
  assert.equal(await name.inputValue(), 'Umsatz')
  await at.page.close()
})

test('a double click on a sheet lets one type its name', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const tab = at.frame.locator('.sheet-tabs [role=tab]')
  await tab.first().dblclick()
  await at.page.waitForTimeout(400)
  await at.page.keyboard.type('Umsatz')
  await at.page.keyboard.press('Enter')
  await tab.filter({ hasText: 'Umsatz' }).waitFor()
  assert.match(part(await savedFrom(at), 'xl/workbook.xml'), /<sheet [^>]*name="Umsatz"/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a series from one cell runs on to its last value', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.page.keyboard.type('5')
  await at.page.keyboard.press('ControlOrMeta+Enter')
  await at.press('Bearbeiten')
  await at.frame.getByRole('button', { name: 'Ausfüllen', exact: true }).last().click()
  await at.frame.getByRole('menuitem', { name: 'Datenreihe …' }).click()
  await at.frame.getByLabel('Endwert (optional)').fill('9')
  await at.page.keyboard.press('Enter')
  await at.gone()
  const sheet = part(await savedFrom(at), 'xl/worksheets/sheet1.xml')
  const column = [...sheet.matchAll(/<c r="A\d+"[^>]*>.*?<v>([\d.]+)<\/v>/g)].map(([, value]) => value)
  assert.deepEqual(column, ['5', '6', '7', '8', '9'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('the time of a sheet is the time on the wall', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.page.keyboard.type('=JETZT()')
  await at.page.keyboard.press('Enter')
  const [, value] = part(await savedFrom(at), 'xl/worksheets/sheet1.xml').match(/<f>NOW\(\)<\/f><v>([\d.]+)</)
  const day = 86_400_000
  const wall = 25_569 + (Date.now() - new Date().getTimezoneOffset() * 60_000) / day
  assert.ok(Math.abs(Number(value) - wall) * day < 120_000, `${value} is not ${wall}`)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
