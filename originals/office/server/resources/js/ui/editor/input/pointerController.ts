import { frame } from '@/ui/timers'
import type { EngineSession } from '../engine/session'

export type PagePoint = { page: number; x: number; y: number }

export type PointerStart = { shift: boolean; detail: number }

type Unit = 'word' | 'paragraph'

type Schedule = (run: () => void) => () => void

export class PointerController {
  private anchor: PagePoint | null = null
  private unit: Unit | null = null
  private pending: PagePoint | null = null
  private cancel: (() => void) | null = null

  constructor(private session: EngineSession, private schedule: Schedule = (run) => frame(run), private before: () => void = () => undefined) {}

  get dragging(): boolean {
    return this.anchor !== null
  }

  down(at: PagePoint, start: PointerStart): void {
    this.before()
    void this.session.run('caret.set', { ...at, extend: start.shift && start.detail < 2 })
    this.anchor = at
    this.unit = start.detail >= 3 ? 'paragraph' : start.detail === 2 ? 'word' : null
    if (this.unit === 'paragraph') void this.session.run('select.paragraph', {})
    if (this.unit === 'word') void this.session.run('select.word', {})
  }

  move(at: PagePoint): void {
    if (!this.anchor) return
    this.pending = at
    if (this.cancel) return
    let fired = false
    const cancel = this.schedule(() => {
      fired = true
      this.flush()
    })
    this.cancel = fired ? null : cancel
  }

  up(): void {
    this.flush()
    this.anchor = null
    this.unit = null
  }

  private flush(): void {
    this.cancel?.()
    this.cancel = null
    const at = this.pending
    this.pending = null
    if (!at || !this.anchor) return
    if (this.unit) void this.session.run('select.dragUnit', { unit: this.unit, start: this.anchor, end: at })
    else void this.session.run('caret.set', { ...at, extend: true })
  }
}
