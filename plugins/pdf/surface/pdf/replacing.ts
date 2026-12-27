import type { Speak, Words } from '../core/words.ts'
import { showHit } from './finding.ts'
import type { Host, Searching } from './host.ts'
import type { Hit, Point } from './model.ts'

const near = ([x, y, wide, high]: Hit['boxes'][number]): Point => [x + Math.min(wide / 2, 1), y + high / 2]

export function replaceIn({ frame }: Host): void {
  frame.set({ search: { ...frame.get().search, open: true, replacing: true } })
}

export function onlyAt(hits: readonly Hit[], at: number): { page: number; spots: Point[]; nth: number } | null {
  const hit = hits[at]
  if (!hit?.boxes[0]) return null
  const beside = hits.filter(({ page, boxes }) => page === hit.page && boxes.length > 0)
  return { page: hit.page, spots: beside.flatMap(({ boxes: [box] }) => (box ? [near(box)] : [])), nth: beside.indexOf(hit) }
}

export function timesIn(text: string, words: string, exact: boolean, whole: boolean): number {
  const plain = words.trim().replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  if (!plain) return 0
  const pattern = whole ? `(?<![\\p{L}\\p{N}_])${plain}(?![\\p{L}\\p{N}_])` : plain
  return text.match(new RegExp(pattern, exact ? 'gu' : 'giu'))?.length ?? 0
}

export function outcome(count: number, left: number): Words {
  if (count === 0) return ['Nothing could be replaced here: the words are in a form field, a comment or a scan, or run across two paragraphs.', 'Hier ließ sich nichts ersetzen: Die Wörter stehen in einem Formularfeld, einem Kommentar oder einem Scan oder gehen über zwei Absätze.']
  if (left <= 0) return [`${count} replaced.`, `${count} ersetzt.`]
  return [
    `${count} replaced. ${left} stayed as they were: in a form field, a comment or a scan, or across two paragraphs.`,
    `${count} ersetzt. ${left} blieben, wie sie waren: in einem Formularfeld, einem Kommentar oder einem Scan oder über zwei Absätze hinweg.`,
  ]
}

export async function replaceOne(host: Host, say: Speak): Promise<void> {
  const { frame, session } = host
  const { words, exact, whole, hits, at, put, running } = frame.get().search
  const only = running ? null : onlyAt(hits, at)
  if (!only) return
  const change = (part: Partial<Searching>) => frame.set({ search: { ...frame.get().search, ...part } })
  change({ running: true, resume: { page: only.page, nth: only.nth + timesIn(put, words, exact, whole) } })
  const acted = await session.act({ on: 'content', do: 'replace', find: words, with: put, exact, whole, only })
  if (acted?.changed) return
  change({ running: false, resume: null })
  if (acted && !acted.replaced) frame.set({ told: say(outcome(0, 1)) })
  if (acted) showHit(host, (at + 1) % hits.length)
}

export async function replaceAll({ frame, session }: Host, say: Speak, done: (pages: number) => boolean): Promise<void> {
  const { words, exact, whole, hits, put } = frame.get().search
  const acted = await session.replaceAll({ find: words, with: put, exact, whole }, done)
  if (acted) frame.set({ told: say(outcome(acted.replaced ?? 0, hits.length - (acted.replaced ?? 0))) })
}
