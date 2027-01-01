import { expect, it } from 'vitest'
import { withEndings } from '../../engine/worker/helpers'

const bytes = (text: string) => new TextEncoder().encode(text)

it('finds the sources also when the document names them with their ending', () => {
  const sources = bytes('@book{a}')
  const named = new Map([['main.aux', bytes('\\bibdata{refs.bib}')], ['refs.bib', sources]])
  expect(withEndings(named).get('refs.bib.bib')).toBe(sources)
  const plain = new Map([['main.aux', bytes('\\bibdata{refs}')], ['refs.bib', sources]])
  expect(withEndings(plain)).toBe(plain)
})
