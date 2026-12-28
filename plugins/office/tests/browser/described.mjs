import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const shot = (at, name) => process.env.SHOTS && at.page.screenshot({ path: `${process.env.SHOTS}/${name}.png` })


test('an object without a text is found, described and saved', async () => {
  const at = await opened('budget-de.xlsx', '.cells canvas')
  const pane = at.frame.locator('.pane')
  const place = at.frame.getByRole('combobox', { name: 'Namenfeld' })
  await place.fill('A3:C8')
  await place.press('Enter')
  await at.page.keyboard.press('Alt+F1')
  await at.frame.getByRole('tab', { name: 'Diagrammentwurf' }).waitFor()
  await at.tab('Überprüfen')
  await at.press('Barrierefreiheit prüfen')
  const missing = pane.getByRole('button', { name: /Kein Alternativtext/ })
  await missing.first().waitFor()
  await shot(at, 'accessible')
  await missing.first().click()
  const text = pane.getByRole('textbox', { name: 'Beschreibung' })
  await text.fill('Ausgaben je Monat')
  await text.press('Tab')
  await shot(at, 'alttext')
  const saved = await savedFrom(at)
  const names = [1, 2, 3].map((number) => `xl/drawings/drawing${number}.xml`)
  assert.ok(names.some((name) => part(saved, name)?.includes('descr="Ausgaben je Monat"')))
  await pane.getByRole('checkbox', { name: 'Nur Dekoration' }).click()
  await at.frame.locator('.pane input[type=checkbox]:checked').waitFor()
  assert.equal(await text.inputValue(), '')
  await at.page.close()
})
