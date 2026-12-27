import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

test('a cell that has a comment is answered, never written over, and a note is edited', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  const window = at.frame.getByRole('dialog')
  const write = async (keys, title, text) => {
    await keyboard.press(keys)
    await window.getByText(title).first().waitFor()
    if (text !== undefined) await window.getByRole('textbox').fill(text)
    const held = await window.getByRole('textbox').inputValue()
    await window.locator('button[type=submit]').click()
    await window.waitFor({ state: 'detached' })
    return held
  }
  await write('ControlOrMeta+Shift+F2', 'Neuer Kommentar', 'Stimmt das?')
  await write('ControlOrMeta+Shift+F2', /antworten/i, 'Ja.')
  await write('Shift+F2', /antworten/i, 'Danke.')
  await keyboard.press('ArrowDown')
  await write('Shift+F2', 'Neue Notiz', 'Bis Freitag')
  assert.equal(await write('Shift+F2', 'Notiz bearbeiten'), 'Bis Freitag')
  await keyboard.press('ArrowDown')
  await keyboard.press('Shift+F2')
  await window.getByText('Neue Notiz').first().waitFor()
  await window.getByRole('textbox').fill('  ')
  await window.locator('button[type=submit]').click()
  await window.waitFor()
  await keyboard.press('Escape')
  await window.waitFor({ state: 'detached' })
  await at.tab('Überprüfen')
  await at.press('Kommentare anzeigen')
  const pane = at.frame.locator('.pane')
  await pane.getByText('Danke.').waitFor()
  assert.deepEqual(await pane.locator('article p').allInnerTexts(), ['Stimmt das?', 'Ja.', 'Danke.', 'Bis Freitag'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

for (const [file, drawn, kept] of [['report-de.docx', '.sheet', 'word/comments.xml'], ['pitch-de.pptx', '.stage', 'ppt/comments/comment1.xml']]) {
  test(`a new comment is typed beside the page of ${file}, not in a window, and survives closing the pane`, async () => {
    const at = await opened(file, drawn)
    const pane = at.frame.getByRole('complementary', { name: 'Kommentare' })
    const draft = pane.getByRole('textbox', { name: 'Neuer Kommentar' })
    await at.tab('Überprüfen')
    await at.press('Neuer Kommentar')
    await draft.waitFor()
    assert.equal(await at.frame.getByRole('dialog').count(), 0)
    await at.page.keyboard.type('Stimmt die Zahl?')
    await at.page.keyboard.press('Enter')
    await at.page.keyboard.type('Bitte prüfen.')
    await pane.getByRole('button', { name: 'Schließen' }).click()
    await at.press('Neuer Kommentar')
    assert.equal(await draft.inputValue(), 'Stimmt die Zahl?\nBitte prüfen.')
    await at.page.keyboard.press('ControlOrMeta+Enter')
    await draft.waitFor({ state: 'detached' })
    await pane.locator('article p').getByText('Bitte prüfen.').waitFor()
    assert.match(part(await savedFrom(at), kept), /Stimmt die Zahl/)
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}
