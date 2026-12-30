import { ChangeSet, Text } from '@codemirror/state'
import { isRecord } from './fields.ts'
import { bytesOf, cut, MOST_SENT, opened } from './pieces.ts'

const LEAST_SENT = 2_000

type Held = { base: Text; sent: ChangeSet | null; kept: ChangeSet | null }

export type Arrived = { file: string; changes: ChangeSet | null }
export type Operation = { readonly batch: string; readonly data: string }

export const textOf = (words: string): Text => Text.of(words.split('\n'))
const joined = (first: ChangeSet | null, second: ChangeSet): ChangeSet => first?.compose(second) ?? second

export function difference(before: Text, after: Text): ChangeSet {
  const [one, other] = [before.toString(), after.toString()]
  const most = Math.min(one.length, other.length)
  let from = 0
  while (from < most && one[from] === other[from]) from += 1
  let end = 0
  while (end < most - from && one[one.length - 1 - end] === other[other.length - 1 - end]) end += 1
  if (one.length === other.length && from === one.length) return ChangeSet.empty(one.length)
  return ChangeSet.of({ from, to: one.length - end, insert: textOf(other.slice(from, other.length - end)) }, one.length)
}

const weight = (changes: ChangeSet): number => {
  let sum = 0
  changes.iterChanges((from, to, _start, _end, inserted) => (sum += to - from + inserted.length))
  return sum
}

export class Shared {
  private readonly files = new Map<string, Held>()
  private readonly begun = new Map<string, string>()
  private readonly starting = new Map<string, string>()
  private readonly partly = new Set<string>()
  private readonly mine = new Set<string>()
  private readonly decisions = new Map<string, boolean>()
  private readonly bringing = new Map<string, string>()
  private readonly isBringing = new Set<string>()
  private readonly ending = new Set<string>()
  private batch: string | null = null
  private most = MOST_SENT
  private sentAt = MOST_SENT
  version = 0

  get ids(): string[] {
    return [...this.files.keys()]
  }

  get leftOver(): string[] {
    return [...this.partly].filter((file) => !this.isBringing.has(file))
  }

  get isWaiting(): boolean {
    return this.batch !== null
  }

  get unsent(): string[] {
    return [...this.begun.keys(), ...[...this.files].flatMap(([file, { kept }]) => (kept ? [file] : []))]
  }

  isSending(batch: string): boolean {
    return this.batch === batch
  }

  get hasMore(): boolean {
    return this.begun.size > 0 || [...this.files.values()].some(({ kept }) => kept !== null)
  }

  decided(id: string): boolean {
    return this.decisions.get(id) === true
  }

  has(file: string): boolean {
    return this.files.has(file)
  }

  text(file: string): Text | undefined {
    const held = this.files.get(file)
    if (!held) return undefined
    const sent = held.sent?.apply(held.base) ?? held.base
    return held.kept?.apply(sent) ?? sent
  }

  begin(file: string, words: string): void {
    if (this.files.has(file)) return
    this.begun.set(file, words)
    this.bringing.set(file, words)
  }

  drop(file: string): void {
    this.files.delete(file)
    this.begun.delete(file)
    this.whole(file)
  }

  edit(file: string, changes: ChangeSet): void {
    const held = this.files.get(file)
    if (held) held.kept = joined(held.kept, changes)
  }

  waiting(): string[] {
    const begun = [...this.begun].map(([f, t]) => JSON.stringify({ f, t }))
    return [...begun, ...[...this.files].flatMap(([f, { kept }]) => (kept ? [this.told(f, kept, this.isBringing.has(f))] : []))]
  }

  private told(f: string, changes: ChangeSet, isEnd: boolean): string {
    return JSON.stringify({ f, c: changes.toJSON(), ...(isEnd ? { p: false } : {}) })
  }

  take(batch: string): string[] {
    const operations: string[] = []
    let left = this.most
    this.sentAt = this.most
    this.batch = batch
    this.mine.add(batch)
    for (const [f, t] of this.begun) {
      const [first, rest] = opened(t, this.most)
      const begin = JSON.stringify({ f, t: first, ...(rest ? { p: true } : {}) })
      if (operations.length > 0 && bytesOf(begin) > left) return operations
      operations.push(begin)
      left -= bytesOf(begin)
      this.starting.set(f, t)
      this.begun.delete(f)
    }
    for (const [f, held] of this.files) {
      if (left < LEAST_SENT) break
      if (!held.kept) continue
      ;[held.sent, held.kept] = cut(held.kept, left)
      const isEnd = held.kept === null && this.partly.has(f) && this.isBringing.has(f)
      if (isEnd) this.ending.add(f)
      operations.push(this.told(f, held.sent, isEnd))
      left -= bytesOf(operations.at(-1) ?? '')
    }
    return operations
  }

  tooMuch(): void {
    this.most = Math.max(LEAST_SENT, this.most / 2)
    this.refused()
  }

  refused(): void {
    this.batch = null
    this.ending.clear()
    for (const [file, words] of this.starting) this.begin(file, words)
    this.starting.clear()
    for (const held of this.files.values()) {
      if (held.sent) held.kept = held.kept ? held.sent.compose(held.kept) : held.sent
      held.sent = null
    }
  }

  stored(batch: string, version: number): Arrived[] {
    if (batch !== this.batch) return []
    this.batch = null
    const arrived = [...this.starting].flatMap(([file, words]) => {
      const [first, rest] = opened(words, this.sentAt)
      return this.beginning(file, first, rest !== '', true) ?? []
    })
    this.starting.clear()
    for (const file of this.ending) this.whole(file)
    this.ending.clear()
    this.most = MOST_SENT
    this.version = Math.max(this.version, version)
    for (const held of this.files.values()) this.confirm(held)
    return arrived
  }

  private whole(file: string): void {
    this.partly.delete(file)
    this.isBringing.delete(file)
  }

  private confirm(held: Held): void {
    held.base = held.sent?.apply(held.base) ?? held.base
    held.sent = null
  }

  receive({ batch, data }: Operation): Arrived | null {
    const read: unknown = JSON.parse(data)
    if (!isRecord(read) || typeof read.f !== 'string') return null
    const change = this.changeIn(read)
    if (change === 'unfit') return null
    if (isRecord(read.d)) this.decide(read.d)
    if (read.p === false) this.whole(read.f)
    if (typeof read.t === 'string') return this.beginning(read.f, read.t, read.p === true, this.mine.has(batch))
    const held = this.files.get(read.f)
    if (!held || !change) return null
    if (this.mine.has(batch)) {
      if (batch === this.batch) this.confirm(held)
      return null
    }
    return { file: read.f, changes: this.merged(held, change) }
  }

  private changeIn({ f, c }: Record<string, unknown>): ChangeSet | 'unfit' | null {
    const held = typeof f === 'string' ? this.files.get(f) : undefined
    if (!held || c === undefined) return null
    try {
      const changes = ChangeSet.fromJSON(c)
      return changes.length === held.base.length ? changes : 'unfit'
    } catch {
      return 'unfit'
    }
  }

  private decide(told: Record<string, unknown>): void {
    for (const [id, isIn] of Object.entries(told)) if (typeof isIn === 'boolean') this.decisions.set(id, isIn)
  }

  deciding(file: string, changes: ChangeSet, id: string, isIn: boolean): string {
    return JSON.stringify({ f: file, c: changes.toJSON(), d: { [id]: isIn } })
  }

  private beginning(file: string, words: string, isPart: boolean, isOwn: boolean): Arrived | null {
    if (this.files.has(file)) return null
    const base = textOf(words)
    const rest = isPart && isOwn ? (this.bringing.get(file) ?? '').slice(words.length) : ''
    this.bringing.delete(file)
    if (isPart) this.partly.add(file)
    if (rest) this.isBringing.add(file)
    this.files.set(file, { base, sent: null, kept: rest ? ChangeSet.of({ from: base.length, insert: textOf(rest) }, base.length) : null })
    return { file, changes: null }
  }

  private merged(held: Held, theirs: ChangeSet): ChangeSet {
    held.base = theirs.apply(held.base)
    const overSent = held.sent ? theirs.map(held.sent, true) : theirs
    held.sent = held.sent?.map(theirs) ?? null
    const overKept = held.kept ? overSent.map(held.kept, true) : overSent
    held.kept = held.kept?.map(overSent) ?? null
    return overKept
  }

  start(version: number, data: string | null): Arrived[] {
    const state: unknown = data === null ? {} : JSON.parse(data)
    const files = isRecord(state) && isRecord(state.files) ? state.files : {}
    this.version = version
    this.batch = null
    this.decisions.clear()
    this.partly.clear()
    if (isRecord(state) && Array.isArray(state.partly)) for (const file of state.partly) this.partly.add(String(file))
    if (isRecord(state) && isRecord(state.decided)) this.decide(state.decided)
    const arrived: Arrived[] = []
    for (const [file, words] of Object.entries(files)) {
      if (typeof words !== 'string') continue
      const held = this.files.get(file)
      if (!held) this.files.set(file, { base: textOf(words), sent: null, kept: null })
      arrived.push({ file, changes: held ? this.met(held, textOf(words)) : null })
    }
    return arrived
  }

  private met(held: Held, now: Text): ChangeSet {
    if (held.sent) {
      const withSent = held.sent.apply(held.base)
      const isIn = weight(difference(withSent, now)) < weight(difference(held.base, now))
      if (isIn) held.base = withSent
      else held.kept = held.kept ? held.sent.compose(held.kept) : held.sent
      held.sent = null
    }
    return this.merged(held, difference(held.base, now))
  }

  snapshot(): string {
    const files = Object.fromEntries([...this.files].map(([file, { base }]) => [file, base.toString()]))
    return JSON.stringify({ files, decided: Object.fromEntries(this.decisions), ...(this.partly.size > 0 ? { partly: [...this.partly] } : {}) })
  }
}
