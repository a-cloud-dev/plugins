import type { EngineSession } from '@/ui/editor/engine/session'
import { runCommand } from '@/ui/editor/model/run'

export type EditState = { active: boolean; text: string; from: 'grid' | 'bar' }

const IDLE: EditState = { active: false, text: '', from: 'grid' }

export class EditStore {
  private state: EditState = IDLE
  private listeners = new Set<() => void>()

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  get = (): EditState => this.state

  begin(text: string, from: 'grid' | 'bar'): void {
    this.set({ active: true, text, from })
  }

  type(text: string): void {
    this.set({ active: true, text, from: this.state.active ? this.state.from : 'bar' })
  }

  cancel(): void {
    this.set(IDLE)
  }

  private set(next: EditState): void {
    this.state = next
    for (const listener of this.listeners) listener()
  }
}

const stores = new WeakMap<EngineSession, EditStore>()

export function editOf(session: EngineSession): EditStore {
  const known = stores.get(session)
  if (known) return known
  const made = new EditStore()
  stores.set(session, made)
  return made
}

export function accept(session: EngineSession, move: { dr: number; dc: number } | null): void {
  const store = editOf(session)
  const { active, text } = store.get()
  if (!active) return
  store.cancel()
  void runCommand(session, 'cell.set', { input: text })
  if (move) void runCommand(session, 'selection.move', move)
}

export function withFunction(state: EditState, name: string): string {
  return `${state.active && state.text.startsWith('=') ? state.text : '='}${name}(`
}

export function goTo(session: EngineSession, reference: string): Promise<boolean> {
  return runCommand(session, 'edit.goTo', { reference: reference.trim() })
}
