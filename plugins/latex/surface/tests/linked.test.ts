import { expect, test } from 'vitest'
import type { Entry } from '../core/given.ts'
import { hiddenIn, LinkedTexts } from '../core/linked.ts'
import { factsIn, sourcesIn } from '../core/sources.ts'

const entry = (path: string, blob: string | null): Entry => ({ id: path, path, kind: 'linked', size: 0, blob, linked: blob })

test('a linked bibliography is read once, offers its sources and goes to the typesetter', async () => {
  const entries = [entry('refs.bib', '7-1'), entry('quay.png', null)]
  let count = 0
  const read = async () => ((count += 1), new TextEncoder().encode('@book{knuth1984,\r\n  title = {The TeXbook}}').buffer)
  const texts = await new Promise<LinkedTexts>((resolve) => {
    const made: LinkedTexts = new LinkedTexts(read, () => resolve(made))
    made.ahead(entries)
  })
  const [facts] = factsIn(entries, (one) => texts.get(one))
  expect(facts?.sources.map(({ key }) => key)).toEqual(['knuth1984'])
  expect(count).toBe(1)
  expect(sourcesIn(entries, () => undefined)).toEqual([{ path: 'refs.bib', blob: '7-1' }])
})

test('a file that may not be seen is named where it is missing', () => {
  const entries = [entry('figures/quay.png', null), entry('figures/pier.png', '8-1')]
  expect(hiddenIn("Package pdftex.def Error: File `figures/quay' not found", entries)?.path).toBe('figures/quay.png')
  expect(hiddenIn("File `figures/pier' not found", entries)).toBeUndefined()
  expect(hiddenIn('quay is undefined', entries)).toBeUndefined()
})

test('an old bibliography in Windows letters is read as it was meant', async () => {
  const bytes = Uint8Array.from('@book{grass, author = {G\u00fcnter Gra\u00df}}', (sign) => sign.charCodeAt(0))
  const old = entry('old.bib', '9-1')
  const texts = await new Promise<LinkedTexts>((resolve) => {
    const made: LinkedTexts = new LinkedTexts(async () => bytes.buffer, () => resolve(made))
    made.ahead([old])
  })
  const [source] = sourcesIn([old], (one) => texts.get(one))
  expect(source && 'text' in source ? String(source.text) : '').toContain('G\u00fcnter Gra\u00df')
})
