import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const plain = (file, name) => part(file, name).replace(/<[^>]+>/g, '')

async function language(at, name) {
  await at.tab('Überprüfen')
  await at.press('Sprache')
  await at.frame.getByRole('menuitem', { name, exact: true }).or(at.frame.getByRole('menuitemcheckbox', { name, exact: true })).click()
}

test('French in a document fetches its list, gets a wave and is mended by a right click', async () => {
  const lists = []
  const at = await opened('blank-de.docx', '.sheet')
  at.page.on('request', (request) => request.url().includes('/words/') && lists.push(request.url().split('/').pop()))
  await at.page.keyboard.type('Guten Tag. ')
  await language(at, 'Französisch')
  await at.page.keyboard.type('Voici l’adrese et le développement ')
  const wave = at.frame.locator('.pages .wave')
  await wave.first().waitFor()
  assert.equal(await wave.count(), 1)
  const word = await wave.first().boundingBox()
  await at.page.mouse.click(word.x + word.width / 2, word.y + word.height / 2, { button: 'right' })
  await at.frame.getByRole('menuitem', { name: 'l’adresse', exact: true }).click()
  await wave.first().waitFor({ state: 'detached' })
  assert.match(plain(await savedFrom(at), 'word/document.xml'), /Voici l’adresse et le développement/)
  assert.deepEqual(lists.filter((name) => name !== 'german.dat'), ['french.dat'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a spreadsheet is checked in the language chosen in the pane', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.page.keyboard.type('exelente')
  await at.page.keyboard.press('Enter')
  await at.page.keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.getByLabel('Sprache').selectOption({ label: 'Spanisch' })
  await pane.getByRole('button', { name: 'excelente', exact: true }).click()
  await pane.getByText('Keine weiteren Fehler gefunden.').waitFor()
  assert.match(plain(await savedFrom(at), 'xl/sharedStrings.xml'), /excelente/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a whole presentation changes its language and the check follows', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  await language(at, 'Niederländisch')
  await at.page.keyboard.press('F7')
  const pane = at.frame.locator('.pane')
  await pane.locator('.wrong').first().waitFor()
  assert.match(part(await savedFrom(at), 'ppt/slides/slide1.xml'), /lang="nl-NL"/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
