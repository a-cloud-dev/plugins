import { Store } from './store.ts'

export class Draft {
  text: string

  constructor(
    private drafts: Drafts,
    private start: string,
    public onKeep: (text: string) => unknown,
  ) {
    this.text = start
  }

  get changed(): boolean {
    return this.text !== this.start
  }

  write(text: string): void {
    this.text = text
    this.drafts.look()
  }

  begin(text: string): void {
    this.start = text
    this.write(text)
  }

  finish = (): void => {
    if (!this.changed) return
    this.start = this.text
    this.drafts.look()
    this.onKeep(this.text)
  }

  drop(): void {
    this.begin(this.start)
  }
}

export class Drafts {
  readonly store = new Store<{ open: boolean }>({ open: false })
  private held = new Set<Draft>()

  hold(draft: Draft): () => void {
    this.held.add(draft)
    return () => {
      draft.finish()
      this.held.delete(draft)
      this.look()
    }
  }

  look(): void {
    const open = [...this.held].some((draft) => draft.changed)
    if (open !== this.store.get().open) this.store.set({ open })
  }

  quiet(): Promise<void> {
    if (!this.store.get().open) return Promise.resolve()
    return new Promise((resolve) => {
      const leave = this.store.subscribe(() => {
        if (this.store.get().open) return
        leave()
        resolve()
      })
    })
  }

  keep(): void {
    for (const draft of [...this.held]) draft.finish()
  }
}
