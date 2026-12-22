import type { ContactChanges } from '@/types/api'

export type HistoryEntry = { label: string; tokens: readonly string[] }

export type SessionState = {
  undoStack: readonly HistoryEntry[]
  redoStack: readonly HistoryEntry[]
}

export type SessionPort = { undo: (token: string) => Promise<ContactChanges> }

const HISTORY_LIMIT = 50

export class ContactsSession {
  private state: SessionState = { undoStack: [], redoStack: [] }
  private readonly listeners = new Set<() => void>()

  constructor(private readonly port: SessionPort) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    return () => this.listeners.delete(listener)
  }

  getSnapshot = (): SessionState => this.state

  commit(label: string, changes: ContactChanges | readonly ContactChanges[]): void {
    const tokens = (Array.isArray(changes) ? changes : [changes]).map((change) => change.changeId)
    this.set({ undoStack: [...this.state.undoStack, { label, tokens }].slice(-HISTORY_LIMIT), redoStack: [] })
  }

  async undo(): Promise<HistoryEntry | null> {
    const entry = this.state.undoStack[this.state.undoStack.length - 1]
    if (!entry) return null
    const tokens = await this.revert(entry)
    this.set({ undoStack: this.state.undoStack.slice(0, -1), redoStack: [...this.state.redoStack, { label: entry.label, tokens }] })
    return entry
  }

  async redo(): Promise<HistoryEntry | null> {
    const entry = this.state.redoStack[this.state.redoStack.length - 1]
    if (!entry) return null
    const tokens = await this.revert(entry)
    this.set({ redoStack: this.state.redoStack.slice(0, -1), undoStack: [...this.state.undoStack, { label: entry.label, tokens }] })
    return entry
  }

  private async revert(entry: HistoryEntry): Promise<string[]> {
    const back: string[] = []
    for (const token of [...entry.tokens].reverse()) back.push((await this.port.undo(token)).changeId)
    return back
  }

  private set(change: Partial<SessionState>): void {
    this.state = { ...this.state, ...change }
    this.listeners.forEach((listener) => listener())
  }
}
