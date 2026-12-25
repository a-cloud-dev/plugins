import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const asked = (at) => at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.heard.renew && ready(window.heard.renew), 20)))
const early = (at) => at.frame.locator('body').evaluate(() => window.heard.renew ?? null)
const update = (at) => at.frame.locator('body').evaluate(() => window.update())
const joined = (at) => at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.update && window.heard.bar && ready(), 20)))
const caret = (at) => at.frame.locator('.caret').boundingBox()

test('after an update of the app a document is saved and asks for the new one in a pause, at the same place', async () => {
  const at = await opened('essay-de.docx', '.sheet', 'Ada')
  await joined(at)
  await at.page.waitForTimeout(1500)
  await at.page.keyboard.press('Control+End')
  await update(at)
  for (let round = 0; round < 6; round += 1) {
    await at.page.keyboard.type('Boot ')
    await at.page.waitForTimeout(500)
  }
  assert.equal(await early(at), null)
  const place = await asked(at)
  assert.equal(await at.frame.locator('body').evaluate(() => window.heard.bar.state), 'saved')
  const holds = () => at.frame.locator('body').evaluate(() => window.heard.bar.unsaved)
  assert.equal(await holds(), true)
  await at.frame.locator('body').evaluate(() => window.tell('renewed'))
  await at.page.waitForTimeout(300)
  assert.equal(await holds(), false)
  const before = await caret(at)
  const next = await opened('essay-de.docx', '.sheet', 'Ada', true, place)
  await next.page.waitForTimeout(800)
  const now = await caret(next)
  assert.ok(Math.abs(before.x - now.x) < 2 && Math.abs(before.y - now.y) < 60, JSON.stringify([before, now]))
  await next.page.close()
  await at.page.close()
})

test('a cell being typed and an open window hold the new app back', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas', 'Ada')
  await joined(at)
  await at.page.waitForTimeout(1500)
  await at.page.keyboard.press('ArrowDown')
  await at.page.keyboard.type('halb')
  await update(at)
  await at.page.waitForTimeout(3500)
  assert.equal(await early(at), null)
  await at.page.keyboard.press('Enter')
  assert.deepEqual(JSON.parse(await asked(at)), ['Tabelle1', [2, 0], [[2, 0, 2, 0]]])
  await at.page.close()
})
