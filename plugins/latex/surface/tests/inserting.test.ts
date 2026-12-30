import { expect, test } from 'vitest'
import { hereIn, list, mark, onOwnLine, packageChange, putSymbol, setHeading, tableWords } from '../editor/inserting.ts'
import { gridOf } from '../rich/table.ts'
import { begun, type Typing } from './typing.ts'

const done = (source: string, act: (view: Typing) => void): string => {
  const { view, shown } = begun(source)
  act(view)
  return shown()
}

test('bold goes on and off again', () => {
  expect(done('One |two| three', (view) => mark(view, 'bold'))).toBe('One \\textbf{|two|} three')
  expect(done('One \\textbf{|two|} three', (view) => mark(view, 'bold'))).toBe('One |two| three')
  expect(hereIn(begun('\\section{A \\emph{n|ew} day}').view.state)).toMatchObject({ heading: 'section', italic: true, bold: false })
})

test('a line becomes a heading, another one, and text again', () => {
  expect(done('A\nThe |pier\nB', (view) => setHeading(view, 'section'))).toBe('A\n\\section{The |pier}\nB')
  expect(done('\\section{The |pier}', (view) => setHeading(view, 'subsection'))).toBe('\\subsection{The |pier}')
  expect(done('\\section{The |pier}', (view) => setHeading(view, 'text'))).toBe('The |pier')
})

test('lines become a list, the other list, and lines again', () => {
  const made = done('|One\nTwo|', (view) => list(view, 'itemize'))
  expect(made).toBe('\\begin{itemize}\n  \\item One\n  \\item Two|\n\\end{itemize}')
  expect(done(made, (view) => list(view, 'enumerate'))).toBe(made.replaceAll('itemize', 'enumerate'))
  expect(done(made, (view) => list(view, 'itemize'))).toBe('One\nTwo|')
})

test('what is put in stands on its own line', () => {
  expect(done('Te|xt\nmore', (view) => onOwnLine(view, 'X'))).toBe('Text\nX|\nmore')
  const grid = gridOf(tableWords(3, 2).split('\n').slice(2, -1).join('\n').trim())
  expect(grid?.rows.map((row) => row.length)).toEqual([3, 3])
})

test('a package is asked for once', () => {
  const source = '\\documentclass{article}\n\\usepackage[a]{graphicx,amsmath}\n\\begin{document}'
  expect(packageChange(source, 'graphicx')).toBeNull()
  expect(packageChange(source, 'hyperref')).toEqual({ at: source.indexOf('\\begin'), words: '\\usepackage{hyperref}\n' })
})

test('a symbol gets its dollars only outside a formula', () => {
  const put = (source: string, command = '\\alpha') => done(source, (view) => putSymbol(view, command))
  expect(put('An | here')).toBe('An $\\alpha$| here')
  expect(put('$x + |$')).toBe('$x + \\alpha|$')
  expect(put('$|x$')).toBe('$\\alpha |x$')
  expect(put('$$|$$')).toBe('$$\\alpha|$$')
  expect(put('\\begin{align}\n  |\n\\end{align}')).toBe('\\begin{align}\n  \\alpha|\n\\end{align}')
  expect(put('$x$ and |')).toBe('$x$ and $\\alpha$|')
  expect(put('|', '\\sqrt{}')).toBe('$\\sqrt{|}$')
})
