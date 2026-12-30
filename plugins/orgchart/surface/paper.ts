import type { SurfaceArea } from '@a-cloud/ui/surface'
import '@a-cloud/ui/surface.css'
import './paper/paper.css'
import { chartOf, type Chart, type Columns, type Seat } from '../page/shared/chart.ts'
import { gatheringOf } from '../page/shared/parts.ts'
import { drawPage, filled, roomOf, type Head, type Paper, type Texts } from './paper/draw.ts'
import { svgPen, type Pen } from './paper/pen.ts'
import { pdfOf } from './paper/pdf.ts'
import { pictureOf } from './paper/picture.ts'
import { stripes } from './paper/stripes.ts'
import { oneSheet, severalSheets, type Book } from './paper/sheets.ts'

type Wish = { from: number; levels: number; size: string; turned: boolean; one: boolean }
type Data = { texts: Texts & { part: string }; title: string; day: string; wish: Wish }
type Made = { book: Book; paper: Paper; head: Head }

const SIZES: Record<string, Paper> = { A4: { width: 595.28, height: 841.89 }, A3: { width: 841.89, height: 1190.55 } }
const TINY = 0.4
const WIDE = { width: 3, height: 2 }

const paperOf = ({ size, turned }: Wish): Paper => {
  const { width, height } = SIZES[size] ?? { width: 595.28, height: 841.89 }
  return turned ? { width: height, height: width } : { width, height }
}

const fileName = (title: string) => title.replace(/[/\\:*?"<>|]/g, '-').slice(0, 100)

type Stripe = (department: string) => string

const NOWHERE = { pageOf: new Map<number, number>(), cameFrom: new Map<number, number>() }

const topsOf = (chart: Chart, { from }: Wish): Seat[] => {
  const top = chart.byId.get(from)
  return top ? [top] : chart.tops
}

function madeOf(chart: Chart, { wish, texts, title, day }: Data): Made {
  const tops = topsOf(chart, wish)
  const paper = paperOf(wish)
  const room = roomOf(paper)
  const top = chart.byId.get(wish.from)
  return {
    book: wish.one ? { sheets: [oneSheet(tops, wish.levels, room)], ...NOWHERE } : severalSheets(tops, wish.levels, room),
    paper,
    head: { title: top ? filled(texts.part, { chart: title, name: top.label }) : title, day },
  }
}

const pagesOf = ({ book, paper, head }: Made, texts: Texts, stripe: Stripe): ((pen: Pen) => void)[] =>
  book.sheets.map((sheet, at) => (pen) => drawPage(pen, sheet, paper, head, { texts, stripe, book, page: at + 1 }, book.sheets.length))

function shown(draw: (pen: Pen) => void, { width, height }: Paper): HTMLElement {
  const sheet = document.createElement('div')
  sheet.className = 'sheet'
  const { pen, element } = svgPen(width, height)
  draw(pen)
  sheet.append(element)
  return sheet
}

const ruleOf = ({ width, height }: Paper) =>
  `@page { size: ${width}pt ${height}pt; margin: 0 } .sheet { aspect-ratio: ${width} / ${height} } @media print { .sheet { width: ${width}pt; height: ${height - 1}pt } }`

export default function paper(surface: SurfaceArea<Data>): void {
  const sheets = document.createElement('div')
  sheets.className = 'sheets'
  const rule = document.createElement('style')
  document.head.append(rule)
  document.body.append(sheets)
  const stripe = stripes()
  let chart: Chart | null = null
  let made: Made | null = null

  const make = () => {
    if (!chart || chart.seats.length === 0) return
    made = madeOf(chart, surface.data)
    const { book, paper: size } = made
    rule.textContent = ruleOf(size)
    sheets.replaceChildren(...pagesOf(made, surface.data.texts, stripe).map((draw) => shown(draw, size)))
    surface.send('pages', { count: book.sheets.length, isTiny: book.sheets.some(({ scale }) => scale < TINY) })
  }
  const pdf = async () => made && pdfOf({ title: made.head.title, language: surface.theme.locale, assets: surface.assets, paper: made.paper, pages: pagesOf(made, surface.data.texts, stripe) })
  const picture = async () => {
    if (!chart) return null
    const { wish, texts } = surface.data
    return pictureOf(oneSheet(topsOf(chart, wish), wish.levels, WIDE), { texts, stripe, book: NOWHERE, page: 1 })
  }
  const give = async (kind: string) => {
    try {
      const blob = await (kind === 'pdf' ? pdf() : picture())
      if (blob) surface.send('made', { kind, file: await surface.upload(`${fileName(surface.data.title)}.${kind}`, blob) })
      else surface.send('failed', 'large')
    } catch {
      surface.send('failed', 'broken')
    }
  }
  const gather = gatheringOf((text) => {
    const columns: Columns = JSON.parse(text)
    chart = chartOf(columns)
    make()
  })
  surface.onMessage(({ type, data }) => {
    if (type === 'part') gather(data)
    if (type === 'print') surface.print()
    if (type === 'make' && typeof data === 'string') void give(data)
  })
  let known = JSON.stringify(surface.data)
  surface.onData((data) => {
    const next = JSON.stringify(data)
    if (next === known) return
    known = next
    make()
  })
  void Promise.all([document.fonts.load('400 13px Inter'), document.fonts.load('600 13px Inter')]).finally(() => surface.send('ready'))
}
