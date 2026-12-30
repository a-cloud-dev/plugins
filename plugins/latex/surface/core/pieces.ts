import { ChangeSet, Text } from '@codemirror/state'

export const MOST_SENT = 48_000
const FOR_EACH = 40

type Spec = { from: number; to: number; insert: Text }

const encoder = new TextEncoder()
export const bytesOf = (words: string): number => encoder.encode(words).length
const costOf = (insert: Text): number => FOR_EACH + bytesOf(JSON.stringify(insert.toJSON()))

function opening(insert: Text, room: number): Text {
  let end = Math.min(insert.length, room)
  for (;;) {
    if (/[\uD800-\uDBFF]/.test(insert.sliceString(end - 1, end))) end -= 1
    const part = insert.slice(0, end)
    const cost = costOf(part)
    if (cost <= room || end <= 1) return part
    end = Math.max(1, Math.floor((end * room * 0.95) / cost))
  }
}

function specsOf(changes: ChangeSet): Spec[] {
  const found: Spec[] = []
  changes.iterChanges((from, to, _start, _end, insert) => void found.push({ from, to, insert }), true)
  return found
}

export function cut(changes: ChangeSet, room = MOST_SENT): [ChangeSet, ChangeSet | null] {
  if (bytesOf(JSON.stringify(changes.toJSON())) <= room) return [changes, null]
  const first: Spec[] = []
  const rest: Spec[] = []
  let left = room
  let shift = 0
  for (const { from, to, insert } of specsOf(changes)) {
    const cost = costOf(insert)
    if (rest.length > 0 || (cost > left && left < room / 2)) rest.push({ from: from + shift, to: to + shift, insert })
    else if (cost <= left) {
      first.push({ from, to, insert })
      left -= cost
      shift += insert.length - (to - from)
    } else {
      const part = opening(insert, left)
      first.push({ from, to: from, insert: part })
      shift += part.length
      rest.push({ from: from + shift, to: to + shift, insert: insert.slice(part.length) })
    }
  }
  const piece = ChangeSet.of(first, changes.length)
  return [piece, rest.length > 0 ? ChangeSet.of(rest, piece.newLength) : null]
}

export function partsOf(words: string, most: number): string[] {
  const parts: string[] = []
  for (let at = 0; at < words.length; ) {
    const isSplit = at + most < words.length && /[\uD800-\uDBFF]/.test(words[at + most - 1] ?? '')
    const end = at + most - Number(isSplit)
    parts.push(words.slice(at, end))
    at = end
  }
  return parts.length > 0 ? parts : ['']
}

export function opened(words: string, room = MOST_SENT): [string, string] {
  if (bytesOf(JSON.stringify(words)) <= room) return [words, '']
  const first = opening(Text.of(words.split('\n')), room / 2).length
  return [words.slice(0, first), words.slice(first)]
}
