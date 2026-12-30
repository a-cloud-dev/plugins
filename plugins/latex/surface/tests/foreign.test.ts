import { strToU8, zipSync } from 'fflate'
import { expect, test } from 'vitest'
import { markdownText } from '../foreign/markdown.ts'
import { wholeWords } from '../foreign/whole.ts'
import { wordText } from '../foreign/word.ts'
import * as zip from '../foreign/zip.ts'

const NAMES = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"'
const styled = (style: string, inner: string) => `<w:p><w:pPr><w:pStyle w:val="${style}"/></w:pPr>${inner}</w:p>`
const run = (words: string, look = '') => `<w:r><w:rPr>${look}</w:rPr><w:t xml:space="preserve">${words}</w:t></w:r>`
const style = (id: string, name: string) => `<w:style w:type="paragraph" w:styleId="${id}"><w:name w:val="${name}"/></w:style>`

const docx = (body: string, notes = '') =>
  zipSync({
    '[Content_Types].xml': strToU8('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/></Types>'),
    'word/document.xml': strToU8(`<w:document ${NAMES}><w:body>${body}</w:body></w:document>`),
    'word/styles.xml': strToU8(`<w:styles ${NAMES}><w:docDefaults><w:rPrDefault><w:rPr><w:lang w:val="de-DE"/></w:rPr></w:rPrDefault></w:docDefaults>${style('T', 'Title')}${style('H1', 'heading 1')}${style('C', 'caption')}</w:styles>`),
    'word/_rels/document.xml.rels': strToU8('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footnotes" Target="footnotes.xml"/></Relationships>'),
    'word/footnotes.xml': strToU8(`<w:footnotes ${NAMES}>${notes}</w:footnotes>`),
  })

const read = (bytes: Uint8Array, isPart = false) => wordText(bytes, 'pictures', isPart, () => Promise.resolve(null))
const markdown = (words: string, isPart = false) => markdownText(words, isPart, (path) => (path === 'quay.png' ? path : null)).text

test('words of a Word file keep their look and lose nothing LaTeX would trip over', async () => {
  const { text, language } = await read(docx(`${styled('T', run('Tides'))}${styled('H1', run('First'))}<w:p>${run('50 % &amp; a_b ')}${run('bold', '<w:b/>')}${run(' → ')}${run('soft', '<w:i/>')}</w:p>`))
  expect(text.title).toBe('Tides')
  expect(text.body).toBe('\\section{First}\n\n50 \\% \\& a\\_b \\textbf{bold} $\\to$ \\emph{soft}\n')
  expect(wholeWords(text, language)).toContain('\\usepackage[ngerman]{babel}')
})

test('formulas and footnotes of a Word file stay where they were', async () => {
  const formula = '<m:oMath><m:f><m:num><m:r><m:t>a</m:t></m:r></m:num><m:den><m:r><m:t>b</m:t></m:r></m:den></m:f></m:oMath>'
  const note = `<w:footnote w:id="2"><w:p>${run('See the pier.')}</w:p></w:footnote>`
  const { text } = await read(docx(`<w:p>${run('So ')}${formula}${run(' holds.')}<w:r><w:footnoteReference w:id="2"/></w:r></w:p><w:p><m:oMathPara>${formula}</m:oMathPara></w:p>`, note))
  expect(text.body).toBe('So $\\frac{a}{b}$ holds.\\footnote{See the pier.}\n\n\\[\\frac{a}{b}\\]\n')
})

test('a table of a Word file takes the caption above it and cells that reach over several', async () => {
  const cell = (words: string, look = '') => `<w:tc><w:tcPr>${look}</w:tcPr><w:p>${run(words)}</w:p></w:tc>`
  const rows = [[cell('Port'), cell('Depth'), cell('Tide')], [cell('Quay', '<w:vMerge w:val="restart"/>'), cell('12'), cell('3')], [cell('', '<w:vMerge/>'), cell('both', '<w:gridSpan w:val="2"/>')]]
  const { text } = await read(docx(`${styled('C', run('Table 1: Depths'))}<w:tbl>${rows.map((row) => `<w:tr>${row.join('')}</w:tr>`).join('')}</w:tbl>`))
  expect(text.body).toContain('\\caption{Depths}')
  expect(text.body).toContain('Quay & 12 & 3 \\\\\n     & \\multicolumn{2}{l}{both} \\\\')
})

test('a title becomes a section and the others go one down in a part', async () => {
  const { text } = await read(docx(`${styled('T', run('Tides'))}${styled('H1', run('First'))}`), true)
  expect(text.body).toBe('\\section{Tides}\n\n\\subsection{First}\n')
  expect(markdown('---\ntitle: Tides\n---\n# First', true).body).toBe('\\section{Tides}\n\n\\subsection{First}\n')
})

test('what is no Word file is refused', async () => {
  await expect(read(zipSync({ 'a.txt': strToU8('a') }))).rejects.toThrow()
  await expect(read(strToU8('no zip'))).rejects.toThrow()
})

test('formulas, sources and footnotes of Markdown are known', () => {
  const { body, needs } = markdown('So $x_1^2$ costs $5 and $6.[^a] See [@berg; @nord, p. 4].\n\n$$\ny\n$$\n\n[^a]: With *care*.')
  expect(body).toBe('So $x_1^2$ costs \\$5 and \\$6.\\footnote{With \\emph{care}.} See \\cite[p. 4]{berg,nord}.\n\n\\[y\\]\n')
  expect(needs).toEqual(['amsmath', 'amssymb'])
})

test('lists, code and pictures of Markdown', () => {
  const { body } = markdown('3. a\n   - [x] b\n4. c\n\n```\n\\end{verbatim} & x\n```\n\n![Quay](quay.png "The quay")\n\n![gone](far.png)')
  expect(body).toContain('\\setcounter{enumi}{2}')
  expect(body).toContain('\\item $\\boxtimes$ b')
  expect(body).toContain('\\begin{verbatim}\n\\end {verbatim} & x\n\\end{verbatim}')
  expect(body).toContain('{quay.png}\n  \\caption{The quay}')
  expect(body).toContain('\\textit{[gone]}')
})

test('HTML and commands in Markdown do nothing', () => {
  expect(markdown('<script>alert(1)</script>\n\na \\input{/etc/passwd} <b>b</b>').body).not.toMatch(/\\input|script/)
})

test('the small reader of zip files answers what mammoth asks of JSZip', async () => {
  const { file } = await zip.loadAsync(new Uint8Array(zipSync({ 'word/a.xml': strToU8('<a/>') })).buffer)
  expect(await file('word/a.xml')?.async()).toEqual(strToU8('<a/>'))
  expect(file('word/b.xml')).toBeNull()
})

test('straight quotes become the quotes of the language, whatever stands around them', () => {
  const said = (words: string, lang: string) => markdown(`---\nlang: ${lang}\n---\n${words}`).body.trim()
  expect(said('Er sagte: "aber **"oder"**", ("nie") 5".', 'de')).toBe('Er sagte: „aber \\textbf{„oder“}“, („nie“) 5“.')
  expect(said('"a" and *"b"*', 'en')).toBe('“a” and \\emph{“b”}')
  expect(said('"a"', 'fr')).toBe('«~a~»')
  expect(said('"a" `"x"`', '')).toBe('“a” \\texttt{{\\char34}x{\\char34}}')
})

test('a foreign file cannot pass its own signs off as ours', () => {
  const { body } = markdown('<cite>a}\\input{x</cite> <cite title="%7D%5Cinput%7Bx">b</cite> $x$ &#xe000;0&#xe001; [@a%b] [@a}b] <constructor>c</constructor>')
  expect(body).not.toMatch(/\\cite|\\input|\\function|native/)
  expect(body.match(/\$x\$/g)).toHaveLength(1)
  expect(body).toContain('[@a\\%b]')
  for (const language of ['constructor', '__proto__', 'x]{y}\\input{z', 'de]{x}']) expect(wholeWords({ title: '', author: '', date: '', body, needs: [] }, language)).not.toMatch(/babel|\\input/)
})

test('a quote knows what stands before it: code, a formula, a source, a line break, a cell', () => {
  const said = (words: string) => markdown(`---\nlang: de\n---\n${words}`).body.trim()
  expect(said('"nimm `x`" und "nimm $x$" und "nach [@a]"')).toMatch(/^„nimm \\texttt\{x\}“ und „nimm \$x\$“ und „nach \\cite\{a\}“$/)
  expect(said('eins  \n"zwei"')).toContain('„zwei“')
  const table = said('| a | b |\n| - | - |\n| eins | "zwei" |\n| "drei" | vier |')
  expect(table).toContain('„zwei“')
  expect(table).toContain('„drei“')
})

test('a straight quote in a formula goes, whatever letter follows, but a number of TeX stays', () => {
  const said = (words: string) => markdown(`---\nlang: de\n---\n${words}`).body.trim()
  expect(said('$\\text{"Aber" "x"}$')).toBe("$\\text{''Aber'' ''x''}$")
  for (const kept of ['\\mathchar"2A', '\\delimiter"026A30C', '\\mathcode`\\*="8000', '\\mathchardef\\a="0141']) expect(said(`$${kept}$`)).toBe(`$${kept}$`)
})
