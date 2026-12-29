import { expect, test } from 'vitest'
import { kin } from '../rich/around.ts'
import { richCommands } from '../rich/keys.ts'
import { shown } from '../rich/shown.ts'
import { begun } from './typing.ts'

const around = kin.of({ assets: '', facts: () => [], macros: () => ({}), picture: () => Promise.resolve(null), open: () => undefined, say: ([en]) => en, mayWrite: true, tongue: '' })

function pressed(source: string, key: 'Enter' | 'Backspace'): string {
  const typing = begun(source, [around, shown])
  return richCommands[key].some((run) => run(typing.view)) ? typing.shown() : 'left to the editor'
}

test('Enter begins a paragraph, an item, and leaves headings and lists', () => {
  expect(pressed('One|', 'Enter')).toBe('One\n\n|')
  expect(pressed('\\section{One|}\nTwo', 'Enter')).toBe('\\section{One}\n|\nTwo')
  expect(pressed('\\section{One| more}', 'Enter')).toBe('\\section{One}\n| more')
  expect(pressed('\\begin{itemize}\n  \\item One| two\n\\end{itemize}', 'Enter')).toBe('\\begin{itemize}\n  \\item One\n  \\item | two\n\\end{itemize}')
  expect(pressed('\\begin{itemize}\n  \\item One\n  \\item |\n\\end{itemize}\n', 'Enter')).toBe('\\begin{itemize}\n  \\item One\n\\end{itemize}\n|\n')
  expect(pressed('\\begin{verbatim}\none|\n\\end{verbatim}', 'Enter')).toBe('left to the editor')
  expect(pressed('\\begin{align}\none|\n\\end{align}', 'Enter')).toBe('left to the editor')
})

test('Backspace takes the look away and joins paragraphs', () => {
  expect(pressed('\\section{|One}', 'Backspace')).toBe('|One')
  expect(pressed('a \\textbf{b}|', 'Backspace')).toBe('a \\textbf{|}')
  expect(pressed('One\n\n|Two', 'Backspace')).toBe('One|Two')
  expect(pressed('One|', 'Backspace')).toBe('left to the editor')
})
