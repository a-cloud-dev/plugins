import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { after, before, test } from 'node:test'
import { serve } from './serve.mjs'

const { chromium } = createRequire(import.meta.url)('playwright')

let server
let browser

before(async () => {
  server = await serve()
  browser = await chromium.launch()
})
after(async () => {
  await browser.close()
  server.stop()
})

async function opened(file, drawn) {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(8000)
  const refused = []
  page.on('console', (message) => message.type() === 'error' && refused.push(message.text()))
  await page.goto(`${server.address}/?file=${file}`)
  const frame = page.frameLocator('iframe')
  await frame.locator(drawn).first().waitFor()
  const tab = (name) => frame.getByRole('tab', { name, exact: true }).click()
  const press = (name) => frame.locator('.panel').getByRole('button', { name, exact: true }).first().click()
  const gone = () => frame.locator('.dialog').waitFor({ state: 'detached' })
  return { page, frame, tab, press, gone, refused }
}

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
    await at.frame.getByRole('menuitem', { name: 'Tabelle einfügen …' }).click()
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
    await at.frame.getByRole('menuitem', { name: 'Tabelle einfügen …' }).click()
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

test('the keys written last are in the file saved by Ctrl+S', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('Hafen')
  await at.page.keyboard.press('Control+s')
  await at.frame.locator('.state', { hasText: 'Gespeichert' }).waitFor()
  await at.frame.locator('.state.saved').waitFor()
  const uploads = await at.frame.locator('body').evaluate(() => window.uploads.length)
  assert.equal(uploads, 1)
  await at.page.close()
})

test('own replacements hold however fast someone types', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('mfg das passt ')
  await at.page.keyboard.press('Control+a')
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
    await at.page.keyboard.press('Control+f')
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
