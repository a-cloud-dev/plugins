import { Store } from './store.ts'

const REST_MS = 500
const LONGEST_MS = 3000

type Keep = (text: string, isTyping?: boolean) => unknown

export class Draft {
  text: string
  private since: number | null = null
  private timer: ReturnType<typeof setTimeout> | undefined
  private flight: Promise<void> | null = null
  private echo: string | null = null

  constructor(
    private drafts: Drafts,
    private start: string,
    public onKeep: Keep,
    readonly whileTyping = false,
  ) {
    this.text = start
  }

  get changed(): boolean {
    return this.text !== this.start
  }

  write(text: string): void {
    this.text = text
    this.drafts.look()
    if (this.whileTyping) this.plan()
  }

  begin(text: string): void {
    this.start = text
    this.write(text)
  }

  takes(text: string, isWriting: boolean): boolean {
    return !this.changed && this.flight === null && !(isWriting && text === this.echo)
  }

  finish = (): Promise<void> => this.keep(false)

  keep(isTyping: boolean): Promise<void> {
    if (!this.whileTyping) return this.once()
    const run = () => this.hand(isTyping)
    const next = (this.flight ? this.flight.then(run) : run()).finally(() => {
      if (this.flight === next) this.flight = null
    })
    this.flight = next
    return next
  }

  drop(): void {
    this.begin(this.start)
  }

  private plan(): void {
    this.rest()
    if (!this.changed) return void (this.since = null)
    this.since ??= Date.now()
    this.timer = setTimeout(() => void this.keep(true), Math.min(REST_MS, Math.max(0, this.since + LONGEST_MS - Date.now())))
  }

  private rest(): void {
    clearTimeout(this.timer)
  }

  private async once(): Promise<void> {
    if (!this.changed) return
    this.start = this.text
    this.drafts.look()
    await this.onKeep(this.text)
  }

  private async hand(isTyping: boolean): Promise<void> {
    this.rest()
    if (!this.changed) return
    const { start, text } = this
    this.start = text
    this.since = null
    this.drafts.look()
    const kept = await this.onKeep(text, isTyping)
    if (typeof kept === 'string') this.echo = kept
    if (kept !== false || this.start !== text) return
    this.start = start
    this.drafts.look()
  }
}

export class Drafts {
  readonly store = new Store<{ open: boolean; rebuilding: boolean }>({ open: false, rebuilding: false })
  private held = new Set<Draft>()

  hold(draft: Draft): () => void {
    this.held.add(draft)
    return () => {
      void draft.finish()
      this.held.delete(draft)
      this.look()
    }
  }

  look(): void {
    const changed = [...this.held].filter((draft) => draft.changed)
    const [open, rebuilding] = [changed.length > 0, changed.some((draft) => !draft.whileTyping)]
    const now = this.store.get()
    if (open !== now.open || rebuilding !== now.rebuilding) this.store.set({ open, rebuilding })
  }

  async quiet(): Promise<void> {
    await Promise.all([...this.held].filter((draft) => draft.whileTyping).map((draft) => draft.keep(true)))
    if (!this.store.get().rebuilding) return
    await new Promise<void>((resolve) => {
      const leave = this.store.subscribe(() => {
        if (this.store.get().rebuilding) return
        leave()
        resolve()
      })
    })
  }

  async keep(): Promise<void> {
    await Promise.all([...this.held].map((draft) => draft.keep(true)))
  }
}
