import { frame } from '@/ui/timers'
import type { EngineSession } from '../engine/session'
import type { ViewInfo } from '../engine/types'

export type FormatState = Readonly<Record<string, unknown>>

export type Queries = Readonly<Record<string, string>>

const NONE: FormatState = {}

export function recordOf(value: unknown): Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value) ? Object.fromEntries(Object.entries(value)) : {}
}

function fingerprint(revision: number, view: ViewInfo): string {
  const caret = view.caret
  return `${revision}:${view.selection.length}:${caret ? `${caret.page}:${caret.x}:${caret.top}` : ''}`
}

export class FormatStore {
  private snapshot: FormatState = NONE
  private listeners = new Set<() => void>()
  private seen = ''
  private scheduled: (() => void) | null = null
  private pending: Promise<void> = Promise.resolve()

  constructor(private session: EngineSession, private queries: Queries, private schedule: (run: () => void) => () => void = (run) => frame(run)) {}

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener)
    const off = this.session.subscribe(this.onSession)
    this.onSession()
    return () => {
      this.listeners.delete(listener)
      off()
      this.scheduled?.()
      this.scheduled = null
    }
  }

  get = (): FormatState => this.snapshot

  settled = async (): Promise<void> => {
    await this.pending
  }

  private onSession = (): void => {
    if (this.scheduled) return
    let fired = false
    const cancel = this.schedule(() => {
      fired = true
      this.scheduled = null
      this.pending = this.refresh()
    })
    this.scheduled = fired ? null : cancel
  }

  private async refresh(): Promise<void> {
    const next = fingerprint(this.session.state().revision, this.session.view())
    if (next === this.seen) return
    this.seen = next
    const snapshot: Record<string, unknown> = {}
    for (const [key, id] of Object.entries(this.queries)) snapshot[key] = await this.session.query(id)
    this.snapshot = snapshot
    for (const listener of this.listeners) listener()
  }
}
