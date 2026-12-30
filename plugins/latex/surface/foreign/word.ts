import { ommlToLatex } from 'dwml-ts'
import { strFromU8, strToU8, unzipSync, zipSync, type Zippable } from 'fflate'
import mammoth from 'mammoth'
import { CLOSE, OPEN, withoutOurs, Writing, type Formula, type Text } from './writing.ts'

export type Picture = { name: string; bytes: Uint8Array<ArrayBuffer>; type: string }
export type Shown = (picture: Picture) => Promise<Picture | null>
export type Read = { text: Text; pictures: Picture[]; lost: number; language: string }

const MOST_OPENED = 300_000_000
const PARTS = /^word\/(?:document|footnotes|endnotes)\d*\.xml$/
const STYLES = [
  "p[style-name='Title'] => h1.title:fresh",
  "p[style-name='Subtitle'] => p.by:fresh",
  "p[style-name='Author'] => p.by:fresh",
  "p[style-name='Caption'] => p.caption:fresh",
  "p[style-name='Image Caption'] => p.caption:fresh",
  "p[style-name='Table Caption'] => p.caption:fresh",
  "p[style-name='Date'] => p.date:fresh",
  "p[style-name='Source Code'] => pre:separator('\\n')",
  "p[style-name='HTML Preformatted'] => pre:separator('\\n')",
  "p[style-name='Plain Text'] => pre:separator('\\n')",
  "r[style-name='Verbatim Char'] => code",
  "r[style-name='HTML Code'] => code",
  "p[style-name='Block Text'] => blockquote:fresh",
  "p[style-name='Quote'] => blockquote:fresh",
  "p[style-name='Intense Quote'] => blockquote:fresh",
  "p[style-name='TOC Heading'] => p.contents:fresh",
  ...[1, 2, 3, 4, 5].map((level) => `p[style-name='toc ${level}'] => p.contents:fresh`),
  "br[type='page'] => hr.page",
  'u => u',
  'small-caps => span.small',
]

function withTokens(xml: string, formulas: Formula[]): string {
  const token = (words: string, isOwn: boolean): string => {
    const latex = ommlToLatex(words).trim()
    if (latex === '') return ''
    formulas.push({ words: latex, isOwn })
    return `<w:r><w:t>${OPEN}${formulas.length - 1}${CLOSE}</w:t></w:r>`
  }
  return withoutOurs(xml)
    .replace(/<m:oMathPara[ >].*?<\/m:oMathPara>/gs, (all) => (all.match(/<m:oMath[ >].*?<\/m:oMath>/gs) ?? []).map((one) => token(one, true)).join(''))
    .replace(/<m:oMath[ >].*?<\/m:oMath>/gs, (one) => token(one, false))
}

export async function wordText(bytes: Uint8Array, folder: string, isPart: boolean, shown: Shown, usual = ''): Promise<Read> {
  let size = 0
  const parts = unzipSync(bytes, { filter: ({ originalSize }) => (size += originalSize) <= MOST_OPENED })
  if (size > MOST_OPENED || !parts['word/document.xml']) throw new Error('no document')
  const formulas: Formula[] = []
  const files: Zippable = {}
  for (const [path, part] of Object.entries(parts)) files[path] = [PARTS.test(path) ? strToU8(withTokens(strFromU8(part), formulas)) : part, { level: 0 }]
  const pictures: Picture[] = []
  const paths = new Map<string, string>()
  let lost = 0
  const convertImage = mammoth.images.imgElement(async (image) => {
    const type = image.contentType
    const made = await shown({ name: `picture-${pictures.length + 1}`, bytes: new Uint8Array(await image.readAsArrayBuffer()), type })
    if (!made) return ((lost += 1), { src: 'lost' })
    pictures.push(made)
    paths.set(made.name, `${folder}/${made.name}`)
    return { src: made.name }
  })
  const zip = new Uint8Array(zipSync(files)).buffer
  const { value } = await mammoth.convertToHtml({ arrayBuffer: zip, buffer: zip }, { styleMap: STYLES, convertImage, externalFileAccess: false })
  const language = /<w:lang [^>]*w:val="([\w-]+)"/.exec(parts['word/styles.xml'] ? strFromU8(parts['word/styles.xml']) : '')?.[1] || usual
  const text = new Writing({ formulas, pictures: paths, isShifted: isPart && value.includes('<h1 class="title">'), language }).read(value)
  return { text, pictures, lost, language }
}
