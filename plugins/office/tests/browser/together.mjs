import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const tell = (at, type, data) => at.frame.locator('body').evaluate((_, [type, data]) => window.tell(type, data), [type, data])
const faces = (at, count) => at.frame.locator('body').evaluate((_, count) => new Promise((ready) => setInterval(() => document.querySelectorAll('.faces button').length === count && ready(), 20)), count)
const saved = (at) => at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.heard.bar?.state === 'saved' && ready(), 20)))
async function has(at, text, found) {
  await tell(at, 'find', text)
  await at.frame.locator('.pane output', { hasText: `${found} gefunden` }).waitFor()
}

test('two people write in one document, see each other and undo only their own', async () => {
  const [ada, ben] = [await opened('report-de.docx', '.sheet', 'Ada'), await opened('report-de.docx', '.sheet', 'Ben')]
  await Promise.all([faces(ada, 1), faces(ben, 1)])
  await ada.page.keyboard.type('Leuchtturm ')
  await ben.page.keyboard.press('Control+End')
  await ben.page.keyboard.type(' Segelboot')
  await ada.frame.locator('.other .stands', { hasText: 'Ben' }).waitFor()
  await has(ada, 'Segelboot', 1)
  await has(ben, 'Leuchtturm', 1)
  await ben.frame.locator('.typing').focus()
  await ben.page.keyboard.press('Control+z')
  await has(ada, 'Segelboot', 0)
  await has(ben, 'Leuchtturm', 1)
  await Promise.all([saved(ada), saved(ben)])
  const late = await opened('report-de.docx', '.sheet', 'Cem')
  await faces(late, 2)
  await has(late, 'Leuchtturm', 1)
  assert.equal(await ada.frame.locator('.notice').count(), 0)
  await Promise.all([ada, ben, late].map(({ page }) => page.close()))
})

test('who may only read sees what the others write', async () => {
  const ada = await opened('letter-de.docx', '.sheet', 'Ada')
  const reader = await opened('letter-de.docx', '.sheet', 'Leserin')
  await Promise.all([faces(ada, 1), faces(reader, 1)])
  await ada.page.keyboard.type('Hafenfest ')
  await has(reader, 'Hafenfest', 1)
  await reader.page.close()
  await faces(ada, 0)
  await ada.page.close()
})
