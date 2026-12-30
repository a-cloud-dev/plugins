import { existsSync } from 'node:fs'
import { resolve } from 'node:path'
import { getDocument } from 'pdfjs-dist/legacy/build/pdf.mjs'
import { expect, test } from 'vitest'
import { markdownText } from '../foreign/markdown.ts'
import { wholeWords } from '../foreign/whole.ts'

const here = resolve(import.meta.dirname, '../..')
const [assets, programs] = [`${here}/surface/assets/tex`, `${here}/engine/built/programs`]
const hasEngine = existsSync(`${assets}/base.bin`) && existsSync(`${programs}/pdftex.mjs`)

async function set(source) {
  const [{ Desk }, { toolsOf }] = await Promise.all([import('../../engine/worker/typeset.ts'), import('../../engine/node.mjs')])
  const { text, language } = markdownText(source, false, () => null)
  const desk = new Desk(toolsOf(assets, programs))
  desk.put(new Map([['main.tex', new TextEncoder().encode(wholeWords(text, language))]]), [])
  const { pdf, log } = await desk.typeset({ main: 'main.tex', format: 'pdflatex', isDraft: false, stopsAtFirst: false }, () => undefined)
  if (!pdf) return { words: '', log }
  const page = await (await getDocument({ data: new Uint8Array(pdf) }).promise).getPage(1)
  const { items } = await page.getTextContent()
  return { words: items.map((item) => ('str' in item ? item.str : '')).join('').replace(/\s+/g, ' '), log }
}

test.skipIf(!hasEngine)('what comes from Markdown prints with the quotes of its language', { timeout: 30_000 }, async () => {
  const { words, log } = await set('---\nlang: de\n---\nEr sagte "aber" und "oder", `"u"`, $x"$, [@a%b].\n\n## Das "Ufer"\n\n```\n"aus"\n```')
  expect(log).not.toMatch(/^!/m)
  expect(words).toContain('Er sagte „aber“ und „oder“, "u", x')
  expect(words).toContain('Das „Ufer“')
  expect(words).toContain('"aus"')
  expect(words).not.toMatch(/[äöü]/)
})
