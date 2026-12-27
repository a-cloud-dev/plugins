import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { browser, opened, savedFrom, server, test } from './opened.mjs'
import { part } from './zip.mjs'

const CONFIRM = {
  click: ({ frame }) => frame.locator('.dialog .filled').click(),
  enter: async ({ frame, page }) => {
    await frame.locator('.dialog input').first().focus()
    await page.keyboard.press('Enter')
  },
}

for (const [way, confirm] of Object.entries(CONFIRM)) {
  test(`a document takes a table from the window by ${way}`, async () => {
    const at = await opened('blank-de.docx', '.sheet')
    await at.tab('Einfügen')
    await at.press('Tabelle')
    await at.frame.getByRole('button', { name: 'Tabelle einfügen …' }).click()
    await confirm(at)
    await at.gone()
    await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })

  test(`a presentation takes a table from the window by ${way}`, async () => {
    const at = await opened('pitch-de.pptx', '.overlay')
    await at.tab('Einfügen')
    await at.press('Tabelle')
    await at.frame.getByRole('button', { name: 'Tabelle einfügen …' }).click()
    await confirm(at)
    await at.gone()
    await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })

  test(`a workbook makes a table from the window by ${way}`, async () => {
    const at = await opened('blank-de.xlsx', '.cells canvas')
    await at.page.keyboard.type('Boote')
    await at.page.keyboard.press('Enter')
    await at.page.keyboard.type('3')
    await at.page.keyboard.press('Enter')
    await at.page.keyboard.press('ArrowUp')
    await at.tab('Einfügen')
    await at.press('Tabelle')
    await confirm(at)
    await at.gone()
    await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}

test('the keys written last are in the file saved by Ctrl+S', { timeout: 20000 }, async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('Hafen')
  await at.page.keyboard.press('ControlOrMeta+s')
  const body = at.frame.locator('body')
  const uploads = () => body.evaluate(() => window.uploads)
  while (!(await uploads()).length) await at.page.waitForTimeout(20)
  await body.evaluate(() => new Promise((ready) => setInterval(() => window.heard.bar?.state === 'saved' && ready(), 20)))
  assert.match(part((await uploads()).at(-1), 'word/document.xml'), /Hafen/)
  await at.page.close()
})

test('own replacements hold however fast someone types', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('mfg das passt ')
  await at.page.keyboard.press('ControlOrMeta+a')
  await at.frame.locator('.status', { hasText: '5 von 5 Wörtern' }).waitFor()
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

for (const [file, drawn, word] of [
  ['report-de.docx', '.sheet', 'Pilot'],
  ['pitch-de.pptx', '.overlay', 'Problem'],
  ['budget-de.xlsx', '.cells canvas', 'Transport'],
]) {
  test(`Enter right after the word goes to the first hit in ${file}`, async () => {
    const at = await opened(file, drawn)
    await at.page.keyboard.press('ControlOrMeta+f')
    await at.frame.getByRole('searchbox', { name: 'Suchen nach' }).waitFor()
    await at.page.keyboard.type(word)
    await at.page.keyboard.press('Enter')
    if (file.endsWith('docx')) await at.frame.locator('.status', { hasText: /1 von \d+ Wörtern/ }).waitFor()
    if (file.endsWith('pptx')) await at.frame.locator('.status', { hasText: 'Folie 2 von 6' }).waitFor()
    if (file.endsWith('xlsx')) await at.frame.locator('.formula-bar input[value="A6"]').waitFor()
    await at.page.close()
  })
}

test('a file that could not be loaded is not called damaged and loads the second time', async () => {
  const page = await browser.newPage()
  page.setDefaultTimeout(8000)
  await page.route('**/templates/blank-de.docx', (route) => route.abort(), { times: 1 })
  await page.goto(`${server.address}/?file=blank-de.docx`)
  const frame = page.frameLocator('iframe')
  await frame.getByText('konnte nicht geladen werden').waitFor()
  await frame.getByRole('button', { name: 'Noch einmal versuchen' }).click()
  await frame.locator('.sheet').first().waitFor()
  await page.close()
})

test('a style takes a colour chosen inside its window', async () => {
  const at = await opened('report-de.docx', '.sheet')
  const { frame } = at
  await at.press('Bereich Formatvorlagen')
  await frame.getByRole('button', { name: 'Mehr zu Überschrift 1' }).click()
  await frame.getByRole('menuitem', { name: 'Ändern …' }).click()
  await frame.locator('.dialog .swatch').click()
  await frame.getByRole('button', { name: 'Grün', exact: true }).click()
  await frame.locator('.dialog .filled').click()
  await at.gone()
  await frame.locator('.styles .entry span[style*="rgb(0, 176, 80)"]', { hasText: 'Überschrift 1' }).waitFor()
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

for (const view of ['Normal', 'Seitenlayout']) {
  test(`ninety quick arrow keys go ninety rows down, view ${view}`, async () => {
    const at = await opened('budget-de.xlsx', '.cells canvas')
    await at.tab('Ansicht')
    await at.press(view)
    await at.frame.locator(`.panel [aria-pressed=true]`, { hasText: view }).waitFor()
    await at.page.keyboard.press('ControlOrMeta+g')
    await at.frame.locator('.dialog input').first().fill('A10')
    await at.frame.locator('.dialog .filled').click()
    await at.frame.locator('.formula-bar input[value="A10"]').waitFor()
    for (let step = 0; step < 90; step += 1) await at.page.keyboard.press('ArrowDown')
    await at.frame.locator('.formula-bar input[value="A100"]').waitFor()
    assert.equal(await at.frame.locator('.toast').count(), 0)
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}

test('a header is written on the page itself', async () => {
  const at = await opened('budget-de.xlsx', '.cells canvas')
  await at.tab('Ansicht')
  await at.press('Seitenlayout')
  await at.frame.locator('.panel [aria-pressed=true]', { hasText: 'Seitenlayout' }).waitFor()
  await at.frame.locator('.cells-scroll').click({ position: { x: 480, y: 75 } })
  await at.frame.getByRole('heading', { name: 'Kopf- und Fußzeile' }).waitFor()
  await at.frame.locator('.dialog input').nth(1).fill('Haushalt')
  await at.page.keyboard.press('Enter')
  await at.gone()
  await at.page.keyboard.press('ControlOrMeta+s')
  const body = at.frame.locator('body')
  const uploads = () => body.evaluate(() => window.uploads)
  while (!(await uploads()).length) await at.page.waitForTimeout(20)
  const sheet = part((await uploads()).at(-1), 'xl/worksheets/sheet1.xml')
  assert.match(sheet, /<oddHeader>[^<]*Haushalt/)
  assert.match(sheet, /view="pageLayout"/)
  await at.page.close()
})

test('a text is written in the shape itself', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  await at.tab('Einfügen')
  await at.press('Textfeld')
  await at.frame.locator('.object.still').waitFor()
  const field = at.frame.getByRole('textbox', { name: 'Text in der Form' })
  await at.page.keyboard.type('Miete steigt')
  await field.waitFor()
  assert.match(await field.inputValue(), /Miete steigt$/)
  await field.fill('Miete')
  await at.page.keyboard.press('Enter')
  await at.page.keyboard.type('ab März')
  await at.page.keyboard.press('Escape')
  await field.waitFor({ state: 'detached' })
  await at.page.keyboard.press('ControlOrMeta+s')
  const uploads = () => at.frame.locator('body').evaluate(() => window.uploads)
  while (!(await uploads()).length) await at.page.waitForTimeout(20)
  const drawing = part((await uploads()).at(-1), 'xl/drawings/drawing1.xml')
  assert.deepEqual([...drawing.matchAll(/<a:t>([^<]*)/g)].map(([, line]) => line), ['Miete', 'ab März'])
  await at.page.close()
})

test('what is typed ahead of the sheet lands in its cells and replaces what stood there', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  const fill = async (cell, texts) => {
    const box = at.frame.locator('.formula-bar input').first()
    await box.focus()
    await keyboard.insertText(cell)
    await keyboard.press('Enter')
    for (const text of texts) {
      await keyboard.type(text)
      await keyboard.press('Enter')
    }
  }
  const columns = ['A', 'B', 'C', 'D', 'E', 'F']
  for (const column of columns) await fill(`${column}1`, ['alt', 'älter', 'uralt', '7'])
  for (const column of columns) await fill(`${column}1`, [`${column}a`, `${column}b`, `${column}c`, '8'])
  const file = await savedFrom(at)
  const sheet = part(file, 'xl/worksheets/sheet1.xml')
  const strings = [...part(file, 'xl/sharedStrings.xml').matchAll(/<si>.*?<\/si>/gs)].map(([text]) => text.replace(/<[^>]+>/g, ''))
  const cells = Object.fromEntries([...sheet.matchAll(/<c r="([A-Z]+\d+)"([^>]*)>.*?<v>([^<]*)<\/v>/gs)].map(([, name, kind, value]) => [name, kind.includes('t="s"') ? strings[Number(value)] : value]))
  const wanted = Object.fromEntries(columns.flatMap((column) => [[`${column}1`, `${column}a`], [`${column}2`, `${column}b`], [`${column}3`, `${column}c`], [`${column}4`, '8']]))
  assert.deepEqual(cells, wanted)
  await at.page.close()
})

test('a chart takes its title where it stands and its type from the menu', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const { keyboard } = at.page
  for (const text of ['Monat', 'Jan', 'Feb']) await keyboard.type(text).then(() => keyboard.press('Enter'))
  await at.frame.locator('.formula-bar input').first().fill('B1')
  await keyboard.press('Enter')
  for (const text of ['Umsatz', '12', '15']) await keyboard.type(text).then(() => keyboard.press('Enter'))
  await at.frame.locator('.formula-bar input').first().fill('A1:B3')
  await keyboard.press('Enter')
  await at.tab('Einfügen')
  await at.press('Empfohlene Diagramme')
  await at.frame.getByRole('button', { name: /^Diagrammtitel/ }).click()
  await keyboard.type('Umsatz 2026')
  await keyboard.press('Enter')
  await at.frame.getByRole('button', { name: 'Diagrammtitel: Umsatz 2026' }).waitFor()
  await at.frame.locator('.object.still').evaluate((frame) => {
    const { left, top, width, height } = frame.getBoundingClientRect()
    const cells = document.querySelector('.cells-scroll')
    cells.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: left + width / 2, clientY: top + height / 2 }))
  })
  await at.frame.getByRole('menuitem', { name: /Diagrammtyp/ }).click()
  await at.frame.locator('.dialog select').selectOption('pie')
  await at.frame.locator('.dialog .filled').click()
  await at.gone()
  await keyboard.press('ControlOrMeta+s')
  const uploads = () => at.frame.locator('body').evaluate(() => window.uploads)
  while (!(await uploads()).length) await at.page.waitForTimeout(20)
  const file = (await uploads()).at(-1)
  const chart = part(file, 'xl/charts/chart1.xml')
  assert.match(chart, /pieChart/)
  assert.match(chart, /Umsatz 2026/)
  assert.match(part(file, 'xl/sharedStrings.xml'), /Monat/)
  await at.page.close()
})

test('a changed document goes to the device as a PDF and in its own format', async () => {
  const at = await opened('report-de.docx', '.sheet')
  await at.page.keyboard.type('Hafen ')
  await at.frame.getByRole('button', { name: 'Datei', exact: true }).click()
  await at.frame.getByRole('button', { name: 'Exportieren' }).click()
  await at.frame.getByRole('radio', { name: 'Dieses Gerät' }).check()
  await at.frame.getByRole('button', { name: /^PDF/ }).click()
  await at.frame.getByRole('button', { name: /^DOCX/ }).click()
  await at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.given.length === 2 && ready(), 50)))
  const [pdf, docx] = await at.frame.locator('body').evaluate(() => window.given)
  assert.equal(pdf.name, 'report-de.pdf')
  assert.equal(String.fromCharCode(...pdf.bytes.slice(0, 5)), '%PDF-')
  assert.equal(docx.name, 'report-de.docx')
  assert.match(part(docx.bytes, 'word/document.xml'), /Hafen/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('one changed cell of a customer list leaves every other field as it was', async () => {
  const at = await opened('kunden.csv', '.cells canvas')
  const uploads = () => at.frame.locator('body').evaluate(() => window.uploads)
  await at.frame.locator('.formula-bar input').first().fill('E3')
  await at.page.keyboard.press('Enter')
  await at.page.keyboard.type('1000,5')
  await at.page.keyboard.press('Enter')
  await at.page.keyboard.press('ControlOrMeta+s')
  await at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.uploads.length > 0 && ready(), 50)))
  const kept = await readFile(new URL('files/kunden.csv', import.meta.url), 'utf8')
  assert.equal(Buffer.from((await uploads()).at(-1)).toString(), kept.replace('980,00', '1000,5'))
  await at.frame.getByRole('button', { name: 'Datei', exact: true }).click()
  await at.frame.getByRole('button', { name: 'Exportieren' }).click()
  await at.frame.getByRole('radio', { name: 'Dieses Gerät' }).check()
  await at.frame.getByRole('button', { name: /^CSV/ }).click()
  await at.frame.locator('body').evaluate(() => new Promise((ready) => setInterval(() => window.given.length === 1 && ready(), 50)))
  const [given] = await at.frame.locator('body').evaluate(() => window.given)
  assert.equal(Buffer.from(given.bytes).toString(), kept.replace('980,00', '1000,5'))
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
