import type { Json } from '@a-cloud/ui/protocol'
import type { Asking } from './asking.ts'
import { isRecord, text } from './fields.ts'
import { partsOf } from './pieces.ts'

export type Moment = { id: string; number: number; isLeft: boolean; label: string; people: string[]; at: string }
export type Change = { path: string; kind: string; what: 'added' | 'changed' | 'removed' }
export type Old = { path: string; kind: string; blob: string | null }
export type Changes = { before: string | null; changes: Change[] }

const PIECE = 40_000
const TURN_MS = 200
const MOST_PAUSE_MS = 2000
const MOST_TURNS = 12

const idOf = (value: unknown): string => (typeof value === 'number' || typeof value === 'string' ? String(value) : '')
const listOf = (value: unknown): Record<string, unknown>[] => (Array.isArray(value) ? value.filter(isRecord) : [])

export function momentsIn(data: unknown): Moment[] {
  return listOf(isRecord(data) ? data.versions : null).map(({ id, number, label, reason, people, made_at: at }) => ({
    id: idOf(id),
    number: typeof number === 'number' ? number : 0,
    label: text(label),
    isLeft: reason === 'left',
    people: Array.isArray(people) ? people.map(text) : [],
    at: text(at),
  }))
}

export function changesIn(data: unknown): Changes {
  const held = isRecord(data) ? data : {}
  return {
    before: idOf(held.before) || null,
    changes: listOf(held.changes).map(({ path, kind, what }) => ({ path: text(path), kind: text(kind), what: what === 'added' || what === 'removed' ? what : 'changed' })),
  }
}

export const pause = (turn: number) => new Promise((resolve) => setTimeout(resolve, Math.min(turn * TURN_MS, MOST_PAUSE_MS)))

export class Past {
  private readonly asking: Asking

  constructor(asking: Asking) {
    this.asking = asking
  }

  private async get(wish: Record<string, Json>): Promise<unknown> {
    const { done, data } = await this.asking.ask('past', wish)
    if (!done) throw new Error('refused')
    return data
  }

  async list(before: number | null, isNamed = false): Promise<Moment[]> {
    return momentsIn(await this.get({ do: 'list', before, named: isNamed }))
  }

  async changes(version: string, isOwn: boolean): Promise<Changes> {
    return changesIn(await this.get({ do: 'changes', version, own: isOwn }))
  }

  async files(version: string): Promise<Old[]> {
    return listOf(await this.get({ do: 'files', version })).map(({ path, kind, blob }) => ({ path: text(path), kind: text(kind), blob: text(blob) || null }))
  }

  async text(version: string, path: string): Promise<string> {
    return text(await this.get({ do: 'text', version, path }))
  }

  async label(version: string | null, label: string): Promise<boolean> {
    return (await this.asking.ask('past', { do: 'label', version, label })).done
  }

  async bring(entry: string, still: () => Promise<void>): Promise<void> {
    for (let turn = 1; turn <= MOST_TURNS; turn += 1) {
      await still()
      const { done, data } = await this.asking.ask('past', { do: 'bring', version: entry })
      if (done || data !== 'busy') return
      await pause(turn)
    }
  }

  private async quietly(wish: Record<string, Json>, still: () => Promise<void>): Promise<boolean> {
    for (let turn = 1; ; turn += 1) {
      await still()
      const { done, data } = await this.asking.ask('past', { ...wish, anyway: turn === MOST_TURNS })
      if (done || data !== 'busy') return done
      await pause(turn)
    }
  }

  restore(version: string, path: string | null, still: () => Promise<void>): Promise<boolean> {
    return this.quietly({ do: 'restore', version, path }, still)
  }

  keep(still: () => Promise<void>): Promise<boolean> {
    return this.quietly({ do: 'keep' }, still)
  }

  async left(path: string, words: string): Promise<boolean> {
    let after = ''
    const parts = partsOf(words, PIECE)
    for (const [at, part] of parts.entries()) {
      const { done, data } = await this.asking.ask('past', { do: 'left', path, text: part, more: at + 1 < parts.length, after })
      if (!done) throw new Error('refused')
      after = idOf(data)
    }
    return after !== ''
  }
}
