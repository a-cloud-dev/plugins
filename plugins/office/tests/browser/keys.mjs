import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const until = async (page, ready) => {
  for (let tries = 0; tries < 60 && !(await ready()); tries += 1) await page.waitForTimeout(50)
  assert.ok(await ready())
}

test('closing a pane gives the keys back to the file, in all three apps', async () => {
  const sheet = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = sheet.page
  await keyboard.press('ControlOrMeta+f')
  await sheet.frame.locator('.pane').getByRole('button', { name: 'Schließen' }).click()
  await keyboard.type('12')
  await keyboard.press('Enter')
  await until(sheet.page, async () => (await sheet.frame.getByRole('combobox', { name: 'Namenfeld' }).inputValue()) === 'A2')
  await sheet.page.close()
  for (const [file, drawn] of [['blank-de.docx', '.sheet'], ['pitch-de.pptx', '.stage']]) {
    const at = await opened(file, drawn)
    await at.page.keyboard.press('ControlOrMeta+f')
    await at.frame.locator('.pane').getByRole('button', { name: 'Schließen' }).click()
    await until(at.page, () => at.frame.locator('body').evaluate(() => document.activeElement?.tagName === 'TEXTAREA'))
    await at.page.close()
  }
})

test('the usual keys of a spreadsheet work: formats, F4 again, plus and minus ask', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  await keyboard.type('1234,5')
  await keyboard.press('ControlOrMeta+Enter')
  await keyboard.press('ControlOrMeta+Shift+Digit4')
  await keyboard.press('ArrowDown')
  await keyboard.type('Summe')
  await keyboard.press('ControlOrMeta+Enter')
  await keyboard.press('ControlOrMeta+Shift+F')
  await keyboard.press('ArrowRight')
  await keyboard.type('noch eine')
  await keyboard.press('ControlOrMeta+Enter')
  await keyboard.press('F4')
  const dialog = at.frame.getByRole('dialog')
  for (const [keys, title] of [['ControlOrMeta+-', 'Zellen löschen'], ['ControlOrMeta++', 'Zellen einfügen'], ['F5', 'Gehe zu'], ['ControlOrMeta+l', 'Tabelle erstellen']]) {
    await keyboard.press(keys)
    await dialog.getByText(title).first().waitFor()
    await keyboard.press('Escape')
    await dialog.waitFor({ state: 'detached' })
  }
  const file = await savedFrom(at)
  assert.match(part(file, 'xl/styles.xml'), /€/)
  const cells = part(file, 'xl/worksheets/sheet1.xml')
  const style = (cell) => cells.match(new RegExp(`<c [^>]*r="${cell}"[^>]*>`))?.[0].match(/ s="(\d+)"/)?.[1]
  assert.ok(style('A2'))
  assert.equal(style('A2'), style('B2'))
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('the cell above gives its formula or its value by key', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  await keyboard.type('=2+3')
  await keyboard.press('Enter')
  await keyboard.press('ControlOrMeta+,')
  const written = at.frame.locator('.cell-input textarea')
  await until(at.page, async () => (await written.inputValue()) === '=2+3')
  await keyboard.press('Enter')
  await keyboard.press('ControlOrMeta+Shift+;')
  await until(at.page, async () => (await written.inputValue()) === '5')
  await keyboard.press('Enter')
  const cells = part(await savedFrom(at), 'xl/worksheets/sheet1.xml')
  assert.match(cells, /r="A2"[^>]*><f>2\+3<\/f>/)
  assert.match(cells, /r="A3"[^>]*><v>5<\/v>/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('signs come by key in a document: a hyphen that holds and a sign by its number', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  await keyboard.type('E')
  await keyboard.press('ControlOrMeta+Shift+_')
  await keyboard.type('Mail 20ac')
  await keyboard.press('Alt+x')
  const text = part(await savedFrom(at), 'word/document.xml')
  assert.match(text, /noBreakHyphen|\u2011/)
  assert.match(text, /€/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('what is typed after a click on a tab goes into the file', async () => {
  const word = await opened('blank-de.docx', '.sheet')
  await word.tab('Einfügen')
  await word.page.keyboard.type('Lyon')
  assert.match(part(await savedFrom(word), 'word/document.xml'), /Lyon/)
  await word.page.close()
  const sheet = await opened('blank-de.xlsx', '.cells canvas')
  await sheet.page.keyboard.type('Ma')
  await sheet.tab('Daten')
  await sheet.page.keyboard.type('inz')
  await sheet.page.keyboard.press('Enter')
  assert.match(part(await savedFrom(sheet), 'xl/sharedStrings.xml'), />Mainz</)
  await sheet.page.close()
})

test('Ctrl+F2 prints in all three apps', async () => {
  for (const [file, drawn] of [['blank-de.docx', '.sheet'], ['blank-de.xlsx', '.cells canvas'], ['pitch-de.pptx', '.stage']]) {
    const at = await opened(file, drawn)
    if (file.endsWith('xlsx')) await at.page.keyboard.type('Miete')
    if (file.endsWith('xlsx')) await at.page.keyboard.press('Enter')
    await at.frame.locator('body').evaluate(() => {
      new MutationObserver(() => document.querySelector('.printed') && (document.body.dataset.printed = 'yes')).observe(document.body, { childList: true, subtree: true })
    })
    await at.page.keyboard.press('ControlOrMeta+F2')
    await until(at.page, () => at.frame.locator('body').evaluate((body) => body.dataset.printed === 'yes'))
    await at.page.close()
  }
})

test('the menu of a cell opens by key beside the cell', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.page.keyboard.press('ArrowDown')
  await at.page.keyboard.press('Shift+F10')
  await at.frame.getByRole('menuitem', { name: 'Neuer Kommentar …' }).waitFor()
  await at.page.keyboard.press('Escape')
  await at.page.close()
})

test('the menu opens by key in a text, on a slide, in the list of slides and on the tab of a sheet', async () => {
  const menu = async (at) => {
    await at.page.keyboard.press('Shift+F10')
    await until(at.page, () => at.frame.locator('body').evaluate(() => Boolean(window.heard.menu ?? document.querySelector('.entry:focus'))))
    await at.page.keyboard.press('Escape')
  }
  for (const [file, drawn, places] of [
    ['letter-de.docx', '.sheet', ['.typing']],
    ['pitch-de.pptx', '.stage', ['.typing', '.slides']],
    ['blank-de.xlsx', '.cells canvas', ['[data-sheet="0"]']],
  ]) {
    const at = await opened(file, drawn)
    for (const place of places) {
      await at.frame.locator(place).focus()
      await menu(at)
    }
    await at.page.close()
  }
})

test('the German keys for bold, italic and underlined work in documents and presentations', async () => {
  const word = await opened('blank-de.docx', '.sheet')
  for (const letter of ['F', 'K', 'U']) await word.page.keyboard.press(`ControlOrMeta+Shift+${letter}`)
  await word.page.keyboard.type('Wichtig')
  const text = part(await savedFrom(word), 'word/document.xml')
  for (const mark of ['<w:b/>', '<w:i/>', '<w:u ']) assert.ok(text.includes(mark), mark)
  await word.page.close()
  const slides = await opened('pitch-de.pptx', '.stage')
  await slides.page.keyboard.press('Tab')
  for (const letter of ['F', 'K', 'U']) await slides.page.keyboard.press(`ControlOrMeta+Shift+${letter}`)
  for (const name of ['Kursiv', 'Unterstrichen']) await until(slides.page, async () => (await slides.frame.locator('.panel').getByRole('button', { name, exact: true }).first().getAttribute('aria-pressed')) === 'true')
  assert.deepEqual([...word.refused, ...slides.refused], [])
  await slides.page.close()
})

test('F8 extends the selection without holding Shift, Shift+F4 finds the next cell with the pane closed', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  const place = at.frame.getByRole('combobox', { name: 'Namenfeld' })
  const status = at.frame.locator('.status')
  for (const word of ['Boot', 'Hafen', 'Boot']) {
    await keyboard.type(word)
    await keyboard.press('Enter')
  }
  await keyboard.press('ControlOrMeta+Home')
  await keyboard.press('F8')
  await status.getByText('Markierung erweitern').waitFor()
  await keyboard.press('ArrowDown')
  await keyboard.press('ArrowRight')
  await status.getByText('2 × 2').waitFor()
  const cells = await at.frame.locator('.cells canvas').first().boundingBox()
  await at.page.mouse.click(cells.x + 300, cells.y + 130)
  await until(at.page, async () => !(await status.innerText()).includes('2 × 2'))
  assert.equal(await place.inputValue(), 'A1')
  await keyboard.press('Escape')
  await status.getByText('Bereit').waitFor()
  await keyboard.press('ArrowRight')
  await until(at.page, async () => (await place.inputValue()) === 'B1')
  await keyboard.press('Shift+F4')
  await at.frame.locator('.pane').waitFor()
  await keyboard.type('Boot')
  await at.frame.locator('.pane').getByRole('button', { name: 'Schließen' }).click()
  for (const cell of ['A3', 'A1']) {
    await keyboard.press('Shift+F4')
    await until(at.page, async () => (await place.inputValue()) === cell)
  }
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('Delete right after a click takes the slide that was clicked, and quick arrows are all counted', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  const slide = (index) => at.frame.locator(`[data-slide="${index}"]`)
  const names = () => at.frame.locator('[data-slide]').evaluateAll((all) => all.map((one) => one.getAttribute('aria-label').replace(/^Folie \d+: /, '')))
  await until(at.page, async () => (await names()).filter(Boolean).length === 6)
  const before = await names()
  await slide(2).evaluate((one) => {
    const list = one.closest('[role=listbox]')
    list.focus()
    one.click()
    list.dispatchEvent(new KeyboardEvent('keydown', { key: 'Delete', bubbles: true, cancelable: true }))
  })
  const left = before.filter((_, index) => index !== 2)
  await until(at.page, async () => (await names()).join() === left.join())
  await slide(0).evaluate((one) => {
    const list = one.closest('[role=listbox]')
    one.click()
    for (let count = 0; count < 3; count += 1) list.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true }))
  })
  await until(at.page, async () => (await slide(3).getAttribute('aria-current')) === 'true')
  await at.page.close()
})

test('everything chosen in a long text marks only the pages in sight', async () => {
  const at = await opened('blank-de.docx', '.sheet canvas')
  await at.frame.locator('.typing').evaluate((field) => {
    const clipboardData = new DataTransfer()
    clipboardData.setData('text/plain', Array.from({ length: 1500 }, (_, line) => `Zeile ${line + 1}`).join('\n'))
    field.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }))
  })
  await at.frame.getByText(/^Seite \d+ von [2-9]\d$/).waitFor()
  await at.page.keyboard.press('ControlOrMeta+a')
  const marks = at.frame.locator('.marked')
  await marks.first().waitFor()
  const count = await marks.count()
  assert.ok(count > 20 && count < 300, `${count} marks`)
  await at.page.keyboard.press('ControlOrMeta+Home')
  await at.page.keyboard.press('ControlOrMeta+a')
  await at.frame.locator('.pages').evaluate((pages) => (pages.scrollTop = 0))
  await marks.first().waitFor()
  await at.page.close()
})
