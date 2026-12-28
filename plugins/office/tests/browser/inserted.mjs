import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const now = new Date()
const shown = (locale, options) => new Intl.DateTimeFormat(locale, options).format(now)

test('what is put into a German document speaks German, and every date of the menu gets in', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const chosen = async (menu, item) => {
    await at.press(menu)
    await at.frame.getByRole('menuitem', { name: item, exact: true }).click()
    await at.frame.getByRole('menuitem').first().waitFor({ state: 'detached' })
    await at.page.keyboard.press('ControlOrMeta+End')
  }
  await at.tab('Einfügen')
  await at.press('Datum und Uhrzeit')
  const dates = await at.frame.getByRole('menuitem').allTextContents()
  await at.page.keyboard.press('Escape')
  assert.equal(dates.length, 6)
  assert.ok(dates.includes(shown('de', { day: 'numeric', month: 'long', year: 'numeric' })), dates.join())
  for (const date of dates) await chosen('Datum und Uhrzeit', date)
  await chosen('Schaubild', 'Matrix')
  await chosen('Diagramm', 'Säule')
  await at.press('Schmucktext')
  const textOf = (bytes) => part(bytes, 'word/document.xml').replace(/<[^>]*>/g, '')
  let saved = await savedFrom(at)
  for (let tries = 0; tries < 50 && !textOf(saved).includes('Dein Text'); tries += 1) {
    await at.page.waitForTimeout(100)
    saved = await savedFrom(at)
  }
  const text = textOf(saved)
  assert.ok(text.includes(dates.join('')), text)
  assert.ok(text.includes('Dein Text'), text)
  const chart = part(saved, 'word/charts/chart1.xml')
  for (const word of ['Diagrammtitel', '1. Quartal', 'Datenreihe 3']) assert.ok(chart.includes(word), word)
  assert.ok(part(saved, 'word/diagrams/data1.xml').includes('Schwächen'))
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('what is typed at once after a choice in a menu arrives', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.tab('Einfügen')
  await at.press('Datum und Uhrzeit')
  const date = at.frame.getByRole('menuitem').first()
  const chosen = await date.textContent()
  await date.evaluate((entry) => entry.click())
  await at.page.keyboard.type('sofort')
  await at.frame.locator('body').evaluate(() => new Promise((done) => setTimeout(done, 100)))
  const text = part(await savedFrom(at), 'word/document.xml').replace(/<[^>]*>/g, '')
  assert.ok(text.includes(`${chosen}sofort`), text)
  await at.page.close()
})

test('a picture, a shape and a diagram each bring the tab with what one can do with them', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const tabs = at.frame.locator('.ribbon .context')
  const buttons = at.frame.locator('.panel')
  const chosen = async (menu, item) => {
    await at.tab('Einfügen')
    await at.press(menu)
    await at.frame.getByRole('menuitem', { name: item, exact: true }).click()
    await tabs.first().waitFor()
  }
  await chosen('Schaubild', 'Matrix')
  assert.deepEqual(await tabs.allTextContents(), ['Format'])
  await at.tab('Format')
  await buttons.getByRole('button', { name: 'Alternativtext' }).waitFor()
  assert.equal(await buttons.getByRole('button', { name: 'Zuschneiden' }).count(), 0)

  await at.page.keyboard.press('ControlOrMeta+End')
  await at.tab('Einfügen')
  const chooser = at.page.waitForEvent('filechooser')
  await at.press('Bilder')
  await (await chooser).setFiles(new URL('files/four.png', import.meta.url).pathname)
  await tabs.getByText('Bildformat').waitFor()
  assert.deepEqual(await tabs.allTextContents(), ['Bildformat'])

  await at.page.keyboard.press('Alt+q')
  await at.page.keyboard.type('Rechteck')
  await at.frame.getByRole('option').first().click()
  await tabs.getByText('Formformat').waitFor()
  assert.deepEqual(await tabs.allTextContents(), ['Formformat'])
  await at.tab('Formformat')
  await buttons.getByRole('button', { name: 'Fülleffekt' }).waitFor()
  await buttons.getByRole('button', { name: 'Alternativtext' }).waitFor()
  assert.equal(await buttons.getByRole('button', { name: 'Bild ändern' }).count(), 0)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
