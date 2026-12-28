import { opened } from './opened.mjs'
import { part } from './zip.mjs'

async function placeOf(at) {
  for (;;) {
    const box = await at.frame.locator('.caret').boundingBox()
    if (box?.height) return box
  }
}

export async function withTable() {
  const at = await opened('blank-de.docx', '.sheet')
  await at.tab('Einfügen')
  await at.press('Tabelle')
  await at.frame.getByRole('button', { name: 'Tabelle einfügen …' }).click()
  await at.frame.locator('.dialog .ac-filled').click()
  await at.gone()
  await at.frame.getByRole('tab', { name: 'Tabellenentwurf' }).waitFor()
  await at.page.keyboard.type('Hafen')
  await at.page.keyboard.press('Home')
  const caret = await placeOf(at)
  return { ...at, left: caret.x, top: caret.y }
}

export const text = (bytes) => part(bytes, 'word/document.xml')
export const grid = (bytes) => [...text(bytes).matchAll(/<w:gridCol w:w="(\d+)"/g)].map(([, wide]) => Number(wide) / 20)
export const rowsIn = (bytes) => text(bytes).match(/<w:tr[ >]/g).length
export const centred = (bytes) => (text(bytes).match(/<w:tc>.*?<\/w:tc>/gs) ?? []).map((cell) => /<w:jc w:val="center"/.test(cell))
