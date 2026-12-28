import { withEmoji } from './emoji.ts'

type Kept = { text: string; drawn: number }

export type Drafts = Map<string, Kept>

export const writtenIn = (room: string, thread: string | null): string => `${room}|${thread ?? ''}`

export function keep(drafts: Drafts, place: string, text: string, drawn: string): void {
  drafts.set(place, { text, drawn: Date.parse(drawn) })
}

export function newest(drafts: Drafts, place: string, told: string, drawn: string): string {
  const own = drafts.get(place)
  return own && Date.parse(drawn) <= own.drawn ? own.text : told
}

export const draftBeside = (draft: string, waiting: { text: string }[]): string => (waiting.some((one) => one.text === withEmoji(draft.trim())) ? '' : draft)
