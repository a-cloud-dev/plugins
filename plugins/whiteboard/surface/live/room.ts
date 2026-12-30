import type { LiveHandlers, LiveRoom } from '@a-cloud/ui/surface'
import { Bell, Queue } from '../core/bell.ts'
import { Store } from '../core/store.ts'
import type { Board } from '../model/board.ts'
import { beginText, joined, metaText, packed, type Changes } from '../model/change.ts'
import { freshId, type Plain } from '../model/thing.ts'
import { Carrier } from './carrier.ts'
import { Keeper } from './keeper.ts'
import { entryOf, Log, type Entry } from './log.ts'
import { isLeft, NOTHING, put, withLeft, type Left } from './left.ts'
import { Members } from './members.ts'
import { BATCH, type Closed, type Content, type Join, type Look, type Shared, type Shelf, type Times } from './roles.ts'
import { Sender } from './sender.ts'

type Parts = { readonly join: Join; readonly shelf: Shelf; readonly board: Board; readonly onSignal: (from: string, data: unknown) => void; readonly times?: Partial<Times> }

const TIMES: Times = { flush: 200, rest: 2000, longest: 15_000, known: 3000, retry: 1000 }
const LONELY_MS = 60_000

export class Room {
  readonly store = new Store<Look>({ state: 'opening', saved: 'saved', writes: false, refused: 0, left: false, closed: null })
  readonly key = freshId(10)
  readonly members: Members
  live: LiveRoom | null = null
  private log = new Log()
  private bell = new Bell()
  private line = new Queue()
  private sender: Sender
  private carrier: Carrier
  private keeper: Keeper
  private times: Times
  private begun = 0
  private isSettled = false
  left = NOTHING

  constructor(private parts: Parts, private content: Content) {
    this.times = { ...TIMES, ...parts.times }
    this.members = new Members(this.key, () => this.live)
    this.sender = new Sender({
      room: () => this.live,
      log: this.log,
      bell: this.bell,
      answers: () => this.members.answers(),
      onEntry: (entry) => this.take(entry),
      onFull: () => this.keeper.full(),
      onCut: (isCut) => this.look(isCut),
      retry: this.times.retry,
      crowd: () => this.members.others.length,
    })
    const { board, shelf } = parts
    const shared: Shared = { board, shelf, log: this.log, bell: this.bell, members: this.members, sender: this.sender, store: this.store, times: this.times, live: () => this.live, isSettled: () => this.isSettled }
    this.carrier = new Carrier(shared, this.key)
    this.keeper = new Keeper(shared, (text) => this.carrier.note(text), () => this.line.run(() => this.moved(null)), content.version)
    board.begin(content.things, content.meta)
  }

  async start(): Promise<void> {
    this.live = await this.parts.join(this.handlers())
    this.members.again()
  }

  soon(): void {
    this.carrier.soon()
  }

  tune(patch: Plain): Promise<boolean> {
    return this.carrier.note(metaText(patch))
  }

  keep(): Promise<void> {
    return this.keeper.keep()
  }

  get isQuiet(): boolean {
    return this.carrier.isQuiet
  }

  get version(): string {
    return this.keeper.version
  }

  get isLosing(): boolean {
    const { left, saved } = this.store.get()
    return left || isLeft(this.left) || (!this.sender.isShut && (!this.isQuiet || (saved !== 'saved' && this.members.leads)))
  }

  whole(): Omit<Content, 'version'> {
    const { board } = this.parts
    return { things: withLeft(board.all(), this.left), meta: board.meta }
  }

  bring(left: Left): void {
    if (!isLeft(left)) return
    this.leave(left)
    this.restore()
  }

  kept(): void {
    this.leave(NOTHING)
  }

  outside(version: string): void {
    if (this.isSettled && version !== this.keeper.version) void this.line.run(() => this.moved(version))
  }

  stop(): void {
    this.sender.isShut = true
    this.carrier.stop()
    this.keeper.stop()
    void this.live?.leave().catch(() => undefined)
    this.bell.ring()
  }

  private look(isCut: boolean): void {
    if (this.store.get().state !== 'closed') this.store.set({ state: isCut ? 'cut' : this.isSettled ? 'open' : 'opening' })
  }

  private handlers(): LiveHandlers {
    return {
      onSnapshot: ({ write, snapshot }) => {
        this.rights(write)
        if (snapshot && snapshot.version > this.log.end) {
          this.log.start(snapshot)
          this.unsettle()
        }
        this.look(false)
        this.members.again()
        void this.settle()
        this.soon()
        this.keeper.again()
      },
      onOps: (ops) => ops.forEach((op) => this.take(entryOf(op))),
      onPresence: (members) => {
        this.members.take(members)
        this.bell.ring()
        this.keeper.plan()
      },
      onSignal: (from, data) => {
        if (data === 'full') this.members.leads && this.keeper.full()
        else if (data === 'moved') this.members.leads && void this.line.run(() => this.moved(null))
        else this.parts.onSignal(from, data)
      },
      onRights: (write) => this.rights(write),
      onClosed: (reason) => this.close(reason),
    }
  }

  private close(reason: Closed): void {
    const { board } = this.parts
    this.sender.isShut = true
    this.hold(reason === 'reverted' ? board.unsaved() : NOTHING.waiting)
    this.members.writes = false
    this.store.set({ state: 'closed', closed: reason, writes: false })
    this.bell.ring()
  }

  private hold(unsaved: Changes = NOTHING.waiting): void {
    const { board } = this.parts
    const waiting = new Map(unsaved)
    if (unsaved.size > 0) for (const [id, change] of board.sent) waiting.set(id, joined(waiting.get(id), change))
    for (const [id, change] of board.rest()) waiting.set(id, joined(waiting.get(id), change))
    const flying = unsaved.size > 0 ? NOTHING.flying : board.sent
    const left = { batch: flying.size > 0 ? this.carrier.flying : '', flying, waiting }
    if (isLeft(left)) this.leave(left)
  }

  private leave(left: Left): void {
    this.left = left
    this.store.set({ left: isLeft(left) })
  }

  private restore(): void {
    if (!isLeft(this.left) || !this.isSettled || !this.members.writes || this.sender.isShut) return
    const { batch, flying, waiting } = this.left
    const { board } = this.parts
    if (batch === '' || !this.log.has(batch)) put(board, flying)
    put(board, waiting)
    this.leave(NOTHING)
    this.soon()
  }

  private rights(write: boolean): void {
    const { board } = this.parts
    if (!write && board.hasWaiting) {
      this.hold()
      board.give()
    }
    this.members.writes = write
    this.store.set({ writes: write })
    this.members.now()
    this.restore()
  }

  private take(told: Entry): void {
    const entry = this.log.add(told)
    if (!entry) return
    if (this.isSettled) this.apply(entry)
    this.bell.ring()
  }

  private apply({ seq, batch, step }: Entry): void {
    const { board } = this.parts
    if (step?.kind === 'changes') board.arrive(seq, step.changes, batch === this.carrier.flying)
    if (step?.kind === 'meta') board.tune(step.patch, seq)
    if (step?.kind === 'mark') {
      board.marked(step.mark.upto)
      this.log.forget(step.mark.upto, step.mark.version)
      this.keeper.marked(step.mark)
    }
    if (step?.kind === 'begin') {
      this.unsettle()
      void this.settle()
      return
    }
    this.keeper.plan()
  }

  private unsettle(): void {
    this.isSettled = false
    this.members.ready = false
    this.members.tell()
  }

  private settle(): Promise<void> {
    return this.line.run(() => this.settling())
  }

  private get isAnchored(): boolean {
    return this.log.anchor(this.content.version) !== null
  }

  private get mayBegin(): boolean {
    return this.members.begins && this.log.isBlank
  }

  private async settling(): Promise<void> {
    for (let tries = 0; !this.isSettled && !this.sender.isShut; tries += 1) {
      const at = this.log.anchor(this.content.version)
      if (at !== null) return this.sit(at)
      if (this.mayBegin || (this.members.begins && tries > 1)) {
        await this.anew()
        continue
      }
      await this.bell.until(() => this.sender.isShut || this.isAnchored || this.mayBegin, this.times.known)
      if (this.isAnchored || this.mayBegin) continue
      if (tries > 0 && this.members.isLed) void this.live?.signal('moved').catch(() => undefined)
      const isLonely = this.log.isBlank && !this.members.writes
      if (isLonely) await this.bell.until(() => this.sender.isShut || !this.log.isBlank || this.members.writes, LONELY_MS)
      else await this.reload()
    }
  }

  private async reload(): Promise<void> {
    this.content = await this.parts.shelf.load().catch(() => this.content)
  }

  private async anew(): Promise<void> {
    await this.reload()
    if (this.isAnchored) return
    const wasSettled = this.isSettled
    const isWiped = this.log.isBlank
    if ((await this.begin(beginText(this.content.version), true)) !== 'stored') return
    const at = this.log.anchor(this.content.version)
    if (at === null) return
    let loose: Changes = wasSettled || isWiped ? this.parts.board.unsaved() : this.log.loose(at)
    while (loose.size > 0 && !this.sender.isShut) {
      const { text, changes } = packed(loose, BATCH)
      await this.begin(text)
      loose = new Map([...loose].filter(([id]) => !changes.has(id)))
    }
  }

  private begin(text: string, isFirst = false) {
    this.begun += 1
    return this.sender.send(text, `${this.key}b.${this.begun}`, isFirst)
  }

  private sit(at: number): void {
    const { board } = this.parts
    board.begin(this.content.things, this.content.meta)
    if (this.carrier.isBusy && this.log.has(this.carrier.flying)) board.drop()
    this.isSettled = true
    this.keeper.version = this.content.version
    for (const entry of this.log.since(at)) if (this.isSettled) this.apply(entry)
    this.members.ready = true
    this.members.now()
    this.look(false)
    this.restore()
    this.soon()
  }

  private async moved(version: string | null): Promise<void> {
    const isKnown = (newest: string) => this.sender.isShut || !this.isSettled || this.keeper.version === newest || this.log.anchor(newest) !== null
    if (version && (await this.bell.until(() => isKnown(version), this.times.known))) return
    if (!this.members.leads) return void this.live?.signal('moved').catch(() => undefined)
    const newest = await this.parts.shelf.load().catch(() => null)
    if (!newest || (await this.bell.until(() => isKnown(newest.version), this.times.known))) return
    await this.anew()
  }
}
