import type { Json } from '@a-cloud/ui/protocol'
import type { Asking } from './asking.ts'
import { isRecord, text } from './fields.ts'

export type Moment = { id: string; number: number; isLeft: boolean; label: string; people: string[]; at: string }
export type Change = { path: string; kind: string; what: 'added' | 'changed' | 'removed' }
export type Changes = { before: string | null; changes: Change[] }

const PIECE = 40_000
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

  async list(before: number | null): Promise<Moment[]> {
    return momentsIn(await this.get({ do: 'list', before }))
  }

  async changes(version: string, isOwn: boolean): Promise<Changes> {
    return changesIn(await this.get({ do: 'changes', version, own: isOwn }))
  }

  async text(version: string, path: string): Promise<string> {
    return text(await this.get({ do: 'text', version, path }))
  }

  async label(version: string | null, label: string): Promise<boolean> {
    return (await this.asking.ask('past', { do: 'label', version, label })).done
  }

  private async quietly(wish: Record<string, Json>, still: () => Promise<void>): Promise<boolean> {
    for (let turn = 1; ; turn += 1) {
      await still()
      const { done, data } = await this.asking.ask('past', { ...wish, anyway: turn === MOST_TURNS })
      if (done || data !== 'busy') return done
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
    for (let at = 0; at === 0 || at < words.length; at += PIECE) {
      const { done, data } = await this.asking.ask('past', { do: 'left', path, text: words.slice(at, at + PIECE), more: at + PIECE < words.length, after })
      if (!done) throw new Error('refused')
      after = idOf(data)
    }
    return after !== ''
  }
}
