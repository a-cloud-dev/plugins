import { expect, test } from 'vitest'
import { proseWords, type Knot } from '../editor/prose.ts'

const knot = (tag: string, ...inner: (Knot | string)[]): Knot => ({ tag, inner, address: '' })

test('headings, lists and strong words keep their meaning', () => {
  const page = knot('body', knot('h1', 'Quays & piers'), knot('p', 'A ', knot('b', 'strong'), ' and ', knot('em', 'soft'), ' word.\n  Next'), knot('ul', knot('li', 'one'), knot('li', 'two', knot('ol', knot('li', 'deep')))), knot('p', 'End'))
  expect(proseWords(page)).toBe('\\section{Quays \\& piers}\n\nA \\textbf{strong} and \\emph{soft} word. Next\n\n\\begin{itemize}\n  \\item one\n  \\item two\n    \\begin{enumerate}\n      \\item deep\n    \\end{enumerate}\n\\end{itemize}\n\nEnd')
})

test('a link keeps its address, other addresses are left out', () => {
  expect(proseWords(knot('body', { tag: 'a', inner: ['here'], address: 'https://a.example/x_y#1%20' }, ' ', knot('i', 'x')))).toBe('\\href{https://a.example/x_y\\#1\\%20}{here} \\emph{x}')
  expect(proseWords(knot('body', { tag: 'a', inner: ['here'], address: 'javascript:x' }, ' ', knot('i', 'x')))).toBe('here \\emph{x}')
})

test('plain words and code are left to a plain paste', () => {
  expect([proseWords(knot('body', knot('p', 'only words'))), proseWords(knot('body', knot('pre', knot('b', 'x')))), proseWords(knot('body', knot('p', knot('b', '\\section{x}'))))]).toEqual([null, null, null])
})

test('nested deeper than anybody writes, it is left alone', () => {
  let deep = knot('b', 'x')
  for (let at = 0; at < 5000; at += 1) deep = knot('div', deep)
  expect(proseWords(deep)).toBeNull()
})

test('a heading with a command in it does not vanish', () => {
  expect(proseWords(knot('body', knot('h1', 'The \\LaTeX{} way'), knot('p', 'Words')))).toBeNull()
})
