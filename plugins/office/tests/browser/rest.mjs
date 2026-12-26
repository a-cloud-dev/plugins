import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const LATE_MS = 4000
const FILES = [
  { file: 'report-de.docx', mark: '.sheet canvas', rest: 'word', kept: 'word/document.xml' },
  { file: 'budget-de.xlsx', mark: '.cells canvas', rest: 'grid', kept: 'xl/sharedStrings.xml' },
  { file: 'pitch-de.pptx', mark: '.stage canvas', rest: 'deck', kept: 'ppt/slides/slide1.xml' },
]

for (const { file, mark, rest, kept } of FILES) {
  test(`${file} is shown and takes letters before the rest of the engine is there`, async () => {
    let isHere = false
    const late = (page) =>
      page.route(`**/${rest}.rest.wasm`, async (route) => {
        await new Promise((ready) => setTimeout(ready, LATE_MS))
        isHere = true
        await route.continue()
      })
    const at = await opened(file, mark, '', true, '', late)
    assert.equal(isHere, false)
    const { x, y } = await at.frame.locator(mark).first().boundingBox()
    await at.page.mouse.click(x + 200, y + 150)
    await at.page.keyboard.type('Neu')
    await at.page.keyboard.press('Enter')
    await at.frame.locator('body').evaluate(async () => {
      while (!window.heard.bar?.undo) await new Promise((again) => setTimeout(again, 20))
    })
    assert.equal(isHere, false)
    assert.match(part(await savedFrom(at), kept), /Neu/)
    assert.equal(isHere, true)
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}
