import type { Board } from './board.ts'
import { after, joined, type Change, type Changes } from './change.ts'
import { slim, thingOf } from './check.ts'
import type { Patch, Thing } from './thing.ts'

type Turn = { readonly back: Changes; readonly set: ReadonlyMap<string, Thing | null> }
const MOST = 200

const same = (first: unknown, second: unknown): boolean => first === second || JSON.stringify(first) === JSON.stringify(second)

const plain = (thing: Thing): string => JSON.stringify(thingOf(slim(thing)))
const alike = (now: Thing | undefined, mine: Thing | null | undefined): boolean => (now && mine ? now === mine || plain(now) === plain(mine) : !now && !mine)

function picked(from: Thing, keys: readonly string[]): Patch {
  return Object.fromEntries(Object.entries(from).filter(([key]) => keys.includes(key)))
}

export class Undo {
  private done: Turn[] = []
  private undone: Turn[] = []

  constructor(private board: Board, private told: () => void = () => undefined) {}

  get canUndo(): boolean {
    return this.done.length > 0
  }

  get canRedo(): boolean {
    return this.undone.length > 0
  }

  touches(id: string): boolean {
    return this.done.at(-1)?.back.get(id)?.kind === 'del'
  }

  run(changes: Changes): void {
    if (changes.size === 0) return
    const turn = this.turn(changes)
    this.board.change(changes)
    this.done = [...this.done.slice(1 - MOST), this.after(turn)]
    this.undone = []
    this.told()
  }

  amend(changes: Changes): void {
    const last = this.done.at(-1)
    if (!last) return this.run(changes)
    const turn = this.turn(changes)
    this.board.change(changes)
    const back = new Map(last.back)
    for (const [id, change] of turn) {
      const first = last.back.get(id)
      back.set(id, first ? joined(change, first) : change)
    }
    const set = new Map([...this.after(turn).set, ...last.set])
    for (const id of turn.keys()) if (last.set.has(id)) set.set(id, after(last.set.get(id) ?? undefined, changes.get(id)) ?? null)
    this.done = [...this.done.slice(0, -1), { back, set }]
    this.told()
  }

  undo(): readonly string[] {
    return this.go(this.done, this.undone)
  }

  redo(): readonly string[] {
    return this.go(this.undone, this.done)
  }

  private go(from: Turn[], to: Turn[]): readonly string[] {
    const turn = from.pop()
    if (!turn) return []
    const changes = this.standing(turn)
    const back = this.turn(changes)
    this.board.change(changes)
    if (changes.size > 0) to.push(this.after(back))
    this.told()
    return [...changes.keys()]
  }

  private turn(changes: Changes): Map<string, Change> {
    const back = new Map<string, Change>()
    for (const [id, change] of changes) {
      const thing = this.board.get(id)
      if (!thing) {
        if (change.kind === 'new') back.set(id, { kind: 'del' })
      } else if (change.kind === 'set') back.set(id, { kind: 'set', patch: picked(thing, Object.keys(change.patch)) })
      else back.set(id, { kind: 'new', thing })
    }
    return back
  }

  private after(back: Changes): Turn {
    return { back, set: new Map([...back.keys()].map((id) => [id, this.board.get(id) ?? null])) }
  }

  private standing({ back, set }: Turn): Map<string, Change> {
    const changes = new Map<string, Change>()
    for (const [id, change] of back) {
      const now = this.board.get(id)
      const mine = set.get(id)
      if (change.kind !== 'set') {
        if (alike(now, mine)) changes.set(id, change)
      } else if (now && mine) {
        const patch = Object.fromEntries(Object.entries(change.patch).filter(([key]) => same(Reflect.get(now, key), Reflect.get(mine, key))))
        if (Object.keys(patch).length > 0) changes.set(id, { kind: 'set', patch })
      }
    }
    return changes
  }
}
