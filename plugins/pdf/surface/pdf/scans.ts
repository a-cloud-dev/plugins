import { ranges } from './layout.ts'
import type { Box } from './model.ts'

export type Scan = { page: number; read: boolean }
export type ReadWord = { text: string; box: Box; sure: number }
export type Table = { table: string; lean: number }
export type ReadPage = { page: number; turn: number; lean: number; words: ReadWord[] }
export type Strength = 'gentle' | 'usual' | 'strong'
export type Reader = { learn(models: Record<string, Uint8Array>): Promise<unknown>; read(picture: ImageBitmap, turn: number): Promise<Table>; lean(picture: ImageBitmap): Promise<number>; stop(): void }
export type Lean = { page: number; lean: number }
type Drawn = { picture: ImageBitmap; scale: number }
type Work = {
  pages: readonly number[]
  readers: number
  start: () => Promise<Reader>
  picture: (page: number) => Promise<Drawn | null>
  stopped: AbortSignal
  onRead: (done: number) => void
}

const DOTS = 300
const LONGEST = 4500
const WORD = '5'
const UNSURE = 35
const MARKS_UNSURE = 70
const GOOD = 75
const FEW = 12
const TALLEST = 1.2
const TURNS = [90, 270, 180] as const
const LETTER = /[\p{L}\p{N}]/u

export const MEASURED = 150
export const scaleOf = (width: number, height: number, dots = DOTS): number => Math.min(dots / 72, LONGEST / Math.max(width, height, 1))

function lowered(line: readonly ReadWord[]): ReadWord[] {
  const tall = line.map(({ box }) => box[3]).sort((a, b) => a - b)[line.length >> 1] ?? 0
  return line.map((word) => {
    const [left, top, width, height] = word.box
    const over = Math.max(0, height - tall * TALLEST)
    return { ...word, box: [left, top + over / 2, width, height - over] }
  })
}

export function wordsOf(table: string, scale: number): ReadWord[] {
  const lines = new Map<string, ReadWord[]>()
  for (const row of table.split('\n')) {
    const cells = row.split('\t')
    const text = (cells[11] ?? '').trim()
    if (cells[0] !== WORD || text === '') continue
    const sure = Number(cells[10])
    if (!(sure >= (LETTER.test(text) ? UNSURE : MARKS_UNSURE))) continue
    const side = (at: number) => Number(cells[at]) / scale
    const line = cells.slice(1, 5).join(' ')
    lines.set(line, [...(lines.get(line) ?? []), { text, box: [side(6), side(7), side(8), side(9)], sure }])
  }
  return [...lines.values()].flatMap(lowered)
}

const lettersOf = (words: readonly ReadWord[]): number => words.reduce((sum, { text }) => sum + text.length, 0)
export const surenessOf = (words: readonly ReadWord[]): number => words.reduce((sum, { text, sure }) => sum + text.length * sure, 0) / Math.max(lettersOf(words), 1)
const weightOf = (words: readonly ReadWord[]): number => words.filter(({ text, sure }) => sure >= GOOD && text.length > 2).reduce((sum, { text }) => sum + text.length, 0)
const isGood = (words: readonly ReadWord[]): boolean => lettersOf(words) >= FEW && surenessOf(words) >= GOOD

export async function readPage(reader: Reader, page: number, picture: ImageBitmap, scale: number): Promise<ReadPage> {
  const at = async (turn: number): Promise<ReadPage> => {
    const { table, lean } = await reader.read(picture, turn)
    return { page, turn, lean, words: wordsOf(table, scale) }
  }
  let best = await at(0)
  if (isGood(best.words)) return best
  for (const turn of TURNS) {
    const next = await at(turn)
    if (weightOf(next.words) > weightOf(best.words) * 2) best = next
    if (best === next && isGood(best.words)) return best
  }
  return best
}

async function shared<Found extends { page: number }>({ pages, readers, start, picture, stopped, onRead }: Work, each: (reader: Reader, page: number, drawn: Drawn) => Promise<Found>, ready: (reader: Reader) => Promise<unknown> = async () => undefined): Promise<Found[]> {
  const waiting = [...pages]
  const found: Found[] = []
  const team: Reader[] = []
  const stop = () => team.forEach((reader) => reader.stop())
  stopped.addEventListener('abort', stop)
  const run = async () => {
    const reader = await start()
    team.push(reader)
    if (stopped.aborted) return
    await ready(reader)
    for (let page = waiting.shift(); page !== undefined && !stopped.aborted; page = waiting.shift()) {
      const drawn = await picture(page)
      if (!drawn) continue
      found.push(await each(reader, page, drawn))
      drawn.picture.close()
      onRead(found.length)
    }
  }
  try {
    await Promise.all(Array.from({ length: Math.min(readers, pages.length) }, run))
  } catch (cause) {
    if (!stopped.aborted) throw cause
  } finally {
    stopped.removeEventListener('abort', stop)
    stop()
  }
  return found.sort((a, b) => a.page - b.page)
}

export async function readPages({ models, ...work }: Work & { models: () => Promise<Record<string, Uint8Array>> }): Promise<ReadPage[]> {
  const known = models()
  return shared(work, (reader, page, { picture, scale }) => readPage(reader, page, picture, scale), async (reader) => reader.learn(await known))
}

export async function leansOf(work: Work): Promise<Lean[]> {
  const all = await shared(work, async (reader, page, { picture }) => ({ page, lean: await reader.lean(picture) }))
  return all.filter(({ lean }) => lean !== 0)
}

export const LEVELS: Record<Strength, number> = { gentle: 25, usual: 50, strong: 80 }

export function chosenScans(scans: readonly Scan[], text: string, count: number): Scan[] | null {
  if (text.trim() === '') return [...scans]
  const pages = ranges(text, count)
  return pages && scans.filter(({ page }) => pages.includes(page))
}
