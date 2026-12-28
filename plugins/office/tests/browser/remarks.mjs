import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const SLOWLY = () => {
  const post = Worker.prototype.postMessage
  Worker.prototype.postMessage = function (message, ...rest) {
    if (message?.args?.[0] !== 'surface.held') return post.call(this, message, ...rest)
    setTimeout(() => post.call(this, message, ...rest), 60)
  }
}

const written = async (before) => {
  const at = await opened('blank-de.xlsx', '.cells canvas', '', true, '', before)
  const { frame, page } = at
  const card = frame.locator('.cell-card.writing')
  const field = card.getByRole('textbox')
  const gone = () => card.waitFor({ state: 'detached' })
  const click = async (col, row) => {
    const { x, y } = await frame.locator('.cells canvas').first().boundingBox()
    await page.mouse.click(x + 60 + 72 * col, y + 34 + 20 * row)
  }
  const said = async () => {
    if (!(await frame.locator('.pane').count())) {
      await at.tab('Überprüfen')
      await at.press('Kommentare anzeigen')
    }
    await frame.locator('.pane article').first().waitFor()
    await page.waitForTimeout(200)
    return frame.locator('.pane .thread').evaluateAll((all) => all.map((one) => [one.querySelector('.jump span').textContent, ...[...one.querySelectorAll('article p')].map((p) => p.textContent)].join(' | ')))
  }
  return { ...at, card, field, gone, click, said, keyboard: page.keyboard }
}

test('a comment is typed at the cell without a window, and the next one there answers it', async () => {
  const at = await written()
  const { keyboard } = at
  await keyboard.press('ControlOrMeta+Shift+F2')
  await keyboard.type('Stimmt das?')
  assert.equal(await at.frame.getByRole('dialog').count(), 0)
  await keyboard.press('Enter')
  await keyboard.type('Bitte prüfen.')
  await keyboard.press('ControlOrMeta+Enter')
  await at.gone()
  await keyboard.press('ControlOrMeta+Shift+F2')
  await at.card.getByText('Stimmt das?').waitFor()
  await keyboard.type('Ja.')
  await at.card.getByRole('button', { name: 'Antworten' }).click()
  await at.gone()
  assert.deepEqual(await at.said(), ['A1 | Stimmt das?\nBitte prüfen. | Ja.'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('no letter is lost while the place is still looked up, and a note keeps what stood there', async () => {
  const at = await written((page) => page.addInitScript(SLOWLY))
  const { keyboard } = at
  const long = 'Vertrag bis Juni, danach neu verhandeln. '.repeat(8).trim()
  for (const text of [long, ` ${long}`]) {
    await keyboard.press('Shift+F2')
    await keyboard.type(text)
    await keyboard.press('Escape')
    await at.gone()
  }
  for (let times = 0; times < 4; times += 1) {
    await keyboard.press('ArrowDown')
    await keyboard.press('ControlOrMeta+Shift+F2')
    await keyboard.type(long)
    await keyboard.press('ControlOrMeta+Enter')
    await at.gone()
  }
  assert.deepEqual(await at.said(), [`A1 | ${long} ${long}`, ...['A2', 'A3', 'A4', 'A5'].map((cell) => `${cell} | ${long}`)])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a comment stays at its cell while one clicks elsewhere, and an empty one goes away', async () => {
  const at = await written()
  const { keyboard } = at
  await keyboard.press('ControlOrMeta+Shift+F2')
  await at.field.waitFor()
  await at.click(2, 6)
  await at.gone()
  await at.frame.locator('.cells .spoken').getByText('C7').waitFor()
  await keyboard.press('ArrowDown')
  await keyboard.press('ControlOrMeta+Shift+F2')
  await keyboard.type('Zu hoch')
  await at.click(0, 9)
  await keyboard.type('7')
  await keyboard.press('Enter')
  assert.equal(await at.field.inputValue(), 'Zu hoch')
  await keyboard.press('ControlOrMeta+Shift+F2')
  await keyboard.type('!')
  await keyboard.press('ControlOrMeta+Enter')
  await at.gone()
  assert.deepEqual(await at.said(), ['C8 | Zu hoch!'])
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a note is written in its box, and a click outside or Escape keeps it', async () => {
  const at = await written()
  const { keyboard } = at
  await keyboard.press('Shift+F2')
  await keyboard.type('Bis Freitag')
  assert.equal(await at.card.getByRole('button').count(), 0)
  await at.click(2, 6)
  await at.gone()
  await keyboard.press('ControlOrMeta+Home')
  await keyboard.press('Shift+F2')
  await keyboard.type(', eilig')
  await keyboard.press('Escape')
  await at.gone()
  await keyboard.press('ArrowDown')
  await keyboard.press('Shift+F2')
  await at.field.waitFor()
  await keyboard.press('Escape')
  await at.gone()
  assert.deepEqual(await at.said(), ['A1 | Bis Freitag, eilig'])
  assert.match(part(await savedFrom(at), 'xl/comments1.xml'), /Bis Freitag, eilig/)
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
