import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const NUMBERS = [
  ['3', '-1', '5'],
  ['2', '8', '4'],
]

async function withSparklines() {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const box = at.frame.getByRole('combobox', { name: 'Namenfeld' })
  const go = async (cell) => {
    await box.fill(cell)
    await box.press('Enter')
  }
  for (const [row, values] of NUMBERS.entries()) {
    for (const [column, value] of values.entries()) {
      await go(`${'ABC'[column]}${row + 1}`)
      await at.page.keyboard.type(value)
      await at.page.keyboard.press('Enter')
    }
  }
  await go('A1:C2')
  await at.tab('Einfügen')
  await at.press('Sparklines')
  await at.frame.getByRole('menuitem', { name: 'Linie' }).click()
  await at.frame.getByLabel('Positionsbereich').fill('E1:E2')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.gone()
  await savedFrom(at)
  await go('E1')
  await at.frame.getByRole('tab', { name: 'Sparkline', exact: true }).waitFor()
  await at.tab('Sparkline')
  return at
}

const mark = async (at, name) => {
  await at.frame.getByRole('checkbox', { name }).click()
  await at.frame.getByRole('checkbox', { name, checked: true }).waitFor()
}

const group = async (at) => part(await savedFrom(at), 'xl/worksheets/sheet1.xml').match(/<x14:sparklineGroup .*<\/x14:sparklineGroup>/)?.[0] ?? ''

test('sparklines get another type, colour and marked points, and go again', async () => {
  const at = await withSparklines()
  assert.match(await group(at), /<xm:sqref>E1<.*<xm:sqref>E2</)
  await mark(at, 'Höchstpunkt')
  await mark(at, 'Markierungen')
  assert.match(await group(at), /high="1".*markers="1"/)
  await at.press('Säule')
  await at.frame.getByRole('checkbox', { name: 'Markierungen' }).waitFor({ state: 'detached' })
  assert.match(await group(at), /type="column"/)
  await at.press('Löschen')
  await at.frame.getByRole('menuitem', { name: 'Ausgewählte Sparklinegruppen löschen' }).click()
  await at.frame.getByRole('tab', { name: 'Sparkline', exact: true }).waitFor({ state: 'detached' })
  assert.equal(await group(at), '')
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('the data of sparklines are edited, and a place that does not fit is explained', async () => {
  const at = await withSparklines()
  await at.press('Daten bearbeiten')
  const range = at.frame.getByLabel('Datenbereich')
  assert.equal(await range.inputValue(), 'A1:C2')
  await range.fill('A1:B2')
  await at.frame.getByLabel('Positionsbereich').fill('E1:E5')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.frame.getByText('Der Positionsbereich braucht').waitFor()
  await at.frame.getByLabel('Positionsbereich').fill('E1:E2')
  await at.frame.locator('.dialog button[type=submit]').click()
  await at.gone()
  assert.match(await group(at), /A1:B1<.*A2:B2</)
  await at.page.close()
})
