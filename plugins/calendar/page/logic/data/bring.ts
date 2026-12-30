import type { ImportPlan, ImportResult, TextPiece } from '@/host/api'
import { having } from '@/host/shape'
import { calendarsApi } from './calendars'
import { icsOfCsv } from './csv'
import { asked, type Asking } from './patient'
import { NOTHING, plus } from './parts'

export const LARGEST_IMPORT = 16 * 1024 * 1024
export const REASONS = ['broken', 'nameless', 'large', 'full', 'hidden', 'other'] as const

const isPlan = having<ImportPlan>('isCalendar', 'done', 'zones', 'parts')
const isResult = having<ImportResult>('added', 'updated', 'skipped', 'why')
const isPiece = having<TextPiece>('text', 'next')

export type Brought = { sum: ImportResult; isWhole: boolean }
export type Bringing = { calendar: string; zone: string; onShare: (share: number) => void; isStopped: () => boolean } & Asking

async function wholeText(how: Bringing): Promise<string | null> {
  const pieces: string[] = []
  for (let next: number | null = 0; next !== null; ) {
    if (how.isStopped()) return null
    const piece: TextPiece = await asked(how, '/import/text', { from: next }, isPiece)
    pieces.push(piece.text)
    next = piece.next
  }
  return pieces.join('')
}

async function bringTable(how: Bringing): Promise<Brought> {
  const text = await wholeText(how)
  if (text === null) return { sum: NOTHING, isWhole: false }
  const { ics, skipped } = icsOfCsv(text, how.zone)
  const { sum, isWhole } = await calendarsApi.importText(how.calendar, ics, how.onShare, how.isStopped)
  return { sum: plus(sum, { ...NOTHING, skipped, why: { ...NOTHING.why, broken: skipped } }), isWhole }
}

export async function bring(how: Bringing): Promise<Brought> {
  const calendar = `/calendars/${encodeURIComponent(how.calendar)}/import`
  const { isCalendar, done, zones, parts }: ImportPlan = await asked(how, `${calendar}/plan`, {}, isPlan)
  if (!isCalendar) return bringTable(how)
  let sum = done
  for (const [index, spans] of parts.entries()) {
    if (how.isStopped()) return { sum, isWhole: false }
    const part: ImportResult = await asked(how, `${calendar}/part`, { zones, spans }, isResult)
    sum = plus(sum, part)
    how.onShare((index + 1) / parts.length)
  }
  return { sum, isWhole: true }
}
