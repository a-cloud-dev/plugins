import type { LiveMember } from '@a-cloud/ui/surface'
import { othersIn, type Other } from '../editor/others.ts'
import type { Place } from './drafts.ts'
import { isRecord, text } from './fields.ts'
import type { Workspace } from './workspace.ts'

type There = { member: string; other: Other }

const thereIn = (members: readonly LiveMember[]): There[] => othersIn(members).map((other, at) => ({ member: members[at]?.member ?? '', other }))

export function mineIn(members: readonly LiveMember[], seat: string): There[] {
  const there = thereIn(members)
  const here = new Set(there.filter(({ other }) => other.seat === seat).map(({ other }) => other.person))
  const [me] = here
  return here.size === 1 ? there.filter(({ other }) => other.person === me && other.seat !== seat) : []
}

const besides = ({ people, room }: Workspace): There[] => mineIn(people.get(), room.seat)

export function placeIn(data: unknown): Place | null {
  if (!isRecord(data) || typeof data.line !== 'number' || data.line < 1) return null
  return { path: text(data.path), line: Math.floor(data.line) }
}

export function writingPlace(work: Workspace): Place | null {
  const mine = besides(work).find(({ other }) => other.file !== '')?.other
  const doc = mine && work.text(mine.file)
  const entry = mine && work.entry(mine.file)
  return doc && entry ? { path: entry.path, line: doc.lineAt(Math.min(mine.to, doc.length)).number } : null
}

export function heardBeside(work: Workspace, from: string, data: unknown): void {
  const place = placeIn(data)
  if (place && work.editor && besides(work).some(({ member }) => member === from)) work.go(place.path, place.line)
}

export const hasBeside = (work: Workspace): boolean => writingPlace(work) !== null
