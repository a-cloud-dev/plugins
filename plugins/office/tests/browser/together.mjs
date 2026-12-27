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
  await ben.page.keyboard.press('ControlOrMeta+End')
  await ben.page.keyboard.type(' Segelboot')
  await ada.frame.locator('.other .stands', { hasText: 'Ben' }).waitFor()
  await has(ada, 'Segelboot', 1)
  await has(ben, 'Leuchtturm', 1)
  await ben.frame.locator('.typing').focus()
  await ben.page.keyboard.press('ControlOrMeta+z')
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

test('two who type at the same time without a pause lose no letter', async () => {
  const [ada, ben] = [await opened('letter-de.docx', '.sheet', 'Ada'), await opened('letter-de.docx', '.sheet', 'Ben')]
  await Promise.all([faces(ada, 1), faces(ben, 1)])
  await ada.page.keyboard.press('ControlOrMeta+Home')
  await ben.page.keyboard.press('ControlOrMeta+End')
  const counted = (letter) => Array.from({ length: 60 }, (_, at) => `${letter}${String(at).padStart(2, '0')}`).join('')
  const [first, last] = [counted('Q'), counted('Z')]
  await Promise.all([ada.page.keyboard.type(first, { delay: 40 }), ben.page.keyboard.type(last, { delay: 33 })])
  for (const at of [ada, ben]) {
    await has(at, first, 1)
    await has(at, last, 1)
  }
  await ada.frame.locator('.typing').focus()
  await ada.page.keyboard.press('ControlOrMeta+z')
  await has(ben, 'Q', 0)
  await has(ben, last, 1)
  await ada.page.keyboard.press('ControlOrMeta+Shift+z')
  await has(ben, first, 1)
  await Promise.all([ada, ben].map(({ page }) => page.close()))
})

const entered = async (at, cell, text) => {
  await at.frame.locator('.formula-bar input').first().fill(cell)
  await at.page.keyboard.press('Enter')
  await at.page.keyboard.type(text)
  await at.page.keyboard.press('Enter')
}
const shows = async (at, cell, text) => {
  await at.frame.locator('.formula-bar input').first().fill(cell)
  await at.page.keyboard.press('Enter')
  await at.frame.locator('.spoken', { hasText: `${cell} ${text}` }).waitFor({ state: 'attached' })
}

test('two people work in one workbook, and a row put in by one moves the cell of the other', async () => {
  const [ada, ben] = [await opened('budget-de.xlsx', 'canvas', 'Ada'), await opened('budget-de.xlsx', 'canvas', 'Ben')]
  await Promise.all([faces(ada, 1), faces(ben, 1)])
  await entered(ada, 'F20', '20')
  await entered(ben, 'F21', '22')
  await shows(ben, 'F20', '20')
  await entered(ben, 'F22', '=F20+F21')
  await shows(ada, 'F22', '42')
  await ben.frame.locator('.other .stands span', { hasText: 'Ada' }).waitFor()
  await ada.frame.locator('.cells-scroll').click({ button: 'right', position: { x: 12, y: 60 } })
  await ada.frame.getByRole('menuitem', { name: 'Zellen einfügen' }).click()
  await ben.frame.locator('.spoken', { hasText: 'F24' }).waitFor({ state: 'attached' })
  await shows(ben, 'F23', '42')
  await Promise.all([saved(ada), saved(ben)])
  const late = await opened('budget-de.xlsx', 'canvas', 'Cem')
  await faces(late, 2)
  await shows(late, 'F23', '42')
  assert.equal(await ada.frame.locator('.notice').count(), 0)
  assert.deepEqual([...ada.refused, ...ben.refused, ...late.refused], [])
  await Promise.all([ada, ben, late].map(({ page }) => page.close()))
})

const list = async (at, first, values, delay) => {
  await at.frame.locator('.formula-bar input').first().fill(first)
  await at.page.keyboard.press('Enter')
  for (const value of values) {
    await at.page.keyboard.type(String(value), { delay })
    await at.page.keyboard.press('Enter')
  }
}

test('two who fill cells at the same time lose none, and in the same cells both see the same in the end', async () => {
  const [ada, ben] = [await opened('budget-de.xlsx', 'canvas', 'Ada'), await opened('budget-de.xlsx', 'canvas', 'Ben')]
  await Promise.all([faces(ada, 1), faces(ben, 1)])
  const values = Array.from({ length: 20 }, (_, at) => at + 101)
  await Promise.all([list(ada, 'H1', values, 4), list(ben, 'I1', values, 7)])
  await Promise.all([list(ada, 'J1', values, 6), list(ben, 'J1', values.map((value) => value + 1000), 5)])
  await entered(ada, 'L1', '=SUM(H1:H20)')
  await entered(ben, 'L2', '=SUM(I1:I20)')
  await entered(ada, 'L3', '=COUNT(J1:J20)')
  for (const at of [ada, ben]) for (const [cell, text] of [['L1', '2210'], ['L2', '2210'], ['L3', '20']]) await shows(at, cell, text)
  await Promise.all([saved(ada), saved(ben)])
  const seen = async (at) => {
    const texts = []
    for (const row of values.keys()) {
      await at.frame.locator('.formula-bar input').first().fill(`J${row + 1}`)
      await at.page.keyboard.press('Enter')
      const spoken = at.frame.locator('.spoken', { hasText: new RegExp(`J${row + 1}\\b`) })
      await spoken.waitFor({ state: 'attached' })
      texts.push(await spoken.textContent())
    }
    return texts
  }
  const [one, other] = await Promise.all([seen(ada), seen(ben)])
  assert.deepEqual(one, other)
  one.forEach((text, row) => assert.match(text, new RegExp(`1?1${String(values[row]).slice(1)}`)))
  assert.deepEqual([...ada.refused, ...ben.refused], [])
  await Promise.all([ada, ben].map(({ page }) => page.close()))
})

test('two people work in one presentation, on one slide and in one title', async () => {
  const [ada, ben] = [await opened('pitch-de.pptx', '.stage', 'Ada'), await opened('pitch-de.pptx', '.stage', 'Ben')]
  await Promise.all([faces(ada, 1), faces(ben, 1)])
  const titled = (at, text) => at.frame.locator('[data-slide="1"]').and(at.frame.getByRole('option', { name: `Folie 2: ${text}`, exact: true })).waitFor()
  await ada.frame.locator('[data-slide="0"]').click()
  await ada.page.keyboard.press('Enter')
  await ada.frame.getByRole('option', { name: /^Folie 7/ }).waitFor()
  const board = (at) => at.frame.locator('.board')
  await board(ada).click({ position: { x: 4, y: 4 } })
  await ada.page.keyboard.type('Plan für Mai')
  await titled(ada, 'Plan für Mai')
  await titled(ben, 'Plan für Mai')
  await ben.frame.locator('[data-slide="0"] .seen').waitFor({ state: 'detached' })
  await ben.frame.locator('[data-slide="1"] .seen').waitFor()
  await ben.frame.locator('.faces button').first().click()
  await ben.frame.locator('[data-slide="1"][aria-current="true"]').waitFor()
  await ben.frame.locator('.other .stands span', { hasText: 'Ada' }).waitFor()
  const frame = await ben.frame.locator('.other .drawn polygon').first().boundingBox()
  await ben.page.mouse.dblclick(frame.x + 40, frame.y + frame.height / 2)
  await ben.page.keyboard.press('Home')
  await Promise.all([ada.page.keyboard.type(' und Juni', { delay: 40 }), ben.page.keyboard.type('Der ', { delay: 60 })])
  await titled(ada, 'Der Plan für Mai und Juni')
  await titled(ben, 'Der Plan für Mai und Juni')
  await ben.page.keyboard.press('ControlOrMeta+z')
  await titled(ada, 'Plan für Mai und Juni')
  await Promise.all([saved(ada), saved(ben)])
  const late = await opened('pitch-de.pptx', '.stage', 'Cem')
  await faces(late, 2)
  await titled(late, 'Plan für Mai und Juni')
  assert.deepEqual([...ada.refused, ...ben.refused, ...late.refused], [])
  await Promise.all([ada, ben, late].map(({ page }) => page.close()))
})

test('a second window of one person shows no face of its own, and one face to the others', async () => {
  const [ada, again] = [await opened('letter-de.docx', '.sheet', 'Ada'), await opened('letter-de.docx', '.sheet', 'Ada')]
  const ben = await opened('letter-de.docx', '.sheet', 'Ben')
  await Promise.all([faces(ada, 1), faces(again, 1), faces(ben, 1)])
  await again.page.keyboard.type('Zweitfenster ')
  await has(ada, 'Zweitfenster', 1)
  await has(ben, 'Zweitfenster', 1)
  await ben.page.close()
  await Promise.all([faces(ada, 0), faces(again, 0)])
  await Promise.all([ada, again].map(({ page }) => page.close()))
})
