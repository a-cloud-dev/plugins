import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const ROWS = [
  ['Ort', 'Art', 'Zahl'],
  ['Kiel', 'Boot', '3'],
  ['Bonn', 'Kahn', '4'],
  ['Kiel', 'Kahn', '5'],
]

async function withPivot() {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const box = at.frame.getByRole('combobox', { name: 'Namenfeld' })
  const go = async (cell) => {
    await box.fill(cell)
    await box.press('Enter')
  }
  const write = async (cell, text) => {
    await go(cell)
    await at.page.keyboard.type(text)
    await at.page.keyboard.press('Enter')
  }
  for (const [row, texts] of ROWS.entries()) for (const [column, text] of texts.entries()) await write(`${'ABC'[column]}${row + 1}`, text)
  await write('E6', 'bleibt')
  await go('A1:C4')
  await at.tab('Einfügen')
  await at.press('PivotTable')
  await at.frame.locator('.dialog label', { hasText: /^Ort/ }).locator('select').selectOption('here')
  await at.frame.locator('.dialog label', { hasText: /^Zelle/ }).locator('input').fill('E1')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.gone()
  await go('E2')
  await at.frame.getByRole('tab', { name: 'PivotTable', exact: true }).waitFor()
  return { ...at, go }
}

const words = (bytes) => part(bytes, 'xl/sharedStrings.xml')

test('cells the PivotTable would cover are replaced only after a question', async () => {
  const at = await withPivot()
  const second = at.frame.getByRole('checkbox', { name: 'Art' })
  await second.click()
  await at.frame.getByText('Möchtest du sie ersetzen?').waitFor()
  await at.frame.locator('.dialog').getByRole('button', { name: 'Abbrechen' }).click()
  await at.gone()
  assert.equal(await second.isChecked(), false)
  assert.match(words(await savedFrom(at)), /bleibt/)
  await second.click()
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.gone()
  await at.frame.getByRole('checkbox', { name: 'Art', checked: true }).waitFor()
  assert.doesNotMatch(words(await savedFrom(at)), /bleibt/)
  await at.page.keyboard.press('ControlOrMeta+z')
  assert.match(words(await savedFrom(at)), /bleibt/)
  await at.page.close()
})

test('the menus of the PivotTable tab mark what holds now', async () => {
  const at = await withPivot()
  await at.tab('PivotTable')
  for (const [menu, before, after] of [
    ['Gesamtergebnisse', 'Zeilen und Spalten', 'Keine'],
    ['Berichtslayout', 'Kurzformat', 'Tabellenformat'],
  ]) {
    await at.press(menu)
    await at.frame.getByRole('menuitemcheckbox', { name: before, checked: true }).waitFor()
    await at.frame.getByRole('menuitemcheckbox', { name: after }).click()
    await at.press(menu)
    await at.frame.getByRole('menuitemcheckbox', { name: after, checked: true }).waitFor()
    await at.page.keyboard.press('Escape')
  }
  await at.press('Formate')
  const looks = at.frame.locator('.looks button[aria-pressed=true]')
  await looks.waitFor()
  assert.equal(await looks.evaluate((look) => getComputedStyle(look).outlineStyle), 'solid')
  await at.page.close()
})
