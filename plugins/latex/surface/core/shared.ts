import { ChangeSet, Text } from '@codemirror/state'
import { isRecord } from './fields.ts'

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
  private readonly mine = new Set<string>()
  private readonly decisions = new Map<string, boolean>()
  private readonly writers = new Map<string, number>()
  private batch: string | null = null
  version = 0

  get ids(): string[] {
    return [...this.files.keys()]
  }

  get isWaiting(): boolean {
    return this.batch !== null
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

  wrote(person: string, version: number): void {
    this.writers.set(person, Math.max(version, this.writers.get(person) ?? 0))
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
    if (!this.files.has(file)) this.begun.set(file, words)
  }

  drop(file: string): void {
    this.files.delete(file)
    this.begun.delete(file)
  }

  edit(file: string, changes: ChangeSet): void {
    const held = this.files.get(file)
    if (held) held.kept = joined(held.kept, changes)
  }

  waiting(): string[] {
    const begun = [...this.begun].map(([f, t]) => JSON.stringify({ f, t }))
    return [...begun, ...[...this.files].flatMap(([f, { kept }]) => (kept ? [JSON.stringify({ f, c: kept.toJSON() })] : []))]
  }

  take(batch: string): string[] {
    const operations = this.waiting()
    this.batch = batch
    this.mine.add(batch)
    this.begun.clear()
    for (const held of this.files.values()) [held.sent, held.kept] = [held.kept, null]
    return operations
  }

  refused(): void {
    this.batch = null
    for (const held of this.files.values()) {
      if (held.sent) held.kept = held.kept ? held.sent.compose(held.kept) : held.sent
      held.sent = null
    }
  }

  stored(batch: string, version: number): void {
    if (batch !== this.batch) return
    this.batch = null
    this.version = Math.max(this.version, version)
    for (const held of this.files.values()) this.confirm(held)
  }

  private confirm(held: Held): void {
    held.base = held.sent?.apply(held.base) ?? held.base
    held.sent = null
  }

  receive({ batch, data }: Operation): Arrived | null {
    const read: unknown = JSON.parse(data)
    if (!isRecord(read) || typeof read.f !== 'string') return null
    if (isRecord(read.d)) this.decide(read.d)
    if (typeof read.t === 'string') return this.beginning(read.f, read.t)
    const held = this.files.get(read.f)
    if (!held) return null
    if (this.mine.has(batch)) {
      if (batch === this.batch) this.confirm(held)
      return null
    }
    return { file: read.f, changes: this.merged(held, ChangeSet.fromJSON(read.c)) }
  }

  private decide(told: Record<string, unknown>): void {
    for (const [id, isIn] of Object.entries(told)) if (typeof isIn === 'boolean') this.decisions.set(id, isIn)
  }

  deciding(file: string, changes: ChangeSet, id: string, isIn: boolean): string {
    return JSON.stringify({ f: file, c: changes.toJSON(), d: { [id]: isIn } })
  }

  private beginning(file: string, words: string): Arrived | null {
    if (this.files.has(file)) return null
    this.files.set(file, { base: textOf(words), sent: null, kept: null })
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
    if (isRecord(state) && isRecord(state.decided)) this.decide(state.decided)
    this.writers.clear()
    if (isRecord(state) && isRecord(state.writers)) for (const [person, last] of Object.entries(state.writers)) if (typeof last === 'number') this.wrote(person, last)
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
    return JSON.stringify({ files, decided: Object.fromEntries(this.decisions), writers: Object.fromEntries(this.writers) })
  }
}
