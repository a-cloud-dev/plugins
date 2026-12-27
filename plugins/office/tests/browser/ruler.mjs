import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const drag = async (page, from, by) => {
  const box = await from.boundingBox()
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2]
  await page.mouse.move(x, y)
  await page.mouse.down()
  await page.mouse.move(x + by[0], y + by[1], { steps: 4 })
  await page.mouse.up()
}

test('tab stops are set on the ruler, moved, pulled off and given leaders in the window', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const ruler = at.frame.locator('.ruler:not(.side) > div')
  const box = await ruler.boundingBox()
  await at.page.mouse.click(box.x + 300, box.y + 14)
  await at.frame.getByRole('slider', { name: 'Tabstopp, Links' }).waitFor()
  await at.frame.getByRole('button', { name: 'Neue Tabstopps: Links' }).click()
  await at.frame.getByRole('button', { name: 'Neue Tabstopps: Zentriert' }).click()
  await at.page.mouse.click(box.x + 500, box.y + 14)
  const right = at.frame.getByRole('slider', { name: 'Tabstopp, Rechts' })
  await right.waitFor()
  const before = Number(await right.getAttribute('aria-valuenow'))
  await drag(at.page, right, [38, 0])
  await at.frame.locator(`[aria-label="Tabstopp, Rechts"][aria-valuenow="${before + 1}"]`).waitFor()
  await drag(at.page, at.frame.getByRole('slider', { name: 'Tabstopp, Links' }), [0, 60])
  await at.frame.getByRole('slider', { name: 'Tabstopp, Links' }).waitFor({ state: 'detached' })
  await right.dblclick()
  await at.frame.getByLabel('Füllzeichen').selectOption('dot')
  await at.frame.getByRole('button', { name: 'OK' }).click()
  await at.gone()
  const document = part(await savedFrom(at), 'word/document.xml')
  assert.equal(document.match(/<w:tab [^>]*w:pos/g).length, 1)
  assert.match(document, /<w:tab (?=[^>]*w:val="(right|end)")(?=[^>]*w:leader="dot")/)
  assert.deepEqual(at.refused, [])
})

test('margins are pulled on both rulers, one press of undo takes one of them back', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const value = (name) => at.frame.getByRole('slider', { name }).getAttribute('aria-valuenow').then(Number)
  const [top, left] = [await value('Oberer Seitenrand'), await value('Linker Seitenrand')]
  const quarter = (value) => Math.round(value * 4) / 4
  const reaches = (name, wanted) => at.frame.locator(`[aria-label="${name}"][aria-valuenow="${wanted}"]`).waitFor()
  await drag(at.page, at.frame.getByRole('slider', { name: 'Oberer Seitenrand' }), [0, 38])
  await reaches('Oberer Seitenrand', quarter(top + 1))
  await drag(at.page, at.frame.getByRole('slider', { name: 'Linker Seitenrand' }), [-38, 0])
  await reaches('Linker Seitenrand', quarter(left - 1))
  await at.frame.locator('.typing').focus()
  await at.page.keyboard.press('ControlOrMeta+z')
  await reaches('Linker Seitenrand', left)
  assert.equal(await value('Oberer Seitenrand'), quarter(top + 1))
  await at.frame.getByRole('slider', { name: 'Unterer Seitenrand' }).focus()
  await at.page.keyboard.press('ArrowUp')
  assert.deepEqual(at.refused, [])
})
