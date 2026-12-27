import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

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
