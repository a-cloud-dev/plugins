import { expect, test } from 'vitest'
import { troublesIn, troublesOf } from '../tex/log.ts'
import { isQuiet, plainly } from '../tex/plain.ts'

const LOG = String.raw`This is pdfTeX, Version 3.141592653
(./main.tex
LaTeX2e <2025-11-01>
(/t/tex/article.cls
Document Class: article 2025/01/22 v1.4n Standard LaTeX document class
(/t/tex/size11.clo)) (./chapters/method.tex
./chapters/method.tex:7: Undefined control sequence.
l.7 We count \shps
                   and go on.
The control sequence at the end of the top line

LaTeX Warning: Citation 'berg' on page 1 undefined on input line 9.

Overfull \hbox (30.5pt too wide) in paragraph at lines 11--12
[]\T1/cmr/m/n/10.95 long
)
Package hyperref Warning: Token not allowed in a PDF string (Unicode):
(hyperref)                removing 'math shift' on input line 40.

LaTeX Warning: There were undefined references.
)
`

test('errors, warnings and wide lines are found at their file and line', () => {
  const found = troublesIn(LOG).filter((one) => !isQuiet(one))
  expect(found.map(({ level, path, line }) => [level, path, line])).toEqual([
    ['error', 'chapters/method.tex', 7],
    ['warning', 'chapters/method.tex', 9],
    ['hint', 'chapters/method.tex', 11],
  ])
  expect(found.map((one) => plainly(one)?.[0])).toEqual([
    'The command \\shps is not known. Check the spelling, or load the package it comes from.',
    'There is no source “berg” in the bibliography.',
    'The line is 11 mm too wide and stands out into the margin.',
  ])
})

test('an error in a package is told at the place of the project that led there', () => {
  const [one] = troublesIn("(./main.tex (/t/tex/graphics.sty\n/t/tex/graphics.sty:12: LaTeX Error: File `quay' not found.\nl.21 \\includegraphics{quay}\n")
  expect([one?.path, one?.line, one && plainly(one)?.[0]]).toEqual(['main.tex', 21, 'The file “quay” is not in this project. Check its name and folder.'])
})

test('what biber and bibtex say has a place too', () => {
  expect(troublesOf('biber', "WARN - I didn't find a database entry for 'x' (section 0)")[0]?.level).toBe('warning')
  expect(troublesOf('bibtex', "I was expecting a `,' or a `}'---line 4 of file sources.bib")[0]).toMatchObject({ path: 'sources.bib', line: 4 })
})

test('a font that is not there is named once', () => {
  const log = String.raw`(./main.tex
./main.tex:4: Package fontspec Error: 
(fontspec)                The font "EB Garamond" cannot be found; this may be
(fontspec)                but usually is not a fatal error.

l.4 \setmainfont{EB Garamond}
./main.tex:4: Font TU/EBGaramond(0)/m/n/10="EB Garamond" at 10.0pt not loadable: Metric (TFM) file or installed font not found.
./main.tex:9: Class awesome-cv Error: LuaLaTeX is required.
./main.tex:9:  ==> Fatal error occurred, no output PDF file produced!
)`
  expect(troublesIn(log).map((one) => [one.line, plainly(one)?.[0]])).toEqual([
    [4, 'The font “EB Garamond” is not part of this app. Put its file (.otf or .ttf) into the project and name that file, or choose another font.'],
    [9, 'This document needs LuaLaTeX. It is not part of this app; here are pdfLaTeX and XeLaTeX.'],
  ])
})
