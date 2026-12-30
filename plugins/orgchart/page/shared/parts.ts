import type { Json } from '@a-cloud/ui'

export const PART = 200_000

export type Part = { stamp: number; at: number; of: number; text: string }

export function partsOf(text: string, stamp: number): Part[] {
  const of = Math.max(1, Math.ceil(text.length / PART))
  return Array.from({ length: of }, (_, at) => ({ stamp, at, of, text: text.slice(at * PART, (at + 1) * PART) }))
}

const isPart = (data: Json): data is Part => typeof data === 'object' && data !== null && 'stamp' in data && 'text' in data

export function gatheringOf(whole: (text: string) => void): (data: Json) => void {
  let held: Part[] = []
  return (data) => {
    if (!isPart(data)) return
    held = [...held.filter((part) => part.stamp === data.stamp), data]
    if (held.length < data.of) return
    const text = held.toSorted((one, other) => one.at - other.at).map((part) => part.text).join('')
    held = []
    whole(text)
  }
}
