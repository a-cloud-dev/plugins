import { packed } from '../model/change.ts'
import { BATCH, type Shared } from './roles.ts'

type Note = { readonly text: string; readonly done: (sent: boolean) => void }

const AT_ONCE_MS = 25

export class Carrier {
  flying = ''
  private count = 0
  private sentAt = 0
  private isSending = false
  private isHolding = false
  private notes: Note[] = []
  private timer: ReturnType<typeof setTimeout> | null = null

  constructor(private shared: Shared, private key: string) {}

  get isBusy(): boolean {
    return this.isSending
  }

  get isQuiet(): boolean {
    return !this.shared.board.hasWaiting && !this.isSending && this.notes.length === 0
  }

  private get pause(): number {
    const { members, times } = this.shared
    const apart = members.apart(times.flush)
    return Math.max(Math.min(AT_ONCE_MS, apart), this.sentAt + apart - Date.now())
  }

  soon(): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      void this.pump()
    }, this.pause)
  }

  note(text: string): Promise<boolean> {
    return new Promise((done) => {
      this.notes.push({ text, done })
      void this.pump()
    })
  }

  stop(): void {
    if (this.timer) clearTimeout(this.timer)
    for (const { done } of this.notes) done(false)
    this.notes = []
  }

  private next(): string {
    this.count += 1
    return `${this.key}.${this.count}`
  }

  private async pump(): Promise<void> {
    const { board, members, sender, isSettled } = this.shared
    if (this.isSending || !isSettled() || sender.isShut) return
    const note = this.notes.shift()
    if (!note && (!board.hasWaiting || !members.writes)) return
    this.isSending = true
    this.sentAt = Date.now()
    if (note) note.done((await sender.send(note.text, this.next())) === 'stored')
    else await this.carry(BATCH)
    this.isSending = false
    if (this.notes.length > 0) void this.pump()
    else if (board.hasWaiting) this.soon()
  }

  private async carry(most: number): Promise<void> {
    const { board, sender, store } = this.shared
    let pack = packed(new Map(), most)
    board.take((waiting) => {
      pack = packed(waiting, most)
      return pack.changes
    })
    this.hold()
    this.flying = this.next()
    const sent = await sender.send(pack.text, this.flying)
    if (sent === 'refused' && pack.changes.size > 1) {
      board.back()
      return this.carry(Math.min(most, pack.text.length) / 2)
    }
    if (sent === 'refused') {
      this.shared.refused(pack.changes)
      store.set({ refused: store.get().refused + 1 })
    }
    if (sent === 'closed') board.back()
    else board.drop()
  }

  private hold(): void {
    if (this.isHolding) return
    this.isHolding = true
    setTimeout(() => {
      this.isHolding = false
      if (!this.isSending || this.shared.sender.isShut) return
      const rest = this.shared.board.rest()
      void this.shared.live()?.last(rest.size > 0 ? [packed(rest, BATCH / 2).text] : []).catch(() => undefined)
      this.hold()
    }, this.shared.times.flush * 2)
  }
}
