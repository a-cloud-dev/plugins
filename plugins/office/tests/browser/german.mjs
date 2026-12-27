import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const plain = (file, name) => part(file, name).replace(/<[^>]+>/g, '')

async function until(count, wanted, page) {
  for (let tries = 0; tries < 160 && (await count()) !== wanted; tries += 1) await page.waitForTimeout(50)
  assert.equal(await count(), wanted)
}

test('a wrong German word gets a wave once it is left, a right click mends it', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  const waves = at.frame.locator('.pages .wave')
  await keyboard.type('Die Rechnug und Blorix')
  await until(() => waves.count(), 1, at.page)
  const word = await waves.first().boundingBox()
  await at.page.mouse.click(word.x + word.width / 2, word.y + word.height / 2, { button: 'right' })
  await at.frame.getByRole('menuitem', { name: 'Rechnung', exact: true }).click()
  await until(() => waves.count(), 0, at.page)
  assert.match(plain(await savedFrom(at), 'word/document.xml'), /Die Rechnung und Blorix$/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a right click beside the selection means the word under the pointer', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard, mouse } = at.page
  const waves = at.frame.locator('.pages .wave')
  await keyboard.type('Die Rechnug kam vieleicht an. ')
  await until(() => waves.count(), 2, at.page)
  const [first, second] = [await waves.nth(0).boundingBox(), await waves.nth(1).boundingBox()]
  await mouse.dblclick(first.x + first.width / 2, first.y + first.height / 2)
  await mouse.click(second.x + second.width / 2, second.y + second.height / 2, { button: 'right' })
  await at.frame.getByRole('menuitem', { name: 'vielleicht', exact: true }).click()
  await until(() => waves.count(), 1, at.page)
  await keyboard.press('ControlOrMeta+a')
  await at.frame.locator('.pages .marked').first().waitFor()
  await mouse.click(first.x + first.width / 2, first.y + first.height / 2, { button: 'right' })
  await at.frame.getByRole('menuitem', { name: 'Kopieren' }).waitFor()
  await keyboard.press('Escape')
  assert.equal(await at.frame.locator('.pages .marked').count(), 1)
  await at.page.close()
})

test('F7 walks from mistake to mistake, a word added is known from then on', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  await keyboard.type('Der Zimdal ist fertig. Der Zimdal bleibt vileicht.')
  await keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.locator('.wrong', { hasText: 'Zimdal' }).waitFor()
  await pane.getByRole('button', { name: 'Hinzufügen' }).click()
  await pane.locator('.wrong', { hasText: 'vileicht' }).waitFor()
  await pane.getByRole('button', { name: 'vielleicht', exact: true }).click()
  await pane.getByText('Keine weiteren Fehler gefunden.').waitFor()
  assert.deepEqual(await at.frame.locator('body').evaluate(() => window.heard.words), { word: 'Zimdal', known: true })
  assert.match(plain(await savedFrom(at), 'word/document.xml'), /bleibt vielleicht\.$/)
  await at.page.close()
})

test('own words stand under File, Options and can be taken back', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('Blorix und Haus')
  const waves = at.frame.locator('.pages .wave')
  await at.frame.getByRole('button', { name: 'Datei', exact: true }).or(at.frame.getByRole('tab', { name: 'Datei', exact: true })).first().click()
  await at.frame.getByRole('button', { name: 'Optionen' }).click()
  await at.frame.getByRole('button', { name: 'Blorix entfernen' }).click()
  await at.page.keyboard.press('Escape')
  await until(() => waves.count(), 1, at.page)
  await at.page.close()
})

test('a slide shows its mistakes, the menu and the pane mend them', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  const { keyboard, mouse } = at.page
  await at.tab('Einfügen')
  await at.press('Textfeld')
  const board = await at.frame.locator('.board').boundingBox()
  await mouse.move(board.x + 60, board.y + 40)
  await mouse.down()
  await mouse.move(board.x + 460, board.y + 90, { steps: 4 })
  await mouse.up()
  await keyboard.type('Unsre Umsatzentwiklung und Fehlre ')
  const waves = at.frame.locator('.waves .wave')
  await until(() => waves.count(), 2, at.page)
  const word = await waves.first().boundingBox()
  await mouse.click(word.x + word.width / 2, word.y - 4, { button: 'right' })
  await at.frame.getByRole('menuitem', { name: 'Umsatzentwicklung', exact: true }).click()
  await until(() => waves.count(), 1, at.page)
  await keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.locator('.wrong', { hasText: 'Fehlre' }).waitFor()
  await pane.getByRole('button', { name: 'Fehler', exact: true }).click()
  await pane.getByText('Keine weiteren Fehler gefunden.').waitFor()
  await until(() => waves.count(), 0, at.page)
  assert.match(plain(await savedFrom(at), 'ppt/slides/slide1.xml'), /Umsatzentwicklung und Fehler/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a sheet goes through its wrong words cell by cell', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  for (const text of ['Miete', 'Rechnug März', 'Fahrkostn', 'Rechnug März']) {
    await keyboard.type(text)
    await keyboard.press('Enter')
  }
  await keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.getByText('Steht in 2 Zellen, eine Änderung gilt für alle.').waitFor()
  await pane.getByRole('button', { name: 'Rechnung', exact: true }).click()
  await pane.locator('.wrong', { hasText: 'Fahrkostn' }).waitFor()
  assert.equal(await at.frame.getByRole('combobox', { name: 'Namenfeld' }).inputValue(), 'A3')
  await pane.getByRole('button', { name: 'Alle ignorieren' }).click()
  await pane.getByText('Keine weiteren Fehler gefunden.').waitFor()
  const texts = part(await savedFrom(at), 'xl/sharedStrings.xml')
  assert.match(texts, /Rechnung März/)
  assert.doesNotMatch(texts, /Rechnug/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
