import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const written = async (at) => part(await savedFrom(at), 'word/document.xml')
const count = (text, wanted) => text.split(wanted).length - 1

test('a cover is chosen by its picture, its title typed on the page, and another look keeps the title', async () => {
  const at = await opened('report-de.docx', '.sheet')
  const choose = async (name) => {
    await at.press('Deckblatt')
    await at.frame.getByRole('dialog', { name: 'Deckblatt' }).getByRole('button', { name, exact: true }).click()
  }
  await at.tab('Einfügen')
  await choose('Zentriert')
  await at.frame.locator('.dialog').waitFor({ state: 'detached' })
  await at.page.keyboard.type('Der Hafen')
  const first = await written(at)
  assert.equal(count(first, 'Cover Pages'), 1)
  assert.equal(count(first, 'Der Hafen'), 1)
  await choose('Farbfläche')
  const second = await written(at)
  assert.equal(count(second, 'Cover Pages'), 1)
  assert.equal(count(second, 'Der Hafen'), 1)
  await at.press('Deckblatt')
  await at.frame.getByRole('button', { name: 'Deckblatt entfernen' }).click()
  assert.equal(count(await written(at), 'Cover Pages'), 0)
  await at.press('Deckblatt')
  assert.equal(await at.frame.getByRole('button', { name: 'Deckblatt entfernen' }).count(), 0)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
