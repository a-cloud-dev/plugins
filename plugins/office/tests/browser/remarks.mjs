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

const PLACES = {
  'report-de.docx': {
    drawn: '.sheet',
    async mark(at) {
      await at.page.keyboard.press('ControlOrMeta+Home')
      await at.page.keyboard.press('ControlOrMeta+Shift+ArrowRight')
    },
    async elsewhere(at) {
      const { x, y } = await at.frame.locator('.sheet').first().boundingBox()
      await at.page.mouse.click(x + 300, y + 420)
    },
    async remarked(saved) {
      const text = part(saved, 'word/document.xml')
      const inside = text.split('<w:commentRangeStart').at(-1).split('<w:commentRangeEnd')[0]
      const words = [...text.matchAll(/<w:t[^>]*>([^<]+)</g)].map(([, word]) => word).join('')
      const word = [...inside.matchAll(/<w:t[^>]*>([^<]+)</g)].map(([, piece]) => piece).join('')
      return word && words.startsWith(word.trim()) ? 'here' : `at ${word}`
    },
  },
  'pitch-de.pptx': {
    drawn: '.stage',
    async mark(at) {
      const { x, y, width, height } = await at.frame.locator('.board').boundingBox()
      await at.page.mouse.click(x + width * 0.12, y + height * 0.45)
      await at.frame.locator('.overlay .framed').waitFor()
    },
    async elsewhere(at) {
      await at.frame.getByRole('option', { name: /Problem/ }).click()
      await at.frame.getByText('Folie 2 von 6').waitFor()
    },
    async remarked(saved) {
      const [first, second] = [1, 2].map((slide) => /comments\//.test(part(saved, `ppt/slides/_rels/slide${slide}.xml.rels`)))
      return first && !second ? 'here' : `on the first slide ${first}, on the second ${second}`
    },
  },
}

for (const [file, { drawn, mark, elsewhere, remarked }] of Object.entries(PLACES)) {
  test(`a comment in ${file} goes where writing it began, not where one clicked meanwhile`, async () => {
    const at = await opened(file, drawn)
    const draft = at.frame.getByRole('textbox', { name: 'Neuer Kommentar' })
    await mark(at)
    await at.tab('Überprüfen')
    await at.press('Neuer Kommentar')
    await draft.fill('Stimmt das?')
    await at.frame.locator('.commented').first().waitFor()
    assert.equal(await at.frame.getByText('Das geht an dieser Stelle nicht').count(), 0)
    await elsewhere(at)
    await draft.click()
    await at.page.keyboard.press('ControlOrMeta+Enter')
    await draft.waitFor({ state: 'detached' })
    await at.frame.locator('.commented').first().waitFor({ state: 'detached' })
    assert.equal(await remarked(await savedFrom(at)), 'here')
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}

const QUESTIONS = () => {
  const post = Worker.prototype.postMessage
  window.questions = 0
  Worker.prototype.postMessage = function (message, ...rest) {
    if (message?.args?.[0] === 'surface.held') window.questions += 1
    return post.call(this, message, ...rest)
  }
}

test('writing on in the text while a comment is begun does not ask for its place with every letter', async () => {
  const at = await opened('report-de.docx', '.sheet', '', true, '', (page) => page.addInitScript(QUESTIONS))
  const asked = () => at.frame.locator('body').evaluate(() => window.questions)
  await at.page.keyboard.press('ControlOrMeta+Shift+ArrowRight')
  await at.tab('Überprüfen')
  await at.press('Neuer Kommentar')
  await at.frame.getByRole('textbox', { name: 'Neuer Kommentar' }).fill('Stimmt das?')
  await at.frame.locator('.commented').first().waitFor()
  await at.page.waitForTimeout(600)
  const before = await asked()
  await at.frame.locator('.sheet').first().click({ position: { x: 300, y: 300 } })
  await at.page.keyboard.type('zwanzig Zeichen mehr', { delay: 60 })
  await at.page.waitForTimeout(800)
  const meanwhile = (await asked()) - before
  assert.ok(meanwhile >= 2 && meanwhile <= 6, `${meanwhile}`)
  await at.frame.locator('.commented').first().waitFor()
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
