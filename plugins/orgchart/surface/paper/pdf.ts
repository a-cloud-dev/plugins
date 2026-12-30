import fontkit from '@pdf-lib/fontkit'
import { PDFDocument, rgb, type PDFFont, type PDFImage, type PDFPage } from 'pdf-lib'
import type { Paper } from './draw.ts'
import { FAMILY, weightOf, wide, type Pen, type Words } from './pen.ts'

const SCRIPTS = ['latin', 'latin-ext', 'cyrillic', 'cyrillic-ext', 'greek', 'greek-ext', 'vietnamese']
const SHARP = 4
const PLAIN = { calt: false, ccmp: false, liga: false, clig: false, rlig: false, locl: false, kern: false, mark: false, mkmk: false }
const BREATH = 40

type Face = { font: PDFFont; knows: (sign: string) => boolean }
type Run = { text: string; font: PDFFont }
type Drawn = { image: PDFImage; width: number; up: number; down: number }
type Letters = { runs: (text: string, bold: boolean) => Run[] | null; picture: (words: Words) => Drawn | undefined }

const colourOf = (hex: string) => {
  const part = (at: number) => Number.parseInt(hex.slice(at, at + 2), 16) / 255
  return rgb(part(1), part(3), part(5))
}

const plain = (text: string) => text.normalize('NFC')

async function facesFor(document: PDFDocument, assets: string, signs: ReadonlySet<string>, bold: boolean): Promise<Face[]> {
  const faces: Face[] = []
  let missing = [...signs]
  for (const script of SCRIPTS) {
    if (missing.length === 0) break
    const answer = await fetch(new URL(`inter-${script}-${weightOf(bold)}.woff`, assets))
    const bytes = new Uint8Array(await answer.arrayBuffer())
    const known = fontkit.create(bytes)
    const knows = (sign: string) => known.hasGlyphForCodePoint(sign.codePointAt(0) ?? 0)
    const still = missing.filter((sign) => !knows(sign))
    if (still.length < missing.length) faces.push({ font: await document.embedFont(bytes, { subset: true, features: PLAIN }), knows })
    missing = still
  }
  return faces
}

function runsOf(text: string, faces: Face[]): Run[] | null {
  const runs: Run[] = []
  for (const sign of plain(text)) {
    const last = runs.at(-1)
    const face = faces.find(({ knows }) => knows(sign))
    if (!face) return null
    if (last?.font === face.font) last.text += sign
    else runs.push({ text: sign, font: face.font })
  }
  return runs
}

async function pictureOf(document: PDFDocument, words: Words): Promise<Drawn | undefined> {
  const width = Math.ceil(wide(words.text, words.size, words.bold)) + 2
  const [up, down] = [words.size * 1.2, words.size * 0.5]
  const canvas = new OffscreenCanvas(Math.ceil(width * SHARP), Math.ceil((up + down) * SHARP))
  const context = canvas.getContext('2d')
  if (!context) return undefined
  context.scale(SHARP, SHARP)
  context.font = `${weightOf(words.bold)} ${words.size}px ${FAMILY}`
  context.fillStyle = words.colour
  context.fillText(words.text, 0, up)
  const blob = await canvas.convertToBlob({ type: 'image/png' })
  return { image: await document.embedPng(await blob.arrayBuffer()), width: canvas.width / SHARP, up, down: canvas.height / SHARP - up }
}

const keyOf = ({ text, size, bold, colour }: Words) => `${text}|${size}|${bold ? 1 : 0}|${colour}`

async function lettersFor(document: PDFDocument, assets: string, all: Words[]): Promise<Letters> {
  const signs = (isBold: boolean) => new Set(all.filter(({ bold = false }) => bold === isBold).flatMap(({ text }) => [...plain(text)]))
  const [normal, strong] = [await facesFor(document, assets, signs(false), false), await facesFor(document, assets, signs(true), true)]
  const runs: Letters['runs'] = (text, bold) => runsOf(text, bold ? strong : normal)
  const pictures = new Map<string, Drawn>()
  for (const words of all) {
    if (pictures.has(keyOf(words)) || runs(words.text, words.bold ?? false)) continue
    const picture = await pictureOf(document, words)
    if (picture) pictures.set(keyOf(words), picture)
  }
  return { runs, picture: (words) => pictures.get(keyOf(words)) }
}

function corner({ x, y, width, height, round }: { x: number; y: number; width: number; height: number; round: number }): string {
  const arc = (toX: number, toY: number) => `A${round} ${round} 0 0 1 ${toX} ${toY}`
  return `M${x + round} ${y}H${x + width - round}${arc(x + width, y + round)}V${y + height - round}${arc(x + width - round, y + height)}H${x + round}${arc(x, y + height - round)}V${y + round}${arc(x + round, y)}Z`
}

function write(page: PDFPage, height: number, words: Words, letters: Letters): void {
  const colour = colourOf(words.colour)
  const back = (width: number) => (words.align === 'middle' ? width / 2 : words.align === 'end' ? width : 0)
  const picture = letters.picture(words)
  if (picture) {
    page.drawImage(picture.image, { x: words.x - back(picture.width), y: height - words.y - picture.down, width: picture.width, height: picture.up + picture.down })
    return
  }
  const runs = letters.runs(words.text, words.bold ?? false) ?? []
  const widthOf = ({ font, text }: Run) => (runs.length > 1 || words.align ? font.widthOfTextAtSize(text, words.size) : 0)
  let x = words.x - back(runs.reduce((sum, run) => sum + widthOf(run), 0))
  for (const run of runs) {
    page.drawText(run.text, { x, y: height - words.y, size: words.size, font: run.font, color: colour })
    x += widthOf(run)
  }
}

function pdfPen(page: PDFPage, height: number, letters: Letters): Pen {
  return {
    box: (box) => page.drawSvgPath(corner(box), { x: 0, y: height, color: colourOf(box.fill), borderColor: colourOf(box.line), borderWidth: 0.6, ...(box.dashed ? { borderDashArray: [3, 2] } : {}) }),
    bar: (x, y, width, high, colour) => page.drawRectangle({ x, y: height - y - high, width, height: high, color: colourOf(colour) }),
    lines: (all, thickness, colour) => {
      for (const [x = 0, y = 0, toX = 0, toY = 0] of all) page.drawLine({ start: { x, y: height - y }, end: { x: toX, y: height - toY }, thickness, color: colourOf(colour) })
    },
    words: (words) => write(page, height, words, letters),
  }
}

export type Wanted = { title: string; language: string; assets: string; paper: Paper; pages: ((pen: Pen) => void)[] }

export async function pdfOf({ title, language, assets, paper, pages }: Wanted): Promise<Blob> {
  const document = await PDFDocument.create()
  document.registerFontkit(fontkit)
  document.setTitle(title, { showInWindowTitleBar: true })
  document.setLanguage(language)
  const all: Words[] = []
  const nothing = () => undefined
  for (const draw of pages) draw({ box: nothing, bar: nothing, lines: nothing, words: (words) => all.push(words) })
  const letters = await lettersFor(document, assets, all)
  let last = performance.now()
  for (const draw of pages) {
    draw(pdfPen(document.addPage([paper.width, paper.height]), paper.height, letters))
    if (performance.now() - last < BREATH) continue
    await new Promise((resolve) => setTimeout(resolve))
    last = performance.now()
  }
  const bytes = await document.save()
  return new Blob([new Uint8Array(bytes)], { type: 'application/pdf' })
}
