import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const SCREEN = { width: 375, height: 812 }

const LISTS = [
  ['blank-de.pptx', '.overlay', 'Einfügen', ['Diagrammgrafik', 'Diagramm', 'Schmucktext']],
  ['blank-de.pptx', '.overlay', 'Entwurf', ['Varianten']],
  ['budget-de.xlsx', '.cells canvas', null, ['Als Tabelle formatieren', 'Zellenformat\u00ADvorlagen']],
  ['blank-de.docx', '.sheet', 'Einfügen', ['Deckblatt', 'Tabelle']],
]

for (const [file, drawn, tab, names] of LISTS) {
  test(`on a phone the pictures under ${names.join(' and ')} can be seen whole`, async () => {
    const at = await opened(file, drawn)
    await at.page.setViewportSize(SCREEN)
    if (tab) await at.tab(tab)
    for (const name of names) {
      await at.press(name)
      const popup = at.frame.locator('.popup')
      await popup.waitFor()
      await at.page.waitForTimeout(300)
      const seen = await popup.evaluate((box) => {
        const { top, bottom, left, right } = box.getBoundingClientRect()
        const cut = [...box.querySelectorAll('button')].filter((one) => one.getBoundingClientRect().right > right + 1).length
        return { cut, isInside: top >= 0 && left >= 0 && right <= innerWidth && bottom <= innerHeight, isTall: bottom - top > Math.min(200, box.scrollHeight - 2) }
      })
      assert.deepEqual(seen, { cut: 0, isInside: true, isTall: true }, name)
      await at.page.keyboard.press('Escape')
      await popup.waitFor({ state: 'detached' })
    }
    await at.page.close()
  })
}
