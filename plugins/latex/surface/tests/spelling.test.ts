import { expect, test } from 'vitest'
import { proseIn } from '../editor/spelling.ts'

const words = (source: string) => proseIn(source).map(([from, to]) => source.slice(from, to).trim()).filter(Boolean)

test('only words of the text are checked', () => {
  const source = '\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\\section{The quay}\\label{sec:quay}\nShips \\emph{sail} by \\cite{berg} and $a+b$ \\mycommand{often}. % notte\n\\begin{equation}\nxyz\n\\end{equation}\nLast.\n\\end{document}'
  expect(words(source).join(' ').replace(/\s+/g, ' ')).toBe('The quay Ships sail by and {often}. Last.')
})

test('names behind commands are no words', () => {
  expect(words('See \\ref{fig:abc}, \\hspace{3cm} \\includegraphics[width=3cm]{quaypic} and \\url{http://exmpl.org} \\begin{center} ok \\end{center}').join(' ')).toBe('See , and ok')
})

test('code is left alone, a million signs as well', () => {
  expect(words('\\begin{verbatim}\nfoo brr\n\\end{verbatim}\nText').join('')).toBe('Text')
  for (const sign of ['{', '\\a', '$', '\\begin{', '%']) expect(Array.isArray(proseIn(sign.repeat(200_000)))).toBe(true)
})
