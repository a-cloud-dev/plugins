import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const WIDTHS = { Calibri: 210.2, Cambria: 223.2, Arial: 222.5, 'Times New Roman': 200, 'Courier New': 240 }
const BOLD = { Calibri: 214.8, Cambria: 241.6, Arial: 244.3, 'Times New Roman': 222.5, 'Courier New': 240 }

async function caretAt(at) {
  return at.frame.locator('.caret').evaluate((caret) => {
    const page = document.querySelector('.sheet').getBoundingClientRect()
    return ((caret.getBoundingClientRect().left - page.left) / page.width) * 595.3
  })
}

test('words are as wide in the fonts of Word as they are there', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  const font = at.frame.getByRole('combobox', { name: 'Schriftart' }).first()
  const size = at.frame.getByRole('combobox', { name: 'Schriftgrad' }).first()
  await size.fill('20')
  await size.press('Enter')
  for (const [family, wide] of Object.entries(WIDTHS)) {
    await font.fill(family)
    await font.press('Enter')
    await keyboard.type('n'.repeat(20))
    let found = 0
    for (let tries = 0; tries < 12 && Math.abs(found - wide) >= 0.8; tries += 1) {
      await at.page.waitForTimeout(200)
      await keyboard.press('End')
      await at.page.waitForTimeout(200)
      const end = await caretAt(at)
      await keyboard.press('Home')
      await at.page.waitForTimeout(200)
      found = end - (await caretAt(at))
    }
    assert.ok(Math.abs(found - wide) < 0.8, `${family}: ${found}`)
    await keyboard.press('End')
    await keyboard.press('Enter')
  }
  await at.page.close()
})

test('words on a slide are as wide as in PowerPoint', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  const { keyboard } = at.page
  const cursor = async () => {
    await at.page.waitForTimeout(500)
    return Number(await at.frame.locator('line.cursor').getAttribute('x1'))
  }
  const font = at.frame.getByRole('combobox', { name: 'Schriftart' }).first()
  await at.press('Neue Folie')
  await keyboard.type('n'.repeat(20))
  const found = {}
  for (const family of Object.keys(BOLD)) {
    await keyboard.press('ControlOrMeta+a')
    await font.fill(family)
    await font.press('Enter')
    await at.page.waitForTimeout(900)
    await keyboard.press('End')
    const end = await cursor()
    await keyboard.press('Home')
    found[family] = end - (await cursor())
  }
  for (const [family, wide] of Object.entries(BOLD)) {
    const measured = (found[family] / found['Courier New']) * BOLD['Courier New']
    assert.ok(Math.abs(measured - wide) < 1.5, `${family}: ${measured} ${JSON.stringify(found)}`)
  }
  await at.page.close()
})
