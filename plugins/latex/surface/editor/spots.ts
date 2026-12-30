import { StateEffect, StateField } from '@codemirror/state'
import { named } from '../core/named.ts'
import type { Workspace } from '../core/workspace.ts'

const setSpot = StateEffect.define<{ name: string; at: number | null }>()

export const spots = StateField.define<ReadonlyMap<string, number>>({
  create: () => new Map(),
  update(before, { changes, docChanged, effects }) {
    const own = effects.filter((effect) => effect.is(setSpot))
    if (own.length === 0 && (!docChanged || before.size === 0)) return before
    const after = new Map([...before].map(([name, at]) => [name, changes.mapPos(at, 1)]))
    for (const { value } of own) {
      if (value.at === null) after.delete(value.name)
      else after.set(value.name, value.at)
    }
    return after
  },
})

export function hold(work: Workspace, file: string): string | null {
  const state = work.written(file)
  if (!state) return null
  const name = named()
  work.put(file, state, { effects: setSpot.of({ name, at: state.selection.main.to }) })
  return name
}

export function move(work: Workspace, file: string, name: string, at: number | null): void {
  const state = work.written(file)
  if (state) work.put(file, state, { effects: setSpot.of({ name, at }) })
}
