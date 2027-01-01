import { ChangeSet, type Text } from '@codemirror/state'
import { textOf } from './shared.ts'

export type Hunk = { from: number; to: number; put: string }
export type Wide = Hunk & { quote: string }
export type Proposal = { base: Text; total: ChangeSet }

const MOST_WIDE = 60

export function narrowed(base: Text, { from, to, put }: Hunk): Hunk | null {
  const before = base.sliceString(from, to)
  const most = Math.min(before.length, put.length)
  let start = 0
  while (start < most && before[start] === put[start]) start += 1
  let end = 0
  while (end < most - start && before[before.length - 1 - end] === put[put.length - 1 - end]) end += 1
  if (before.length === put.length && start === before.length) return null
  return { from: from + start, to: to - end, put: put.slice(start, put.length - end) }
}

const isLetter = (sign: string): boolean => /[\p{L}\p{N}]/u.test(sign)

function wholeWords(base: Text, hunk: Hunk): Hunk {
  const removed = base.sliceString(hunk.from, hunk.to)
  let { from, to, put } = hunk
  if (isLetter(put.slice(0, 1)) || isLetter(removed.slice(0, 1))) while (from > 0 && isLetter(base.sliceString(from - 1, from))) from -= 1
  if (isLetter(put.slice(-1)) || isLetter(removed.slice(-1))) while (to < base.length && isLetter(base.sliceString(to, to + 1))) to += 1
  put = base.sliceString(from, hunk.from) + put + base.sliceString(hunk.to, to)
  return { from, to, put }
}

function joined(base: Text, last: Hunk, { from, to, put }: Hunk): Hunk {
  const before = from < last.to ? last.put.slice(0, last.put.length - (last.to - from)) : last.put + base.sliceString(last.to, from)
  return { from: last.from, to, put: before + put }
}

export function hunksOf(proposal: Proposal): Hunk[] {
  const { base } = proposal
  const hunks: Hunk[] = []
  for (const hunk of rawHunks(proposal)) {
    const last = hunks.at(-1)
    const next = wholeWords(base, hunk)
    if (last && next.from <= last.to) hunks[hunks.length - 1] = wholeWords(base, joined(base, last, hunk))
    else hunks.push(next)
  }
  return hunks
}

function rawHunks({ base, total }: Proposal): Hunk[] {
  const hunks: Hunk[] = []
  total.iterChanges((from, to, _start, _end, inserted) => {
    const hunk = narrowed(base, { from, to, put: inserted.toString() })
    if (hunk) hunks.push(hunk)
  })
  return hunks
}

export const totalOf = (base: Text, hunks: readonly Hunk[]): ChangeSet => ChangeSet.of(hunks.map(({ from, to, put }) => ({ from, to, insert: textOf(put) })), base.length)

export function widened(base: Text, hunk: Hunk, low: number, high: number): Wide {
  let { from, to } = hunk
  if (from === to) {
    const left = /\S+\s*$/.exec(base.sliceString(Math.max(low, base.lineAt(from).from, from - MOST_WIDE), from))
    const right = /^\s*\S+/.exec(base.sliceString(to, Math.min(high, base.lineAt(to).to, to + MOST_WIDE)))
    if (left) from -= left[0].length
    else if (right) to += right[0].length
  }
  const quote = base.sliceString(from, to)
  return { from, to, quote, put: base.sliceString(from, hunk.from) + hunk.put + base.sliceString(hunk.to, to) }
}

export function wideHunks(proposal: Proposal): { hunk: Hunk; wide: Wide }[] {
  const hunks = hunksOf(proposal)
  return hunks.map((hunk, at) => ({ hunk, wide: widened(proposal.base, hunk, hunks[at - 1]?.to ?? 0, hunks[at + 1]?.from ?? proposal.base.length) }))
}

export const touches = (one: Pick<Hunk, 'from' | 'to'>, other: Pick<Hunk, 'from' | 'to'>): boolean => one.from <= other.to && one.to >= other.from

export function proposalOf(base: Text, wanted: readonly Hunk[]): Proposal {
  const hunks: Hunk[] = []
  for (const one of wanted.toSorted((a, b) => a.from - b.from)) {
    const hunk = narrowed(base, one)
    const last = hunks.at(-1)
    if (hunk && (!last || last.to < hunk.from)) hunks.push(hunk)
  }
  return { base, total: totalOf(base, hunks) }
}

function without({ base, total }: Proposal, dropped: readonly Pick<Hunk, 'from' | 'to'>[]): ChangeSet {
  const back: { from: number; to: number; insert: Text }[] = []
  total.iterChanges((from, to, start, end) => {
    if (dropped.some((one) => touches(one, { from, to }))) back.push({ from: start, to: end, insert: base.slice(from, to) })
  })
  return ChangeSet.of(back, total.newLength)
}

export function rebased(proposal: Proposal, theirs: ChangeSet, dropped: readonly Pick<Hunk, 'from' | 'to'>[]): { proposal: Proposal; view: ChangeSet } {
  const { base } = proposal
  const first = without(proposal, dropped)
  const left = totalOf(base, hunksOf({ base, total: proposal.total.compose(first) }))
  return { proposal: { base: theirs.apply(base), total: left.map(theirs) }, view: first.compose(theirs.map(left, true)) }
}
