import type { Params, Session } from '../core/session.ts'
import type { Words } from '../core/words.ts'

export type Entry = { from: string; to: string }
export type Correcting = {
  id: string
  groups: readonly (readonly [Words, readonly (readonly [key: string, words: Words])[]])[]
  add: (entry: Entry) => Params
  remove: (from: string) => Params
  entries: (answer: Params) => readonly Entry[]
}
type Kept = { switches: Record<string, boolean>; added: readonly Entry[]; removed: readonly string[] }

const NONE: Kept = { switches: {}, added: [], removed: [] }

export function keptFrom(content: string): Kept {
  try {
    const { switches = {}, added = [], removed = [] } = JSON.parse(content) as Partial<Kept>
    return { switches, added, removed }
  } catch {
    return NONE
  }
}

export class Options {
  private kept: Kept

  constructor(
    readonly correcting: Correcting,
    content: string,
    private send: (content: string) => void,
  ) {
    this.kept = keptFrom(content)
  }

  async apply(session: Session): Promise<void> {
    const { add, remove } = this.correcting
    const { switches, added, removed } = this.kept
    if (Object.keys(switches).length) await this.told(session, switches)
    for (const from of removed) await this.told(session, remove(from))
    for (const entry of added) await this.told(session, add(entry))
  }

  read(session: Session): Promise<Params | null> {
    return this.told(session, {})
  }

  switch(session: Session, key: string, on: boolean): Promise<Params | null> {
    return this.change(session, { [key]: on }, { ...this.kept, switches: { ...this.kept.switches, [key]: on } })
  }

  add(session: Session, entry: Entry): Promise<Params | null> {
    const { added, removed } = this.kept
    return this.change(session, this.correcting.add(entry), { ...this.kept, added: [...added.filter(({ from }) => from !== entry.from), entry], removed: removed.filter((from) => from !== entry.from) })
  }

  remove(session: Session, from: string): Promise<Params | null> {
    const { added, removed } = this.kept
    const own = added.some((entry) => entry.from === from)
    return this.change(session, this.correcting.remove(from), { ...this.kept, added: added.filter((entry) => entry.from !== from), removed: own ? removed : [...new Set([...removed, from])] })
  }

  private async change(session: Session, params: Params, kept: Kept): Promise<Params | null> {
    const answer = await this.told(session, params)
    if (!answer) return null
    this.kept = kept
    this.send(JSON.stringify(kept))
    return answer
  }

  private async told(session: Session, params: Params): Promise<Params | null> {
    return (await session.attempt<Params>(this.correcting.id, params)).value
  }
}
