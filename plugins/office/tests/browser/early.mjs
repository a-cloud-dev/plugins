import assert from 'node:assert/strict'
import { browser, savedFrom, server, test } from './opened.mjs'
import { part } from './zip.mjs'

async function hurried(file, name, write) {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } })
  page.setDefaultTimeout(8000)
  await page.route('**/*.wasm', async (route) => {
    await new Promise((ready) => setTimeout(ready, 1200))
    await route.continue()
  })
  await page.goto(`${server.address}/?file=${file}${name}`)
  const frame = page.frameLocator('iframe')
  await frame.locator('.opening').waitFor()
  await frame.locator('body').evaluate(() => window.focus())
  await write(page.keyboard)
  assert.equal(await frame.locator('.ribbon').count(), 0)
  await frame.locator('.ribbon').waitFor()
  await page.waitForTimeout(1200)
  return { page, frame }
}

const plain = (file, name) => part(file, name).replace(/<[^>]+>/g, '')

test('what is typed while a document opens is written into it, in order', async () => {
  const at = await hurried('blank-de.docx', '', async (keys) => {
    await keys.type('Boote im Hafne')
    await keys.press('Backspace')
    await keys.press('Backspace')
    await keys.type('en liegen')
  })
  await at.page.keyboard.type('!')
  assert.equal(plain(await savedFrom(at), 'word/document.xml').trim(), 'Boote im Hafen liegen!')
  await at.page.close()
})

test('what is typed while a presentation opens becomes its title', async () => {
  const at = await hurried('blank-de.pptx', '', (keys) => keys.type('Boote im Hafen'))
  assert.match(plain(await savedFrom(at), 'ppt/slides/slide1.xml'), /Boote im Hafen/)
  await at.page.close()
})

test('what is typed while a spreadsheet opens goes into one cell after the other', async () => {
  const at = await hurried('blank-de.xlsx', '', async (keys) => {
    for (const text of ['12', '30', '=A1+A2']) {
      await keys.type(text)
      await keys.press('Enter')
    }
  })
  const sheet = part(await savedFrom(at), 'xl/worksheets/sheet1.xml')
  assert.match(sheet, /r="A1"[^>]*><v>12<.*r="A2"[^>]*><v>30<.*r="A3"[^>]*><f>A1\+A2<\/f><v>42</)
  await at.page.close()
})

test('who may only read writes nothing by typing early', async () => {
  const at = await hurried('essay-de.docx', '&name=Leserin', (keys) => keys.type('Boote'))
  assert.equal(await at.frame.locator('.refused, [role=alert]').count(), 0)
  assert.equal((await at.frame.locator('body').evaluate(() => window.uploads)).length, 0)
  await at.page.close()
})
