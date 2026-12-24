import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'
import { part } from './zip.mjs'

async function savedFrom(at) {
  await at.page.keyboard.press('Control+s')
  const uploads = () => at.frame.locator('body').evaluate(() => window.uploads)
  while (!(await uploads()).length) await at.page.waitForTimeout(20)
  return (await uploads()).at(-1)
}

test('a German document says that the browser checks it and takes what was mended', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  await keyboard.type('Dass ist gut.')
  await keyboard.press('Enter')
  await keyboard.type('Ein Fehlerr')
  await keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.getByText('Office bringt für diesen Text kein Wörterbuch mit').waitFor()
  assert.equal(await pane.getByText('Keine weiteren Fehler').count(), 0)
  await pane.getByRole('button', { name: 'Weiter' }).click()
  await pane.getByText('2 von 2').waitFor()
  await keyboard.press('End')
  await keyboard.press('Backspace')
  await pane.getByRole('button', { name: 'Zurück' }).click()
  await pane.getByText('1 von 2').waitFor()
  const text = part(await savedFrom(at), 'word/document.xml').replace(/<[^>]+>/g, '')
  assert.match(text, /Dass ist gut\.Ein Fehler$/)
  await at.page.close()
})

test('a presentation is checked text by text, a word is mended in its place', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  await at.tab('Überprüfen')
  await at.press('Rechtschreibung')
  const pane = at.frame.locator('.pane')
  const field = pane.getByRole('textbox', { name: 'Text zum Prüfen' })
  assert.equal(await field.getAttribute('spellcheck'), 'true')
  for (let tries = 0; tries < 60 && (await field.inputValue()) !== 'Ideen für morgen'; tries += 1) await pane.getByRole('button', { name: 'Weiter' }).click()
  await field.fill('Ideen für Morgen')
  const file = await savedFrom(at)
  assert.match(part(file, 'ppt/slides/slide1.xml').replace(/<[^>]+>/g, ''), /Ideen für Morgen/)
  await at.page.close()
})

test('speaker notes are checked too and mended beside the slide', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  const notes = at.frame.locator('.notes textarea')
  await notes.fill('Erst gruessen, dann zeigen')
  await at.tab('Überprüfen')
  await at.press('Rechtschreibung')
  const pane = at.frame.locator('.pane')
  const field = pane.getByRole('textbox', { name: 'Text zum Prüfen' })
  for (let tries = 0; tries < 60 && !(await field.inputValue()).startsWith('Erst'); tries += 1) await pane.getByRole('button', { name: 'Weiter' }).click()
  await field.fill('Erst grüßen, dann zeigen')
  await field.press('Tab')
  for (let tries = 0; tries < 40 && (await notes.inputValue()) !== 'Erst grüßen, dann zeigen'; tries += 1) await at.page.waitForTimeout(50)
  assert.equal(await notes.inputValue(), 'Erst grüßen, dann zeigen')
  const file = await savedFrom(at)
  assert.match(part(file, 'ppt/notesSlides/notesSlide1.xml').replace(/<[^>]+>/g, ''), /Erst grüßen, dann zeigen/)
  await at.page.close()
})

test('Enter and closing the pane both keep what was typed', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  const { keyboard } = at.page
  await at.tab('Überprüfen')
  await at.press('Rechtschreibung')
  const field = at.frame.locator('.pane').getByRole('textbox', { name: 'Text zum Prüfen' })
  await field.fill('ANGEBOT')
  await field.press('Enter')
  await at.frame.locator('.pane').getByText('2 von 23').waitFor()
  await keyboard.press('End')
  await keyboard.type('!')
  await at.frame.locator('.pane').getByRole('button', { name: 'Schließen' }).click()
  const text = part(await savedFrom(at), 'ppt/slides/slide1.xml').replace(/<[^>]+>/g, '')
  assert.match(text, /ANGEBOT/)
  assert.match(text, /Ideen für morgen!/)
  await at.page.close()
})
