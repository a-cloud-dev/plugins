import { expect, test } from 'vitest'
import { withPackage } from '../editor/preamble.ts'

const added = (source: string, name = 'amssymb'): string | null => {
  const change = withPackage(source, name)
  return change && source.slice(0, change.at) + change.words + source.slice(change.at)
}

test('a package goes behind the whole last command of the head', () => {
  expect(added('\\documentclass[\n  a4paper,\n  11pt\n]{article}\n\\begin{document}')).toBe('\\documentclass[\n  a4paper,\n  11pt\n]{article}\n\\usepackage{amssymb}\n\\begin{document}')
  expect(added('\\documentclass{article}\n\\usepackage[\n  style={a, b]}, % ]\n]{biblatex}[2024/01/01] % sources\n\nText')).toBe('\\documentclass{article}\n\\usepackage[\n  style={a, b]}, % ]\n]{biblatex}[2024/01/01] % sources\n\\usepackage{amssymb}\n\nText')
  expect(added('\\documentclass{article}\\usepackage{a}\\title{B}')).toBe('\\documentclass{article}\\usepackage{a}\n\\usepackage{amssymb}\n\\title{B}')
  expect(added('\\documentclass{article}')).toBe('\\documentclass{article}\n\\usepackage{amssymb}')
})

test('examples, comments, conditions and the text itself are not the head', () => {
  const body = '\\begin{document}\n\\begin{verbatim}\n\\usepackage{tikz}\n\\end{verbatim}\n\\end{document}\n'
  expect(added(`\\documentclass{article}\n${body}`)).toBe(`\\documentclass{article}\n\\usepackage{amssymb}\n${body}`)
  const head = '\\begin{filecontents*}{a.tex}\n\\documentclass{b}\n\\usepackage{amssymb}\n\\begin{document}\n\\end{filecontents*}\n\\RequirePackage{fix-cm}\n\\documentclass{article}\n'
  const rest = '% \\usepackage{amssymb}\n\\ifpdf\n  \\usepackage{c}\n\\fi\n\\newcommand{\\more}{\\usepackage{d}}\n'
  expect(added(head + rest + body)).toBe(`${head}\\usepackage{amssymb}\n${rest}${body}`)
  expect(added('\\section{Only a chapter}\n\\verb|\\usepackage{a}|')).toBeNull()
})

test('what brings the package already is known', () => {
  const head = (words: string) => `${words}\n\\begin{document}`
  expect(added(head('\\documentclass{article}\n\\usepackage[a]{graphicx, amssymb}'))).toBeNull()
  expect(added(head('\\documentclass[sigconf]{acmart}'))).toBeNull()
  expect(added(head('\\documentclass{article}\n\\usepackage{newtxtext,newtxmath}'))).toBeNull()
  expect(added(head('\\documentclass{article}\n\\usepackage{unicode-math}'))).toBeNull()
  expect(added(head('\\documentclass{article}\n\\usepackage{mathtools}'), 'amsmath')).toBeNull()
  expect(added(head('\\documentclass{article}\n\\usepackage{mathtools}'))).toContain('{amssymb}')
  expect(added('\\documentclass{a}\n\\usepackage{b}\n\\usepackage{cleveref}\n', 'hyperref')).toBe('\\documentclass{a}\n\\usepackage{b}\n\\usepackage{hyperref}\n\\usepackage{cleveref}\n')
  expect(added(head('\\documentclass{amssymbols}'))).toContain('\\usepackage{amssymb}')
})
