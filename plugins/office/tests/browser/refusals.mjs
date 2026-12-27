import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const SAID = [
  ['blank-de.docx', '.sheet', 'Start', 'Markieren', 'Objekte markieren', 'In diesem Dokument gibt es keine Objekte.'],
  ['blank-de.docx', '.sheet', 'Überprüfen', 'Löschen', 'Löschen', 'Klicke zuerst in einen Text mit einem Kommentar.'],
  ['blank-de.docx', '.sheet', 'Überprüfen', 'Auswahl darf jeder bearbeiten', '', 'Markiere zuerst den Text, den jeder bearbeiten darf.'],
  ['pitch-de.pptx', '.stage', 'Start', 'Schriftart …', '', 'Wähle zuerst einen Text oder ein Objekt aus.'],
  ['pitch-de.pptx', '.stage', 'Animationen', 'Auslöser', 'In der Reihenfolge', 'Wähle zuerst ein Objekt mit einer Animation aus.'],
]

test('a command that cannot run says what is missing', async () => {
  for (const [file, drawn, tab, name, item, words] of SAID) {
    const at = await opened(file, drawn)
    await at.tab(tab)
    await at.press(name)
    if (item) await at.frame.getByRole('menuitem', { name: item, exact: true }).click()
    const toast = at.frame.getByRole('status').filter({ hasText: words })
    await toast.waitFor()
    assert.equal((await toast.textContent()).trim(), words)
    await at.page.close()
  }
})

test('the triggers of an animation are named as in the selection pane', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  await at.tab('Animationen')
  await at.press('Auslöser')
  const names = await at.frame.getByRole('menuitem').allTextContents()
  assert.ok(names.includes('Titel') && names.includes('Untertitel'), names.join())
  assert.ok(!names.some((name) => /ctrTitle|sldNum|subTitle/.test(name)), names.join())
  await at.page.close()
})

test('borders for a whole sheet are refused in words, and marked text may be opened for everybody', async () => {
  const sheet = await opened('blank-de.xlsx', '.cells canvas')
  await sheet.page.keyboard.press('ControlOrMeta+a')
  await sheet.press('Rahmen')
  await sheet.frame.getByRole('status').filter({ hasText: 'Das sind zu viele Zellen auf einmal.' }).waitFor()
  await sheet.page.close()
  const word = await opened('report-de.docx', '.sheet')
  await word.frame.locator('.sheet').first().click({ position: { x: 300, y: 300 } })
  await word.page.keyboard.press('ControlOrMeta+a')
  await word.tab('Überprüfen')
  await word.press('Auswahl darf jeder bearbeiten')
  assert.match(part(await savedFrom(word), 'word/document.xml'), /<w:permStart [^>]*everyone/)
  await word.page.close()
})
