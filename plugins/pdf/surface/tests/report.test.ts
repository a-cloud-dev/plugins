import { expect, it } from 'vitest'
import { reportOf } from '../pdf/report.ts'
import type { Judged } from '../pdf/rules.ts'

const at = new Date(2026, 11, 24, 9, 30)
const about = { name: 'Lease <b>&"new".pdf', pages: 12, at }
const place = (page: number | null) => ({ page, box: null })
const rules: Judged[] = [
  { rule: 'tagged-pdf', status: 'failed', count: 3, places: [place(4), place(1), place(4), place(null)] },
  { rule: 'title', status: 'passed', count: 0, places: [] },
  { rule: 'primary-language', status: 'manual', count: 0, places: [] },
]
const read = (language: 0 | 1, all = rules) => reportOf(all, about, (words) => words[language])
const count = (text: string, part: string) => text.split(part).length - 1

it('names every point once, with its pages, in both languages', () => {
  const german = read(1)
  expect(german).toContain('<html lang="de">')
  expect(count(german, '<th scope="row">')).toBe(3)
  expect(german).toContain('Seiten 2, 5')
  expect(german.match(/(?<=<h2>)[^<]+/g)).toEqual(['Zu beheben (1)', 'Von einem Menschen zu beurteilen (1)', 'In Ordnung (1)'])
  expect(read(0)).toContain('Pages 2, 5')
})

it('shows the name of a file as text and loads nothing', () => {
  const page = read(0)
  expect(count(page, 'Lease &#60;b&#62;&#38;&#34;new&#34;.pdf')).toBe(2)
  expect(page).not.toMatch(/<(b|script|link|img)[ >]|https?:/)
})

it('says so when nothing is left to mend', () => {
  expect(read(1, rules.slice(1))).toContain('Nichts, was ein Programm finden kann.')
})
