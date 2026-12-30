import type { LiveOperation, LiveSnapshot } from '@a-cloud/ui/surface'
import { isRecord, parsed, textOf } from '../model/check.ts'
import { joined, stepOf, type Change, type Changes, type Step } from '../model/change.ts'

export type Entry = { readonly seq: number; readonly batch: string; readonly step: Step | null }
export type Seen = Readonly<Record<string, number>>
type Kept = { readonly version: string; readonly seen: Seen }
const MOST_SEEN = 300

export const keptText = ({ version, seen }: Kept): string => JSON.stringify({ file: version, seen: Object.fromEntries(Object.entries(seen).slice(-MOST_SEEN)) })

function keptOf(text: string | null): Kept {
  const value = text === null ? null : parsed(text)
  if (!isRecord(value)) return { version: '', seen: {} }
  const seen = isRecord(value.seen) ? Object.entries(value.seen).flatMap(([key, count]) => (typeof count === 'number' ? [[key, count]] : [])) : []
  return { version: textOf(value.file, 200), seen: Object.fromEntries(seen) }
}

export const entryOf = ({ seq, batch, data }: Pick<LiveOperation, 'seq' | 'batch' | 'data'>): Entry => ({ seq, batch, step: stepOf(data) })

export class Log {
  end = 0
  size = 0
  kept = 0
  private entries: Entry[] = []
  private begun = 0
  private base: { seq: number; version: string } | null = null
  private seen = new Map<string, number>()

  start({ version, data }: NonNullable<LiveSnapshot['snapshot']>): void {
    const { version: file, seen } = keptOf(data)
    this.entries = []
    this.begun = 0
    this.base = data === null ? null : { seq: version, version: file }
    this.end = version
    this.kept = version
    for (const [client, count] of Object.entries(seen)) this.see(client, count)
  }

  add(told: Entry): Entry | null {
    if (told.seq <= this.end) return null
    const { step } = told
    if (step?.kind === 'begin') this.begun = told.seq
    const entry = step?.kind === 'mark' && step.mark.upto < this.begun ? { ...told, step: null } : told
    this.end = entry.seq
    this.entries.push(entry)
    this.size += 1
    const [client = '', count = ''] = entry.batch.split('.')
    this.see(client, Number(count))
    return entry
  }

  has(batch: string): boolean {
    const [client = '', count = ''] = batch.split('.')
    return (this.seen.get(client) ?? 0) >= Number(count)
  }

  get known(): Seen {
    return Object.fromEntries(this.seen)
  }

  get isBlank(): boolean {
    return this.base === null && this.entries.every(({ step }) => step === null || step.kind === 'meta')
  }

  anchor(version: string): number | null {
    let at = this.base?.version === version ? this.base.seq : null
    for (const { seq, step } of this.entries) {
      if (step?.kind === 'begin') at = step.version === version ? seq : null
      if (step?.kind === 'mark' && step.mark.version === version) at = step.mark.upto
    }
    return at
  }

  since(seq: number): readonly Entry[] {
    return this.entries.filter((entry) => entry.seq > seq)
  }

  loose(before: number): Changes {
    let from = this.base?.seq ?? 0
    const there = this.entries.filter(({ seq }) => seq < before)
    for (const { seq, step } of there) {
      if (step?.kind === 'begin') from = seq
      if (step?.kind === 'mark') from = Math.max(from, step.mark.upto)
    }
    const all = new Map<string, Change>()
    for (const { seq, step } of there) {
      if (seq > from && step?.kind === 'changes') for (const [id, change] of step.changes) all.set(id, joined(all.get(id), change))
    }
    return all
  }

  forget(seq: number, version: string): void {
    this.entries = this.entries.filter((entry) => entry.seq > seq)
    this.base = { seq, version }
  }

  private see(client: string, count: number): void {
    if (client === '' || !Number.isFinite(count)) return
    const most = Math.max(count, this.seen.get(client) ?? 0)
    this.seen.delete(client)
    this.seen.set(client, most)
  }
}
